//! `aoex cfgs migrate units` — THE NODE STEP OF THE SIZE SWEEP: a size
//! carries its unit (fndn_prim's `Bytes`: `KB MB GB TB` powers of 1000,
//! `KiB MiB GiB TiB` powers of 1024; a bare letter like `8G` and a bare
//! number are refused). The release that brought that rule converted every
//! literal of the fleet; what a node holds — its environment files, its
//! stores — is converted here, before the new binaries go live, with the
//! reading the value's family had UNTIL then (a bare letter was binary in
//! every family listed below: `8G` becomes `8GiB`, so the value means what it
//! meant).
//!
//! What is read (relative to `$AO_HOME` / `$AO_DATA`):
//!
//! - the environment files of the size settings ([`ENV_RULES`]): the bench
//!   sizes, the OSD memory target, the vvft class caps' `memory=`, the wfen
//!   broker sizes, the fgui worker memory cap, wl.env's MEMORY_LIMIT;
//! - `config/tape/libraries.yaml` — a cartridge's `capacity:`;
//! - the stored objects that carry parameter values ([`STORE_KEYS`]): every
//!   family's policies (`$AO_DATA/<family>/policies/…`, the version
//!   history left as it was written), wfen's stored workflows, commands and
//!   schedules (`$AO_DATA/wfen/…`) and the broker's bus definitions
//!   (`$AO_DATA/wfen-broker/<bus>/bus.yaml`).
//!
//! Where a family read `KB`/`MB`/`GB` as binary too (a step's memory
//! constraint, the tape capacity), such a value is rewritten to the binary
//! unit it meant (`4GB` → `4GiB`); everywhere else an explicit unit is
//! already right and left alone. A value that is not a size (`auto`, `none`,
//! `0`, a `${VAR}`) is never touched.

use std::path::{Path, PathBuf};

/// How the value's family read a size until the sweep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// a bare `K M G T` was 1024-based; `KB MB GB` meant what they say
    Binary,
    /// every letter was 1024-based, `KB MB GB` included (wfsp's memory
    /// constraint, base's tape capacity, emit's rate)
    BinaryAll,
}

/// Which part of a setting's value holds the size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// the whole value
    Whole,
    /// a comma-separated list of sizes (`1MiB,16MiB`)
    List,
    /// the `name=<size>` item of a comma-separated `k=v` list
    /// (`cpus=8,memory=32G`)
    Item(&'static str),
}

/// One environment variable that holds a size.
#[derive(Debug, Clone, Copy)]
pub struct EnvRule {
    /// the setting's key (cfgs' name for it)
    pub key: &'static str,
    /// the environment file, relative to `$AO_HOME`
    pub file: &'static str,
    /// the variable
    pub var: &'static str,
    pub part: Part,
    pub reading: Reading,
}

