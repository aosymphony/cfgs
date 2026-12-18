//! THE GROUPS OF THE CONFIGURATION (user-ruled 2026-10-27: "please do also
//! a grouping of the config items") — ONE vocabulary for the whole fleet,
//! owned here: `specs/configs/groups.yaml` of ao-cfgs, embedded. Every
//! setting of every catalogue names exactly one group (`group: <id>`); the
//! catalogue check refuses an unknown one and a setting without one. The
//! order of the file is the order of the Configuration window's windows
//! and of `aoex cfgs list keys` / `help`.

use serde::{Deserialize, Serialize};

/// The vocabulary, as shipped.
pub const GROUPS_YAML: &str = include_str!("../../specs/configs/groups.yaml");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub help: String,
}

#[derive(Deserialize)]
struct File {
    groups: Vec<Group>,
}

/// Parse a vocabulary: ids unique, lower-case words, each with a title.
pub fn parse(yaml: &str) -> Result<Vec<Group>, String> {
    let f: File = serde_yaml::from_str(yaml).map_err(|e| format!("groups vocabulary: {e}"))?;
    let mut seen = std::collections::BTreeSet::new();
    for g in &f.groups {
        if g.id.is_empty() || !g.id.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
            return Err(format!("groups vocabulary: `{}` is not a group id (lower-case letters and -)", g.id));
        }
        if !seen.insert(g.id.clone()) {
            return Err(format!("groups vocabulary: `{}` is there twice", g.id));
        }
        if g.title.trim().is_empty() {
            return Err(format!("groups vocabulary: `{}` has no title", g.id));
        }
    }
    if f.groups.is_empty() {
        return Err("groups vocabulary: no group".into());
    }
    Ok(f.groups)
}

/// The fleet's groups, in their order.
pub fn all() -> &'static [Group] {
    static G: std::sync::OnceLock<Vec<Group>> = std::sync::OnceLock::new();
    G.get_or_init(|| parse(GROUPS_YAML).expect("the shipped groups vocabulary parses (a unit test proves it)"))
}

pub fn get(id: &str) -> Option<&'static Group> {
    all().iter().find(|g| g.id == id)
}

pub fn ids() -> Vec<&'static str> {
    all().iter().map(|g| g.id.as_str()).collect()
}

/// A group's place in the order (an unknown one last).
pub fn rank(id: &str) -> usize {
    all().iter().position(|g| g.id == id).unwrap_or(usize::MAX)
}
