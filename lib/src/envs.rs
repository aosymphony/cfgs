//! `aoex cfgs migrate envs` — THE NODE STEP OF A RENAMED VARIABLE
//! (parameter registry wave 4): a setting's variable is derived from its
//! key (`AO_<FAMILY>_<GROUP>_<KEY>`); a setting whose variable was renamed
//! names its former one (`env_legacy`, with the release that refuses it;
//! `env_retired` once that release has come). While the alias lasts every
//! reader takes the derived name first and the former one after; from its
//! release the former name is refused. What a node still holds under a
//! former name is renamed here — the value as written, its quotes and
//! comment kept; the install runs it and stops an activation while one
//! remains.
//!
//! A file holding both names keeps the derived one (it wins for every
//! reader) and loses the former line. Nothing else in the file changes.

use std::path::{Path, PathBuf};

use crate::catalogue::Setting;
use crate::stores::env_file_path;

/// One former variable to rename (or renamed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rename {
    pub file: PathBuf,
    /// 1-based line of the former name
    pub line: usize,
    pub key: String,
    pub from: String,
    pub to: String,
    /// the derived name is already in the file: the former line is dropped
    pub shadowed: bool,
    /// the release that refuses the former name
    pub until: String,
    /// its release has come: no reader takes it any more (`env_retired`)
    pub refused: bool,
}

fn line_name(line: &str) -> Option<&str> {
    fndn_prim::envfile::parse_line(line).map(|(k, _)| k).filter(|k| k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

/// FIND every former variable the node's environment files still hold, for
/// the settings of `settings` that name one.
pub fn scan<'a>(ao_home: &Path, settings: impl IntoIterator<Item = &'a Setting>) -> Vec<Rename> {
    let mut out = Vec::new();
    for s in settings {
        let (Some(to), Some(file)) = (s.env_name(), env_file_path(ao_home, s)) else { continue };
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        let has_new = text.lines().any(|l| line_name(l) == Some(to.as_str()));
        for (from, until, refused) in s.former_envs() {
            for (i, l) in text.lines().enumerate() {
                if line_name(l) == Some(from) {
                    out.push(Rename { file: file.clone(), line: i + 1, key: s.key.clone(), from: from.to_string(), to: to.clone(), shadowed: has_new, until: until.to_string(), refused });
                }
            }
        }
    }
    out
}

/// RENAME in one file: the LAST line of a former name (the one a shell
/// reading the file sees) becomes the derived name, its other lines are
/// dropped; all of them are dropped when the derived name is there. Written whole (tmp + rename),
/// the file's mode kept.
pub fn apply(file: &Path, renames: &[Rename]) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let present: std::collections::BTreeSet<&str> = text.lines().filter_map(line_name).collect();
    let mut last: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for (i, l) in text.lines().enumerate() {
        if let Some(n) = line_name(l) {
            last.insert(n, i);
        }
    }
    let mut out: Vec<String> = Vec::new();
    for (i, l) in text.lines().enumerate() {
        let Some(r) = line_name(l).and_then(|n| renames.iter().find(|r| r.from == n)) else {
            out.push(l.to_string());
            continue;
        };
        if present.contains(r.to.as_str()) || last.get(r.from.as_str()) != Some(&i) {
            continue;
        }
        // the name replaced in place: `export ` and everything after `=` kept
        let at = l.find(r.from.as_str()).ok_or_else(|| format!("{}: {} not found in its line", file.display(), r.from))?;
        out.push(format!("{}{}{}", &l[..at], r.to, &l[at + r.from.len()..]));
    }
    let mut body = out.join("\n");
    body.push('\n');
    let mode = std::fs::metadata(file).map(|m| m.permissions().mode()).unwrap_or(0o644);
    let tmp = file.with_extension(format!("cfgs-envs.{}", std::process::id()));
    std::fs::write(&tmp, body).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode)).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, file).map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(key: &str, legacy: &str) -> Setting {
        let y = format!("{{key: {key}, group: bench, scope: estate, store: env-file, file: config/bnch/bench.env, env_retired: {{name: {legacy}, until: v1.1.37}}, label: l, type: string, default: '', help: h}}");
        serde_yaml::from_str(&y).unwrap()
    }

    #[test]
    fn renames_keep_the_value_and_drop_a_shadowed_former_line() {
        let t = tempfile::tempdir().unwrap();
        let home = t.path();
        std::fs::create_dir_all(home.join("config/bnch")).unwrap();
        std::fs::write(home.join("config/bnch/bench.env"), "# bench\nAO_BENCH_CEPHFS_SIZE=1GiB\nexport AO_BENCH_CEPHFS_SIZE='16GiB' # big\nAO_BENCH_RBD_SIZE=8GiB\nAO_BNCH_BENCH_RBD_SIZE=4GiB\nAO_BENCH_JOBS=8\n").unwrap();
        let ss = [setting("bnch.bench.cephfs.size", "AO_BENCH_CEPHFS_SIZE"), setting("bnch.bench.rbd.size", "AO_BENCH_RBD_SIZE")];
        let found = scan(home, ss.iter());
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found.iter().any(|r| r.from == "AO_BENCH_RBD_SIZE" && r.shadowed));
        assert!(found.iter().all(|r| r.refused && r.until == "v1.1.37"), "a retired name is found as refused");
        apply(&home.join("config/bnch/bench.env"), &found).unwrap();
        assert_eq!(
            std::fs::read_to_string(home.join("config/bnch/bench.env")).unwrap(),
            "# bench\nexport AO_BNCH_BENCH_CEPHFS_SIZE='16GiB' # big\nAO_BNCH_BENCH_RBD_SIZE=4GiB\nAO_BENCH_JOBS=8\n"
        );
        assert!(scan(home, ss.iter()).is_empty(), "a second run finds nothing");
    }
}
