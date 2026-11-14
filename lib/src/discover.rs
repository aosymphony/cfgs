//! THE CATALOGUES OF THE ESTATE — every family's `specs/configs/
//! settings.yaml`, found where the family is:
//!
//! - installed: `$AO_HOME/<family>/specs/configs/settings.yaml` (`install
//!   host` mirrors a family's `specs/` tree there — the `specs` step);
//! - a fleet of checkouts: `<root>/<family>/specs/configs/settings.yaml` (a
//!   development host, `--catalogue-root`).
//!
//! A catalogue that does not parse or does not pass the check is named and
//! left out; the others stand.

use std::path::{Path, PathBuf};

use crate::catalogue::{check, parse, Catalogue, Setting};

pub const CATALOGUE_REL: &str = "specs/configs/settings.yaml";

/// The catalogues found, by family, and what was wrong with the others.
#[derive(Debug, Default, Clone)]
pub struct Catalogues {
    pub families: Vec<(Catalogue, PathBuf)>,
    pub problems: Vec<String>,
}

impl Catalogues {
    pub fn family(&self, f: &str) -> Option<&Catalogue> {
        self.families.iter().map(|(c, _)| c).find(|c| c.family == f)
    }
    pub fn setting(&self, key: &str) -> Option<&Setting> {
        let fam = key.split('.').next().unwrap_or("");
        self.family(fam).and_then(|c| c.get(key))
    }
    pub fn all(&self) -> impl Iterator<Item = (&Catalogue, &Setting)> {
        self.families.iter().flat_map(|(c, _)| c.settings.iter().map(move |s| (c, s)))
    }
    pub fn is_empty(&self) -> bool {
        self.families.is_empty()
    }
}

/// Read one catalogue file: parsed and checked, or why not.
pub fn read(path: &Path) -> Result<Catalogue, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let c = parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let bad = check(&c);
    if !bad.is_empty() {
        return Err(format!("{}: {}", path.display(), bad.join("; ")));
    }
    Ok(c)
}

fn collect(files: Vec<PathBuf>) -> Catalogues {
    let mut out = Catalogues::default();
    for f in files {
        match read(&f) {
            Ok(c) => {
                if let Some((_, first)) = out.families.iter().find(|(x, _)| x.family == c.family) {
                    out.problems.push(format!("{}: family `{}` is already read from {} — this one is left out", f.display(), c.family, first.display()));
                } else {
                    out.families.push((c, f));
                }
            }
            Err(e) => out.problems.push(e),
        }
    }
    out.families.sort_by(|a, b| a.0.family.cmp(&b.0.family));
    out
}

fn sorted_dirs(root: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir() && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(prefix)))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// The installed families' catalogues under `$AO_HOME`.
pub fn installed(ao_home: &Path) -> Catalogues {
    collect(sorted_dirs(ao_home, "").into_iter().map(|d| d.join(CATALOGUE_REL)).filter(|f| f.is_file()).collect())
}

/// The catalogues of a fleet of checkouts (`<root>/<family>`, each named
/// after its family; a symlink beside them — an old `ao-<family>` alias —
/// is passed over, so no family is read twice).
pub fn fleet(root: &Path) -> Catalogues {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root)
        .map(|rd| rd.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect())
        .unwrap_or_default();
    v.sort();
    collect(v.into_iter().map(|d| d.join(CATALOGUE_REL)).filter(|f| f.is_file()).collect())
}
