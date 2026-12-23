//! THE AUDIT OF SETTING CHANGES: who set, reset or forced which setting,
//! where (the layer, the family, the environment file), when, and from what
//! to what. One JSON line per change in `$AO_DATA/state/cfgs/audit.jsonl`
//! (0600), each carrying the SHA-256 of the line before it (`prev`) — a
//! removed or edited line breaks the chain ([`verify`]). Written by every
//! writer of a setting that uses this library (`aoex cfgs set key | reset key |
//! force key`); read by `aoex cfgs list changes`. The file is the fleet's
//! hash-chained journal (`fndn_prim::journal`, `Chain::CFGS`): an append
//! takes the file's exclusive lock and reads only its tail, so concurrent
//! writers (the GUI daemon, a terminal) keep the chain whole.

use std::path::{Path, PathBuf};

use fndn_prim::journal::{Chain, Journal};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Change {
    /// when (RFC 3339, UTC)
    pub ts: String,
    /// who: the account of the session, else the OS user; `install:<account>`
    /// for the installer's conversion (`migrate units --installer`)
    pub account: String,
    /// `set` · `reset` · `force` · `unforce` · `migrate-units`
    pub action: String,
    /// the setting's key, or a group (`force` of a group)
    pub key: String,
    /// where: `global`, `family`, `account`, `host` (an environment file), `daemon`
    pub layer: String,
    /// the family whose layer it is (a family layer), else empty
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub family: String,
    /// the value before (null: not set there)
    #[serde(default)]
    pub old: Value,
    /// the value after (null: removed)
    #[serde(default)]
    pub new: Value,
    /// what made the change when it was no single command of its own:
    /// `import <file>`, `rollback to <n>`, `rollout <key>` (empty: the
    /// command itself)
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub via: String,
    /// the SHA-256 of the line before (empty: the first)
    #[serde(default)]
    pub prev: String,
}

/// Where the audit is.
pub fn path(ao_data: &Path) -> PathBuf {
    ao_data.join("state").join("cfgs").join("audit.jsonl")
}

/// The journal.
pub fn journal(ao_data: &Path) -> Journal {
    Journal::open(path(ao_data), Chain::CFGS)
}

/// The current time, RFC 3339 UTC (seconds).
pub fn now_rfc3339() -> String {
    fndn_prim::time::rfc3339(fndn_prim::time::now_unix())
}

/// Append one change (its `ts` filled here, its `prev` under the journal's
/// lock).
pub fn append(ao_data: &Path, mut c: Change) -> Result<(), String> {
    let f = path(ao_data);
    // the directory as before (the state's, not the journal's 0700)
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    if c.ts.is_empty() {
        c.ts = now_rfc3339();
    }
    c.prev.clear();
    let object = serde_json::to_string(&c).map_err(|e| e.to_string())?;
    journal(ao_data).append_object(&object).map_err(|e| format!("{}: {e}", f.display()))?;
    // THE CHANGE SIGNAL: a running service watching it reloads (the audit
    // line is the record; a signal that cannot be written is said by the
    // next `aoex cfgs watch changes`, never fails the change)
    let _ = crate::notify::signal(ao_data, &c);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// The changes, oldest first: of one key (or group) when given, from
/// `since` (an RFC 3339 prefix such as `2026-11-01`) when given.
pub fn read(ao_data: &Path, key: Option<&str>, since: Option<&str>) -> Vec<Change> {
    std::fs::read_to_string(path(ao_data))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Change>(l).ok())
        .filter(|c| key.is_none_or(|k| c.key == k))
        .filter(|c| since.is_none_or(|s| c.ts.as_str() >= s))
        .collect()
}