/// THE SIZE SETTINGS OF THE ENVIRONMENT FILES.
pub const ENV_RULES: &[EnvRule] = &[
    EnvRule { key: "bnch.bench.cephfs.size", file: "config/bnch/bench.env", var: "AO_BENCH_CEPHFS_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "bnch.bench.rbd.size", file: "config/bnch/bench.env", var: "AO_BENCH_RBD_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "bnch.bench.mirror.size", file: "config/bnch/bench.env", var: "AO_BENCH_MIRROR_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "bnch.bench.s3.sizes", file: "config/bnch/bench.env", var: "AO_BENCH_S3_SIZES", part: Part::List, reading: Reading::Binary },
    // the same settings under their derived variables (parameter wave 4; the
    // former AO_BENCH_* names above are read until their alias ends)
    EnvRule { key: "bnch.bench.cephfs.size", file: "config/bnch/bench.env", var: "AO_BNCH_BENCH_CEPHFS_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "bnch.bench.rbd.size", file: "config/bnch/bench.env", var: "AO_BNCH_BENCH_RBD_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "bnch.bench.mirror.size", file: "config/bnch/bench.env", var: "AO_BNCH_BENCH_MIRROR_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "bnch.bench.s3.sizes", file: "config/bnch/bench.env", var: "AO_BNCH_BENCH_S3_SIZES", part: Part::List, reading: Reading::Binary },
    EnvRule { key: "ao.ceph.osd.memory-target", file: "config/ao/ceph.env", var: "AO_CEPH_OSD_MEMORY_TARGET", part: Part::Whole, reading: Reading::BinaryAll },
    EnvRule { key: "vvft.class.lab.caps", file: "config/vvft/vvft.env", var: "AO_VVFT_CLASS_LAB_CAPS", part: Part::Item("memory"), reading: Reading::Binary },
    EnvRule { key: "vvft.class.test.caps", file: "config/vvft/vvft.env", var: "AO_VVFT_CLASS_TEST_CAPS", part: Part::Item("memory"), reading: Reading::Binary },
    EnvRule { key: "vvft.class.service.caps", file: "config/vvft/vvft.env", var: "AO_VVFT_CLASS_SERVICE_CAPS", part: Part::Item("memory"), reading: Reading::Binary },
    EnvRule { key: "wfen.broker.estate-size", file: "config/wfen.env", var: "AO_WFEN_BROKER_ESTATE_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "wfen.broker.family-size", file: "config/wfen.env", var: "AO_WFEN_BROKER_FAMILY_SIZE", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "fgui.worker.mem-max", file: "config/fgui.env", var: "AO_FGUI_WORKER_MEM_MAX", part: Part::Whole, reading: Reading::Binary },
    EnvRule { key: "wlen.memory-limit", file: "config/wl.env", var: "MEMORY_LIMIT", part: Part::Whole, reading: Reading::BinaryAll },
];

/// THE KEYS OF THE STORED OBJECTS that hold a size, with their reading.
pub const STORE_KEYS: &[(&str, Reading)] = &[
    ("container-max-size", Reading::Binary),
    ("full-container-min-size", Reading::Binary),
    ("container-archiver-frame-size", Reading::Binary),
    ("CONTAINER_MAX_SIZE", Reading::Binary),
    ("FULL_CONTAINER_MIN_SIZE", Reading::Binary),
    ("CONTAINER_ARCHIVER_FRAME_SIZE", Reading::Binary),
    ("MEMORY_LIMIT", Reading::BinaryAll),
    ("memory", Reading::BinaryAll),
    ("retention-size", Reading::Binary),
    ("max-event-size", Reading::Binary),
];

/// One value to convert (or converted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// the file
    pub file: PathBuf,
    /// 1-based line
    pub line: usize,
    /// the setting key or the store key
    pub key: String,
    /// the value as found, and as it becomes
    pub before: String,
    pub after: String,
}

/// ONE SIZE TOKEN with the family's old reading → its explicit form, or
/// None when it needs no change (already explicit, or no size at all).
pub fn convert_token(t: &str, reading: Reading) -> Option<String> {
    let s = t.trim();
    if s.is_empty() || s.contains('$') {
        return None;
    }
    let digits = s.bytes().take_while(|b| b.is_ascii_digit() || *b == b'.').count();
    if digits == 0 {
        return None;
    }
    let (num, unit) = s.split_at(digits);
    if num.parse::<f64>().is_err() {
        return None;
    }
    let unit = unit.trim();
    let letter = |u: &str| u.chars().next().map(|c| c.to_ascii_uppercase());
    match unit.to_ascii_lowercase().as_str() {
        // a bare number: bytes (every family read it so); 0 stays 0
        "" => (num.parse::<f64>().ok()? != 0.0).then(|| format!("{num}B")),
        // a bare letter: the binary unit it meant
        "k" | "m" | "g" | "t" | "p" => Some(format!("{num}{}iB", letter(unit)?)),
        // `Gi` (Kubernetes-like, Ceph): the binary unit
        "ki" | "mi" | "gi" | "ti" | "pi" => Some(format!("{num}{}iB", letter(unit)?)),
        // `KB MB GB` where the family read them as binary
        "kb" | "mb" | "gb" | "tb" | "pb" if reading == Reading::BinaryAll => Some(format!("{num}{}iB", letter(unit)?)),
        _ => None,
    }
}

/// A VALUE (a whole value, a list, or a `k=v` item) → its explicit form.
pub fn convert_value(v: &str, part: Part, reading: Reading) -> Option<String> {
    match part {
        Part::Whole => convert_token(v, reading),
        Part::List => {
            let parts: Vec<&str> = v.split(',').collect();
            let new: Vec<String> = parts.iter().map(|p| convert_token(p, reading).unwrap_or_else(|| p.trim().to_string())).collect();
            let joined = new.join(",");
            (joined != v).then_some(joined).filter(|_| parts.iter().any(|p| convert_token(p, reading).is_some()))
        }
        Part::Item(name) => {
            let mut changed = false;
            let out: Vec<String> = v
                .split(',')
                .map(|item| match item.split_once('=') {
                    Some((k, x)) if k.trim() == name => match convert_token(x, reading) {
                        Some(n) => {
                            changed = true;
                            format!("{}={n}", k.trim())
                        }
                        None => item.to_string(),
                    },
                    _ => item.to_string(),
                })
                .collect();
            changed.then(|| out.join(","))
        }
    }
}

/// Split an env-file line into (prefix up to the value, the value without
/// its quotes, the quote, the rest after the value).
fn env_value<'a>(line: &'a str, var: &str) -> Option<(&'a str, &'a str, &'a str, &'a str)> {
    let t = line.trim_start();
    let t = t.strip_prefix("export ").unwrap_or(t).trim_start();
    let rest = t.strip_prefix(var)?.strip_prefix('=')?;
    let at = line.len() - rest.len();
    let prefix = &line[..at];
    match rest.chars().next() {
        Some(q @ ('"' | '\'')) => {
            let body = &rest[1..];
            let end = body.find(q)?;
            Some((prefix, &body[..end], &rest[..1], &body[end..]))
        }
        _ => {
            let end = rest.find(|c: char| c.is_whitespace() || c == '#').unwrap_or(rest.len());
            Some((prefix, &rest[..end], "", &rest[end..]))
        }
    }
}

/// Split a YAML line `  key: value  # c` (value maybe quoted) into
/// (prefix, value, quote, rest), for `key` exactly.
fn yaml_value<'a>(line: &'a str, key: &str) -> Option<(&'a str, &'a str, &'a str, &'a str)> {
    let t = line.trim_start();
    let t = t.strip_prefix("- ").unwrap_or(t);
    let rest = t.strip_prefix(key)?.strip_prefix(':')?;
    let rest_trim = rest.trim_start();
    let at = line.len() - rest_trim.len();
    let (prefix, body) = line.split_at(at);
    let (q, body) = match body.chars().next() {
        Some(c @ ('"' | '\'')) => (&line[at..at + c.len_utf8()], &body[1..]),
        _ => ("", body),
    };
    let end = if q.is_empty() { body.find(" #").unwrap_or(body.len()) } else { body.find(q)? };
    let v = body[..end].trim_end();
    if v.is_empty() {
        return None;
    }
    Some((prefix, v, q, &body[v.len()..]))
}

