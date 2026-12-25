//! THE CHANGE SIGNAL: a running service learns that a key-value changed
//! without polling the values. Every change this library's writers record
//! in the audit ([`crate::audit::append`]) also rewrites ONE small file,
//! `$AO_DATA/state/cfgs/changed.json`: a generation counter and the change
//! (key, layer, family, action — never the value). A daemon watches that
//! file (inotify on its directory: [`wait`]) and reloads the key-values
//! whose `applies` is `now`; a script asks `aoex cfgs watch changes`.
//!
//! The generation only grows: a reader that remembers the last one it saw
//! misses nothing that happened between two reads (it re-reads what it
//! needs; the audit says every change). The file is written whole (a
//! temporary file renamed over it) under an exclusive lock
//! (`changed.lock`), so two writers never hand out the same generation.
//!
//! The file is node-local, as the stores it signals are (the estate's
//! records excepted: they are one file in the estate store, and every node
//! reads it at its next read).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::audit::Change;

/// The signal of the newest change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signal {
    /// 1 for the first change ever signalled here, one more for each after
    pub generation: u64,
    pub ts: String,
    pub key: String,
    pub layer: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub family: String,
    pub action: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub via: String,
}

/// Where the signal is.
pub fn path(ao_data: &Path) -> PathBuf {
    ao_data.join("state").join("cfgs").join("changed.json")
}

fn lock_path(ao_data: &Path) -> PathBuf {
    ao_data.join("state").join("cfgs").join("changed.lock")
}

/// The newest signal, None before the first change.
pub fn read(ao_data: &Path) -> Option<Signal> {
    std::fs::read_to_string(path(ao_data)).ok().and_then(|t| serde_json::from_str(&t).ok())
}

/// The generation now (0 before the first change).
pub fn generation(ao_data: &Path) -> u64 {
    read(ao_data).map(|s| s.generation).unwrap_or(0)
}

/// SIGNAL a change: the generation one more, the change named.
pub fn signal(ao_data: &Path, c: &Change) -> Result<Signal, String> {
    let f = path(ao_data);
    let dir = f.parent().expect("a directory");
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(lock_path(ao_data)).map_err(|e| format!("{}: {e}", lock_path(ao_data).display()))?;
    lock.lock().map_err(|e| format!("{}: {e}", lock_path(ao_data).display()))?;
    let s = Signal { generation: generation(ao_data) + 1, ts: c.ts.clone(), key: c.key.clone(), layer: c.layer.clone(), family: c.family.clone(), action: c.action.clone(), via: c.via.clone() };
    let tmp = f.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string(&s).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &f).map_err(|e| format!("{}: {e}", f.display()))?;
    let _ = lock.unlock();
    Ok(s)
}

/// WAIT for a generation after `after`: the signal, or None at the timeout.
/// Woken by inotify on the signal's directory (no polling of the values;
/// a wake-up at least every second guards a missed event).
pub fn wait(ao_data: &Path, after: u64, timeout: Duration) -> Option<Signal> {
    let deadline = Instant::now() + timeout;
    let dir = path(ao_data).parent().expect("a directory").to_path_buf();
    let _ = std::fs::create_dir_all(&dir);
    let newer = || read(ao_data).filter(|s| s.generation > after);
    let watch = Inotify::on(&dir);
    loop {
        if let Some(s) = newer() {
            return Some(s);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        let slice = left.min(Duration::from_secs(1));
        match &watch {
            Some(w) => w.wait(slice),
            None => std::thread::sleep(slice.min(Duration::from_millis(200))),
        }
    }
}

/// An inotify watch of one directory (Linux).
struct Inotify {
    fd: i32,
}

impl Inotify {
    fn on(dir: &Path) -> Option<Inotify> {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
        // SAFETY: plain system calls on a descriptor this value owns; the
        // path is a NUL-terminated copy that outlives the call
        unsafe {
            let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
            if fd < 0 {
                return None;
            }
            if libc::inotify_add_watch(fd, c.as_ptr(), libc::IN_MOVED_TO | libc::IN_CLOSE_WRITE | libc::IN_CREATE) < 0 {
                libc::close(fd);
                return None;
            }
            Some(Inotify { fd })
        }
    }

    /// Until an event in the directory or the time is up; the events drained.
    fn wait(&self, at_most: Duration) {
        let mut p = libc::pollfd { fd: self.fd, events: libc::POLLIN, revents: 0 };
        let ms = at_most.as_millis().min(i32::MAX as u128) as i32;
        let mut buf = [0u8; 4096];
        // SAFETY: the descriptor is this value's; the buffer is ours and its length is passed
        unsafe {
            libc::poll(&mut p, 1, ms);
            while libc::read(self.fd, buf.as_mut_ptr().cast(), buf.len()) > 0 {}
        }
    }
}

impl Drop for Inotify {
    fn drop(&mut self) {
        // SAFETY: the descriptor is this value's and closed once
        unsafe {
            libc::close(self.fd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(key: &str) -> Change {
        Change { ts: "2026-12-23T10:00:00Z".into(), account: "anna".into(), action: "set".into(), key: key.into(), layer: "global".into(), new: serde_json::json!("secret-value"), ..Default::default() }
    }

    #[test]
    fn every_change_counts_up_and_names_no_value() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(generation(d.path()), 0);
        assert!(read(d.path()).is_none());
        assert_eq!(signal(d.path(), &change("a.b.c")).unwrap().generation, 1);
        let s = signal(d.path(), &change("a.b.d")).unwrap();
        assert_eq!((s.generation, s.key.as_str()), (2, "a.b.d"));
        assert_eq!(read(d.path()).unwrap(), s);
        assert!(!std::fs::read_to_string(path(d.path())).unwrap().contains("secret-value"), "the value is never in the signal");
    }

    #[test]
    fn concurrent_writers_hand_out_every_generation_once() {
        let d = tempfile::tempdir().unwrap();
        let data = d.path().to_path_buf();
        let hs: Vec<_> = (0..6)
            .map(|w| {
                let data = data.clone();
                std::thread::spawn(move || {
                    for i in 0..25 {
                        signal(&data, &change(&format!("k.{w}.{i}"))).unwrap();
                    }
                })
            })
            .collect();
        hs.into_iter().for_each(|h| h.join().unwrap());
        assert_eq!(generation(&data), 150);
    }

    #[test]
    fn a_waiter_wakes_on_the_next_change_and_times_out_without_one() {
        let d = tempfile::tempdir().unwrap();
        let data = d.path().to_path_buf();
        let t = Instant::now();
        assert!(wait(&data, 0, Duration::from_millis(300)).is_none());
        assert!(t.elapsed() >= Duration::from_millis(300));
        let w = {
            let data = data.clone();
            std::thread::spawn(move || wait(&data, 0, Duration::from_secs(20)))
        };
        std::thread::sleep(Duration::from_millis(150));
        let t = Instant::now();
        signal(&data, &change("a.b.c")).unwrap();
        let got = w.join().unwrap().expect("woken");
        assert_eq!(got.generation, 1);
        assert!(t.elapsed() < Duration::from_secs(5), "woken by the event, not a long sleep");
        // one already newer than `after` is answered at once
        assert_eq!(wait(&data, 0, Duration::from_secs(5)).unwrap().key, "a.b.c");
    }
}