/// The chain holds: every line names the SHA-256 of the line before it.
/// `Err` names the first line (1-based) that does not.
pub fn verify(ao_data: &Path) -> Result<usize, String> {
    let v = journal(ao_data).verify().map_err(|e| format!("{}: {e}", path(ao_data).display()))?;
    match v.breaks.first() {
        Some(line) => Err(format!("line {line}: the chain is broken (a line before it was removed or edited)")),
        None => Ok(v.records as usize),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_chain_and_read_back() {
        let d = tempfile::tempdir().unwrap();
        let a = |key: &str, new: &str| Change { account: "anna".into(), action: "set".into(), key: key.into(), layer: "global".into(), new: Value::String(new.into()), ..Default::default() };
        append(d.path(), a("x.y.z", "1")).unwrap();
        append(d.path(), a("x.y.w", "2")).unwrap();
        append(d.path(), a("x.y.z", "3")).unwrap();
        assert_eq!(verify(d.path()).unwrap(), 3);
        let z = read(d.path(), Some("x.y.z"), None);
        assert_eq!(z.len(), 2);
        assert_eq!(z[1].new, Value::String("3".into()));
        assert!(z[0].prev.is_empty() && !z[1].prev.is_empty());
        assert!(read(d.path(), None, Some("2999")).is_empty());
        assert_eq!(read(d.path(), None, Some("2000")).len(), 3);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(path(d.path())).unwrap().permissions().mode() & 0o777, 0o600);
        }
        // an edited line breaks the chain
        let f = path(d.path());
        let t = std::fs::read_to_string(&f).unwrap().replacen("\"2\"", "\"9\"", 1);
        std::fs::write(&f, t).unwrap();
        assert!(verify(d.path()).unwrap_err().contains("line 3"));
        assert!(now_rfc3339().ends_with('Z') && now_rfc3339().len() == 20);
    }

    /// THE APPEND THE JOURNAL REPLACED (unlocked, the whole file read).
    fn old_append(ao_data: &Path, mut c: Change) {
        use sha2::{Digest, Sha256};
        use std::io::Write;
        let f = path(ao_data);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        c.prev = text.lines().rfind(|l| !l.trim().is_empty()).map(|l| Sha256::digest(l.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()).unwrap_or_default();
        let line = serde_json::to_string(&c).unwrap();
        let mut o = std::fs::OpenOptions::new().create(true).append(true).open(&f).unwrap();
        o.write_all(format!("{line}\n").as_bytes()).unwrap();
    }

    fn change(i: usize) -> Change {
        Change { ts: format!("2026-11-28T10:00:{:02}Z", i % 60), account: "anna".into(), action: "set".into(), key: format!("k.{i}"), layer: "global".into(), old: Value::Null, new: serde_json::json!({"prev": "inner", "n": i}), ..Default::default() }
    }

    #[test]
    fn the_journal_writes_the_bytes_the_old_append_wrote() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for i in 0..50 {
            old_append(a.path(), change(i));
            append(b.path(), change(i)).unwrap();
        }
        assert_eq!(std::fs::read(path(a.path())).unwrap(), std::fs::read(path(b.path())).unwrap(), "the same file, byte for byte");
        // a file the old append wrote (blank lines inside) verifies and continues
        let mut t = std::fs::read_to_string(path(a.path())).unwrap();
        t.push('\n');
        std::fs::write(path(a.path()), &t).unwrap();
        assert_eq!(verify(a.path()).unwrap(), 50);
        append(a.path(), change(50)).unwrap();
        assert_eq!(verify(a.path()).unwrap(), 51);
    }

    #[test]
    fn concurrent_writers_keep_the_chain_whole() {
        let d = tempfile::tempdir().unwrap();
        let data = d.path().to_path_buf();
        let (n, m) = (8, 40);
        let hs: Vec<_> = (0..n)
            .map(|w| {
                let data = data.clone();
                std::thread::spawn(move || {
                    for i in 0..m {
                        append(&data, change(w * 1000 + i)).unwrap();
                    }
                })
            })
            .collect();
        hs.into_iter().for_each(|h| h.join().unwrap());
        assert_eq!(verify(&data).unwrap(), n * m);
    }
}

/// `now_rfc3339` before `fndn_prim::time` (the old copy) against the primitive over
/// the shared corpus: the answers differ only by the expected divergences.
#[cfg(test)]
mod civil_differential_now_rfc3339 {
    #[allow(unused_imports)]
    use super::*;

    fn legacy_now_rfc3339(secs: i64) -> String {
        let days = secs.div_euclid(86_400);
        let t = secs.rem_euclid(86_400);
        // the civil calendar from days since 1970-01-01
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + i64::from(m <= 2);
        format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", t / 3600, t / 60 % 60, t % 60)
    }

    #[test]
    fn same_as_before() {
        fndn_prim::fixtures::assert_divergences("civil", "op/cfgs lib audit.rs now_rfc3339", &fndn_prim::fixtures::unix_seconds(true), |s| legacy_now_rfc3339(s.parse().unwrap()), |s| fndn_prim::time::rfc3339(s.parse().unwrap()), &[]);
    }
}
