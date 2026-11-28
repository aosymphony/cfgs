//! THE AUDIT OF SETTING CHANGES: who set, reset or forced which setting,
//! where (the layer, the family, the environment file), when, and from what
//! to what. One JSON line per change in `$AO_DATA/state/cfgs/audit.jsonl`
//! (0600), each carrying the SHA-256 of the line before it (`prev`) — a
//! removed or edited line breaks the chain ([`verify`]). Written by every
//! writer of a setting that uses this library (`aoex cfgs set kv | reset key |
//! force key`); read by `aoex cfgs list changes`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// One change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Change {
    /// when (RFC 3339, UTC)
    pub ts: String,
    /// who: the account of the session, else the OS user
    pub account: String,
    /// `set` · `reset` · `force` · `unforce`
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
    /// the SHA-256 of the line before (empty: the first)
    #[serde(default)]
    pub prev: String,
}

/// Where the audit is.
pub fn path(ao_data: &Path) -> PathBuf {
    ao_data.join("state").join("cfgs").join("audit.jsonl")
}

fn sha256_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// The current time, RFC 3339 UTC (seconds).
pub fn now_rfc3339() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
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

/// Append one change (its `ts` and `prev` filled here).
pub fn append(ao_data: &Path, mut c: Change) -> Result<(), String> {
    use std::io::Write;
    let f = path(ao_data);
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let text = std::fs::read_to_string(&f).unwrap_or_default();
    c.prev = text.lines().rfind(|l| !l.trim().is_empty()).map(sha256_hex).unwrap_or_default();
    if c.ts.is_empty() {
        c.ts = now_rfc3339();
    }
    let line = serde_json::to_string(&c).map_err(|e| e.to_string())?;
    let mut o = std::fs::OpenOptions::new().create(true).append(true).open(&f).map_err(|e| format!("{}: {e}", f.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600));
    }
    o.write_all(format!("{line}\n").as_bytes()).map_err(|e| format!("{}: {e}", f.display()))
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
    let text = std::fs::read_to_string(path(ao_data)).unwrap_or_default();
    let mut prev = String::new();
    let mut n = 0;
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let c: Change = serde_json::from_str(l).map_err(|e| format!("line {}: {e}", i + 1))?;
        if c.prev != prev {
            return Err(format!("line {}: the chain is broken (a line before it was removed or edited)", i + 1));
        }
        prev = sha256_hex(l);
        n += 1;
    }
    Ok(n)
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
}
