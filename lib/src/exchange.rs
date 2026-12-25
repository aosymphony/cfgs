//! THE CONFIGURATION AS ONE FILE (`aoex cfgs export keys | import keys`):
//! the format of the document. One YAML document names every value stored
//! at a layer — `global` (family ao's), `family` (a family's own), `host`
//! (the line of an environment file), `estate` (the estate's records) and
//! `node` (a node's override of a record) — and the keys forced by global.
//! What a value is checked against is the catalogue, at import, before
//! anything is written (the command's work); this module reads and writes
//! the document and refuses one that is not of this kind.
//!
//! ```yaml
//! kind: cfgs-keys
//! version: 1
//! exported: 2026-12-23T10:00:00Z
//! selection: { catalogue_family: demo }
//! values:
//!   - { key: demo.storage.archiver, layer: global, value: tar }
//!   - { key: demo.storage.archiver, layer: family, family: ctnr, value: zip }
//!   - { key: demo.engine.account, layer: host, value: anna }
//! forced: [demo.storage.archiver]
//! ```

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The document's kind.
pub const KIND: &str = "cfgs-keys";
/// The format's version this library reads and writes.
pub const VERSION: u32 = 1;
/// The layers an entry may name.
pub const LAYERS: &[&str] = &["global", "family", "host", "estate", "node"];

/// What was exported: the whole estate (both empty), one catalogue, one group.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Selection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalogue_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// One value stored at one layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub key: String,
    /// global · family · host · estate · node
    pub layer: String,
    /// the family of a `family` layer
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// the node of a `node` override
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    pub value: Value,
}

impl Entry {
    pub fn at(key: &str, layer: &str, family: Option<&str>, node: Option<&str>, value: Value) -> Entry {
        Entry { key: key.into(), layer: layer.into(), family: family.map(str::to_string), node: node.map(str::to_string), value }
    }
    /// Where it is written, in words.
    pub fn place(&self) -> String {
        match (self.layer.as_str(), &self.family, &self.node) {
            ("family", Some(f), _) => format!("{f}'s own value"),
            ("node", _, Some(n)) => format!("node {n}'s override"),
            ("global", _, _) => "global (family ao)".into(),
            ("host", _, _) => "the host's environment line".into(),
            ("estate", _, _) => "the estate's records".into(),
            (l, _, _) => l.to_string(),
        }
    }
}

/// The document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub kind: String,
    pub version: u32,
    #[serde(default)]
    pub exported: String,
    #[serde(default)]
    pub selection: Selection,
    #[serde(default)]
    pub values: Vec<Entry>,
    #[serde(default)]
    pub forced: Vec<String>,
}

impl Document {
    /// An empty document of now.
    pub fn new(catalogue_family: Option<&str>, group: Option<&str>) -> Document {
        Document {
            kind: KIND.into(),
            version: VERSION,
            exported: crate::audit::now_rfc3339(),
            selection: Selection { catalogue_family: catalogue_family.map(str::to_string), group: group.map(str::to_string) },
            values: Vec::new(),
            forced: Vec::new(),
        }
    }

    /// The document as YAML, with a head saying what it is.
    pub fn to_yaml(&self) -> Result<String, String> {
        let body = serde_yaml::to_string(self).map_err(|e| e.to_string())?;
        Ok(format!("# aoex cfgs export keys — the values stored at a layer and the forced keys;\n# `aoex cfgs import keys --file <this file> --dry-run true` shows what it would write\n{body}"))
    }

    /// Read a document; one of another kind, a later version or with an
    /// entry naming no known layer is refused.
    pub fn parse(text: &str) -> Result<Document, String> {
        let d: Document = serde_yaml::from_str(text).map_err(|e| format!("not a cfgs-keys document: {e}"))?;
        if d.kind != KIND {
            return Err(format!("kind `{}` — a cfgs-keys document is written by `aoex cfgs export keys`", d.kind));
        }
        if d.version == 0 || d.version > VERSION {
            return Err(format!("version {} — this cfgs reads version {VERSION}", d.version));
        }
        for (i, e) in d.values.iter().enumerate() {
            if !LAYERS.contains(&e.layer.as_str()) {
                return Err(format!("entry {} ({}): layer `{}` is none of {}", i + 1, e.key, e.layer, LAYERS.join(" | ")));
            }
        }
        Ok(d)
    }
}

/// Write the document whole (a temporary file renamed over it), mode 0600:
/// it may name addresses and accounts.
pub fn write_file(path: &Path, text: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_round_trips_and_a_foreign_one_is_refused() {
        let mut d = Document::new(Some("demo"), None);
        d.values.push(Entry::at("demo.storage.archiver", "global", None, None, Value::String("tar".into())));
        d.values.push(Entry::at("demo.storage.archiver", "family", Some("ctnr"), None, Value::String("zip".into())));
        d.values.push(Entry::at("moni.rules.host.interval-secs", "node", None, Some("ao02"), Value::from(30)));
        d.forced.push("demo.storage.archiver".into());
        let y = d.to_yaml().unwrap();
        assert!(y.starts_with("# aoex cfgs export keys"));
        assert_eq!(Document::parse(&y).unwrap(), d);
        assert!(Document::parse("kind: other\nversion: 1\n").unwrap_err().contains("kind `other`"));
        assert!(Document::parse("kind: cfgs-keys\nversion: 9\n").unwrap_err().contains("version 9"));
        assert!(Document::parse("kind: cfgs-keys\nversion: 1\nvalues: [{key: a.b.c, layer: moon, value: 1}]\n").unwrap_err().contains("layer `moon`"));
        assert!(Document::parse("- nope").is_err());
        assert_eq!(d.values[1].place(), "ctnr's own value");
        assert_eq!(d.values[2].place(), "node ao02's override");
    }

    #[test]
    fn the_file_is_written_whole_and_private() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let f = t.path().join("sub/keys.yaml");
        write_file(&f, "kind: cfgs-keys\n").unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "kind: cfgs-keys\n");
        assert_eq!(std::fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
