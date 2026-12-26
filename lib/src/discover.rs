//! THE CATALOGUES OF THE ESTATE — every family's `specs/configs/
//! settings.yaml`, found where the family is:
//!
//! - installed: `$AO_HOME/<family>/specs/configs/settings.yaml` (`install
//!   host` mirrors a family's `specs/` tree there — the `specs` step);
//! - a fleet of checkouts: `<checkout>/specs/configs/settings.yaml`, each
//!   checkout where the fleet's layout puts it (`<root>/op/<family>`,
//!   `cl/…`, `in/…`; a flat fleet `<root>/<family>`) — a development host,
//!   `--catalogue-root`.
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
    /// The family's catalogue — by its name of today, else by a former name
    /// ([`Catalogue::formerly`]) of a family renamed in the last release.
    pub fn family(&self, f: &str) -> Option<&Catalogue> {
        self.families.iter().map(|(c, _)| c).find(|c| c.family == f).or_else(|| self.families.iter().map(|(c, _)| c).find(|c| c.answers_to_family(f)))
    }
    pub fn setting(&self, key: &str) -> Option<&Setting> {
        let fam = key.split('.').next().unwrap_or("");
        self.family(fam).and_then(|c| c.get(key))
    }
    /// WHY A FAMILY'S OLD NAME IS REFUSED — `word` is a family or a key under
    /// a name whose one release is over ([`Catalogue::retired`]): the line
    /// that names the word of today; `None` for every other word.
    pub fn old_name(&self, word: &str) -> Option<String> {
        let (c, now) = self.families.iter().find_map(|(c, _)| c.refused(word).map(|n| (c, n)))?;
        let was = word.split('.').next().unwrap_or(word);
        Some(format!("`{word}` is an old name: the family {was} was renamed to {} — use `{now}`", c.family))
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

/// The catalogues of a fleet of checkouts (`checkout_dirs`: each checkout
/// named after its family; a symlink beside them — a compatibility alias —
/// is passed over, so no family is read twice).
pub fn fleet(root: &Path) -> Catalogues {
    collect(checkout_dirs(&fleet_root(root)).into_iter().map(|d| d.join(CATALOGUE_REL)).filter(|f| f.is_file()).collect())
}

const SIDES: [&str; 4] = ["op", "cl", "internal", "in"];

/// The fleet root a directory stands for: a side directory of the layout
/// (op/, cl/, internal/ with an op/ beside it) or a checkout inside one stands for
/// the directory above it; any other directory (a flat fleet) is the root
/// itself, returned as given.
pub(crate) fn fleet_root(dir: &Path) -> PathBuf {
    let real = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let side = |d: &Path| d.file_name().and_then(|n| n.to_str()).is_some_and(|n| SIDES.contains(&n)) && d.parent().is_some_and(|r| r.join("op").is_dir());
    if side(&real) {
        return real.parent().map(Path::to_path_buf).unwrap_or(real);
    }
    match real.parent() {
        Some(p) if side(p) => p.parent().map(Path::to_path_buf).unwrap_or(real),
        _ => dir.to_path_buf(),
    }
}

/// The checkout of a family in a fleet root: the first of op/<x>, cl/<x>,
/// internal/<x>, <x> that exists (a split family's open checkout before its
/// closed one); nothing there → op/<x> on a layout fleet, else <x>.
pub(crate) fn checkout_dir(root: &Path, family: &str) -> PathBuf {
    let found = SIDES.iter().map(|s| root.join(s).join(family)).chain([root.join(family)]).find(|d| d.is_dir());
    found.unwrap_or_else(|| if root.join("op").is_dir() { root.join("op").join(family) } else { root.join(family) })
}

/// Every checkout of a fleet root, sorted by family: the directories under
/// op/, cl/, internal/ and the root itself (symlinks passed over), the first per
/// family name (op before cl: a split family is its open checkout).
fn checkout_dirs(root: &Path) -> Vec<PathBuf> {
    let mut seen: std::collections::BTreeMap<String, PathBuf> = Default::default();
    for d in SIDES.iter().map(|s| root.join(s)).chain([root.to_path_buf()]) {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
            let name = e.file_name().to_string_lossy().to_string();
            if !(d == root && SIDES.contains(&name.as_str())) {
                seen.entry(name).or_insert_with(|| e.path());
            }
        }
    }
    seen.into_values().collect()
}