/// FIND every value to convert under the roots.
pub fn scan(ao_home: &Path, ao_data: Option<&Path>) -> Vec<Change> {
    let mut out = Vec::new();
    for r in ENV_RULES {
        let f = ao_home.join(r.file);
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for (i, line) in text.lines().enumerate() {
            if line.trim_start().starts_with('#') {
                continue;
            }
            if let Some((_, v, _, _)) = env_value(line, r.var) {
                if let Some(a) = convert_value(v, r.part, r.reading) {
                    out.push(Change { file: f.clone(), line: i + 1, key: r.key.to_string(), before: v.to_string(), after: a });
                }
            }
        }
    }
    // the tape libraries: a cartridge's capacity
    yaml_file(&ao_home.join("config/tape/libraries.yaml"), &[("capacity", Reading::BinaryAll)], &mut out);
    if let Some(data) = ao_data {
        let mut files = Vec::new();
        if let Ok(rd) = std::fs::read_dir(data) {
            for e in rd.flatten() {
                let p = e.path().join("policies");
                if p.is_dir() {
                    walk(&p, &mut files);
                }
            }
        }
        for d in ["wfen/workflows", "wfen/commands", "wfen/schedules", "wfen-broker"] {
            walk(&data.join(d), &mut files);
        }
        files.sort();
        for f in files {
            yaml_file(&f, STORE_KEYS, &mut out);
        }
    }
    out
}

/// Every .yaml/.yml/.json file below `dir`, the version history left out.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if name != "versions" && !name.starts_with('.') {
                walk(&p, out);
            }
        } else if name.ends_with(".yaml") || name.ends_with(".yml") || name.ends_with(".json") {
            out.push(p);
        }
    }
}

fn yaml_file(f: &Path, keys: &[(&str, Reading)], out: &mut Vec<Change>) {
    let Ok(text) = std::fs::read_to_string(f) else { return };
    let json = f.extension().is_some_and(|e| e == "json");
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        for (k, reading) in keys {
            let found = if json { json_value(line, k) } else { yaml_value(line, k) };
            if let Some((_, v, _, _)) = found {
                if let Some(a) = convert_token(v, *reading) {
                    out.push(Change { file: f.to_path_buf(), line: i + 1, key: (*k).to_string(), before: v.to_string(), after: a });
                }
            }
        }
    }
}

/// `"key": "value"` within one JSON line (the first such pair).
fn json_value<'a>(line: &'a str, key: &str) -> Option<(&'a str, &'a str, &'a str, &'a str)> {
    let pat = format!("\"{key}\"");
    let at = line.find(&pat)? + pat.len();
    let rest = line[at..].trim_start().strip_prefix(':')?.trim_start();
    let start = line.len() - rest.len();
    let body = rest.strip_prefix('"')?;
    let end = body.find('"')?;
    Some((&line[..start + 1], &body[..end], "\"", &body[end..]))
}

/// APPLY the changes: each file rewritten once (in place of the old one,
/// its mode kept, and its owner where the process may give a file away — a
/// run as root), only the value of each changed line replaced.
pub fn apply(changes: &[Change]) -> Result<(), String> {
    let mut by_file: std::collections::BTreeMap<&Path, Vec<&Change>> = std::collections::BTreeMap::new();
    for c in changes {
        by_file.entry(c.file.as_path()).or_default().push(c);
    }
    for (f, cs) in by_file {
        let text = std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?;
        let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
        for c in cs {
            let l = lines.get_mut(c.line - 1).ok_or_else(|| format!("{}:{}: the file changed under the step", f.display(), c.line))?;
            let at = l.find(&c.before).ok_or_else(|| format!("{}:{}: `{}` is no longer there", f.display(), c.line, c.before))?;
            l.replace_range(at..at + c.before.len(), &c.after);
        }
        let tmp = f.with_extension(format!("{}.units-tmp", f.extension().and_then(|e| e.to_str()).unwrap_or("x")));
        std::fs::write(&tmp, lines.join("\n")).map_err(|e| format!("{}: {e}", tmp.display()))?;
        if let Ok(m) = std::fs::metadata(f) {
            use std::os::unix::fs::MetadataExt;
            let _ = std::fs::set_permissions(&tmp, m.permissions());
            let _ = std::os::unix::fs::chown(&tmp, Some(m.uid()), Some(m.gid()));
        }
        if let Err(e) = std::fs::rename(&tmp, f) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("{}: {e}", f.display()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_suffix_takes_the_unit_it_meant() {
        assert_eq!(convert_token("8G", Reading::Binary).as_deref(), Some("8GiB"));
        assert_eq!(convert_token("512m", Reading::Binary).as_deref(), Some("512MiB"));
        assert_eq!(convert_token("1.5G", Reading::Binary).as_deref(), Some("1.5GiB"));
        assert_eq!(convert_token("8589934592", Reading::Binary).as_deref(), Some("8589934592B"));
        assert_eq!(convert_token("4Gi", Reading::Binary).as_deref(), Some("4GiB"));
        // explicit units stay — but KB/MB/GB meant binary where the family read them so
        assert_eq!(convert_token("8GiB", Reading::Binary), None);
        assert_eq!(convert_token("8GB", Reading::Binary), None);
        assert_eq!(convert_token("8GB", Reading::BinaryAll).as_deref(), Some("8GiB"));
        for v in ["auto", "none", "0", "", "${SIZE}", "off"] {
            assert_eq!(convert_token(v, Reading::BinaryAll), None, "{v}");
        }
        // what it writes reads back with the fleet's rule
        for v in ["8G", "512m", "4096", "1.5G", "2T"] {
            let a = convert_token(v, Reading::Binary).unwrap();
            assert!(fndn_prim::value::Bytes::parse(&a).is_ok(), "{v} -> {a}");
        }
        assert_eq!(fndn_prim::value::Bytes::parse(&convert_token("8G", Reading::Binary).unwrap()).unwrap().get(), 8 << 30);
    }

    #[test]
    fn lists_and_items() {
        assert_eq!(convert_value("cpus=8,memory=32G", Part::Item("memory"), Reading::Binary).as_deref(), Some("cpus=8,memory=32GiB"));
        assert_eq!(convert_value("cpus=8,memory=32GiB", Part::Item("memory"), Reading::Binary), None);
        assert_eq!(convert_value("cpus=8", Part::Item("memory"), Reading::Binary), None);
        assert_eq!(convert_value("1M,16MiB,64M", Part::List, Reading::Binary).as_deref(), Some("1MiB,16MiB,64MiB"));
        assert_eq!(convert_value("1MiB,16MiB", Part::List, Reading::Binary), None);
    }

    #[test]
    fn the_files_are_found_rewritten_and_found_clean() {
        let d = tempfile::tempdir().unwrap();
        let (home, data) = (d.path().join("home"), d.path().join("data"));
        std::fs::create_dir_all(home.join("config/bnch")).unwrap();
        std::fs::create_dir_all(home.join("config/ao")).unwrap();
        std::fs::create_dir_all(home.join("config/vvft")).unwrap();
        std::fs::create_dir_all(home.join("config/tape")).unwrap();
        std::fs::write(home.join("config/bnch/bench.env"), "# the bench\nAO_BENCH_CEPHFS_SIZE=16G\nexport AO_BENCH_RBD_SIZE=\"8GiB\"\nAO_BENCH_MIRROR_SIZE='4G' # a comment\nAO_BENCH_JOBS=8\n").unwrap();
        std::fs::write(home.join("config/ao/ceph.env"), "AO_CEPH_OSD_MEMORY_TARGET=auto\n").unwrap();
        std::fs::write(home.join("config/vvft/vvft.env"), "AO_VVFT_CLASS_LAB_CAPS=cpus=8,memory=32G\n").unwrap();
        std::fs::write(home.join("config/tape/libraries.yaml"), "libraries:\n  emu:\n    capacity: 12T\n    block_size: 65536\n").unwrap();
        std::fs::create_dir_all(data.join("pkmg/policies/pack/versions")).unwrap();
        std::fs::write(data.join("pkmg/policies/pack/big.yaml"), "name: big\nparameters:\n  container-max-size: '2G'\n  mode: full\n").unwrap();
        std::fs::write(data.join("pkmg/policies/pack/versions/big.1.yaml"), "container-max-size: '1G'\n").unwrap();
        std::fs::create_dir_all(data.join("wfen/workflows")).unwrap();
        std::fs::write(data.join("wfen/workflows/w.yaml"), "variables:\n  MEMORY_LIMIT: 4GB\ntasks:\n- name: a\n  constraints:\n    memory: 512M\n").unwrap();
        let found = scan(&home, Some(&data));
        let got: Vec<(String, String, String)> = found.iter().map(|c| (c.key.clone(), c.before.clone(), c.after.clone())).collect();
        assert_eq!(
            got,
            vec![
                ("bnch.bench.cephfs.size".into(), "16G".into(), "16GiB".into()),
                ("bnch.bench.mirror.size".into(), "4G".into(), "4GiB".into()),
                ("vvft.class.lab.caps".into(), "cpus=8,memory=32G".into(), "cpus=8,memory=32GiB".into()),
                ("capacity".into(), "12T".into(), "12TiB".into()),
                ("container-max-size".into(), "2G".into(), "2GiB".into()),
                ("MEMORY_LIMIT".into(), "4GB".into(), "4GiB".into()),
                ("memory".into(), "512M".into(), "512MiB".into()),
            ]
        );
        apply(&found).unwrap();
        assert!(scan(&home, Some(&data)).is_empty(), "nothing left");
        assert_eq!(std::fs::read_to_string(home.join("config/bnch/bench.env")).unwrap(), "# the bench\nAO_BENCH_CEPHFS_SIZE=16GiB\nexport AO_BENCH_RBD_SIZE=\"8GiB\"\nAO_BENCH_MIRROR_SIZE='4GiB' # a comment\nAO_BENCH_JOBS=8\n");
        assert_eq!(std::fs::read_to_string(data.join("pkmg/policies/pack/big.yaml")).unwrap(), "name: big\nparameters:\n  container-max-size: '2GiB'\n  mode: full\n");
        assert_eq!(std::fs::read_to_string(data.join("pkmg/policies/pack/versions/big.1.yaml")).unwrap(), "container-max-size: '1G'\n", "the history is left as written");
    }
}
