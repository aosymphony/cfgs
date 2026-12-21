//! THE ESTATE'S RECORDS — store `estate-records` (USER 11-28: the moni rule
//! set "customizable in configuration", one source for every node).
//!
//! A family keeps a YAML file of records in the ESTATE STORE — the shared
//! filesystem every node mounts (`AO_ESTATE_STORE`, else the store the node
//! was written into, `$AO_DATA/estm/estate-store`, else `$AO_DATA/cephfs/
//! estate` where it is there — the estate inventory's rule); without one,
//! `$AO_HOME/config/<file>`. Every node reads the same file: there is
//! nothing to copy and nothing to drift.
//!
//! A RECORD KEY names one field of one record: `moni.rules.<rule>.
//! interval-secs` is the key-value `interval-secs` of every rule; `aoex cfgs
//! set key --key moni.rules.host.interval-secs --value 30` writes
//!
//! ```yaml
//! rules:
//!   host:
//!     interval-secs: 30
//! ```
//!
//! and `--node ao02` (a setting with `nodes: true`) that node's override
//! beside it (`rules: {host: {nodes: {ao02: {interval-secs: 30}}}}`). A plain
//! key of the store is a top-level field (`moni.ruleset.evaluator` →
//! `evaluator:`). A reset removes the field (and the record, the map, once
//! empty): the family's own value holds again. The file is written whole
//! (a temporary file renamed over it), every other record and field kept.

use std::path::{Path, PathBuf};

use serde_json::Value;
use serde_yaml::{Mapping, Value as Y};

use crate::catalogue::Setting;

/// The estate store this node names, else none.
pub fn estate_store(ao_data: Option<&Path>) -> Option<PathBuf> {
    if let Ok(v) = std::env::var("AO_ESTATE_STORE") {
        let v = v.trim();
        if v == "none" {
            return None;
        }
        if !v.is_empty() {
            return Some(PathBuf::from(v));
        }
    }
    let data = ao_data?;
    for note in [data.join("estm").join("estate-store"), data.join("vvft").join("estate-store")] {
        if let Ok(t) = std::fs::read_to_string(&note) {
            let t = t.trim();
            if t == "none" {
                return None;
            }
            if !t.is_empty() {
                return Some(PathBuf::from(t));
            }
        }
    }
    // the node's own tree (`aoex ao serve store` keeps it), else a shared file system's
    [data.join("estate"), data.join("cephfs").join("estate")].into_iter().find(|d| d.is_dir())
}

/// The records file of a setting: in the estate store, else under
/// `$AO_HOME/config`.
pub fn file_of(ao_home: &Path, ao_data: Option<&Path>, s: &Setting) -> Option<PathBuf> {
    let rel = s.file.as_deref().filter(|f| !f.is_empty() && !f.starts_with('/') && !f.contains(".."))?;
    Some(match estate_store(ao_data) {
        Some(e) => e.join(rel),
        None => ao_home.join("config").join(rel),
    })
}

/// WHERE IN THE FILE a key's value is: the record key's parts after the
/// family (the placeholder filled), a node's override under `nodes:
/// {<node>: …}` before the field; a plain key its field at the top.
pub fn path_of(s: &Setting, key: &str, node: Option<&str>) -> Result<Vec<String>, String> {
    let field = s.store_field();
    let mut p: Vec<String> = match s.placeholder() {
        Some(_) => {
            s.record_of(key).ok_or_else(|| format!("{key}: not a key of {}", s.key))?;
            key.split('.').skip(1).map(str::to_string).collect()
        }
        None => vec![field],
    };
    if let Some(n) = node {
        if !s.nodes {
            return Err(format!("{}: one value for the estate — it does not differ per node (drop --node)", s.key));
        }
        if !crate::catalogue::record_name_ok(n) {
            return Err(format!("--node {n}: a node's name is letters, digits, - and _"));
        }
        let last = p.pop().unwrap_or_default();
        p.push("nodes".into());
        p.push(n.to_string());
        p.push(last);
    }
    Ok(p)
}

fn load(file: &Path) -> Result<Mapping, String> {
    match std::fs::read_to_string(file) {
        Ok(t) if t.trim().is_empty() => Ok(Mapping::new()),
        Ok(t) => match serde_yaml::from_str::<Y>(&t).map_err(|e| format!("{}: {e}", file.display()))? {
            Y::Mapping(m) => Ok(m),
            Y::Null => Ok(Mapping::new()),
            _ => Err(format!("{}: not a map of records", file.display())),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Mapping::new()),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

fn to_json(y: &Y) -> Value {
    serde_json::to_value(y).unwrap_or(Value::Null)
}

fn to_yaml(v: &Value) -> Y {
    serde_yaml::to_value(v).unwrap_or(Y::Null)
}

/// The value stored at `path`, if any.
pub fn get(file: &Path, path: &[String]) -> Result<Option<Value>, String> {
    let m = load(file)?;
    let mut cur = &Y::Mapping(m);
    for k in path {
        match cur.get(k.as_str()) {
            Some(v) => cur = v,
            None => return Ok(None),
        }
    }
    Ok(Some(to_json(cur)))
}

fn set_in(m: &mut Mapping, path: &[String], v: Option<&Value>) -> Option<Value> {
    let (k, rest) = path.split_first()?;
    let key = Y::String(k.clone());
    if rest.is_empty() {
        return match v {
            Some(v) => m.insert(key, to_yaml(v)).map(|o| to_json(&o)),
            None => m.remove(&key).map(|o| to_json(&o)),
        };
    }
    if v.is_none() && !m.contains_key(&key) {
        return None;
    }
    let child = m.entry(key.clone()).or_insert_with(|| Y::Mapping(Mapping::new()));
    if !child.is_mapping() {
        *child = Y::Mapping(Mapping::new());
    }
    let old = set_in(child.as_mapping_mut().expect("a map"), rest, v);
    if child.as_mapping().is_some_and(Mapping::is_empty) {
        m.remove(&key);
    }
    old
}

/// SET (Some) or RESET (None) the value at `path`; the value before is
/// returned. The file is written whole, mode 0644, its directory made.
pub fn set(file: &Path, path: &[String], v: Option<&Value>, head: &str) -> Result<Option<Value>, String> {
    use std::os::unix::fs::PermissionsExt;
    let mut m = load(file)?;
    let old = set_in(&mut m, path, v);
    let body = serde_yaml::to_string(&Y::Mapping(m)).map_err(|e| e.to_string())?;
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let tmp = file.with_extension(format!("yaml.{}.tmp", std::process::id()));
    let text = if body.trim() == "{}" { head.to_string() } else { format!("{head}{body}") };
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o644));
    std::fs::rename(&tmp, file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(old)
}

/// The head a records file is written with.
pub fn head(s: &Setting) -> String {
    format!(
        // former-form: keep (the new form; a placeholder stands where the value is)
        "# THE ESTATE'S RECORDS of family {0} — written by cfgs (aoex cfgs set key --key {0}.… [--node N],\n# the Configuration window); one source for every node. Do not edit by hand.\n",
        s.family()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::parse;

    fn cat() -> crate::Catalogue {
        parse(
            r#"
family: moni
settings:
  - key: moni.rules.<rule>.interval-secs
    group: messages
    scope: estate
    store: estate-records
    file: moni/ruleset.yaml
    label: interval
    type: int
    min: 5
    max: 86400
    default: 60
    nodes: true
    help: The interval.
  - key: moni.ruleset.evaluator
    group: messages
    scope: estate
    store: estate-records
    file: moni/ruleset.yaml
    label: evaluator
    type: string
    default: auto
    help: Who evaluates.
"#,
        )
        .unwrap()
    }

    #[test]
    fn a_record_key_is_checked_found_and_placed() {
        let c = cat();
        assert!(crate::check(&c).is_empty(), "{:?}", crate::check(&c));
        let s = c.get("moni.rules.idp-keycloak.interval-secs").expect("the record key answers for a rule");
        assert_eq!(s.key, "moni.rules.<rule>.interval-secs");
        assert_eq!(s.record_of("moni.rules.idp-keycloak.interval-secs").as_deref(), Some("idp-keycloak"));
        assert!(c.get("moni.rules.a.b.interval-secs").is_none(), "one segment only");
        assert!(c.get("moni.rules.../x.interval-secs").is_none());
        assert_eq!(path_of(s, "moni.rules.host.interval-secs", None).unwrap(), vec!["rules", "host", "interval-secs"]);
        assert_eq!(path_of(s, "moni.rules.host.interval-secs", Some("ao02")).unwrap(), vec!["rules", "host", "nodes", "ao02", "interval-secs"]);
        let e = c.get("moni.ruleset.evaluator").unwrap();
        assert_eq!(path_of(e, "moni.ruleset.evaluator", None).unwrap(), vec!["evaluator"]);
        assert!(path_of(e, "moni.ruleset.evaluator", Some("ao02")).is_err(), "not a per-node value");
    }

    #[test]
    fn set_and_reset_keep_every_other_record() {
        let t = tempfile::tempdir().unwrap();
        let f = t.path().join("moni/ruleset.yaml");
        let p = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let h = "# head\n";
        assert_eq!(set(&f, &p(&["rules", "host", "interval-secs"]), Some(&Value::from(30)), h).unwrap(), None);
        set(&f, &p(&["rules", "host", "nodes", "ao02", "enabled"]), Some(&Value::Bool(false)), h).unwrap();
        set(&f, &p(&["rules", "keycloak", "min-up"]), Some(&Value::from(2)), h).unwrap();
        let text = std::fs::read_to_string(&f).unwrap();
        assert!(text.starts_with("# head\n"));
        assert_eq!(get(&f, &p(&["rules", "host", "interval-secs"])).unwrap(), Some(Value::from(30)));
        assert_eq!(set(&f, &p(&["rules", "host", "interval-secs"]), Some(&Value::from(45)), h).unwrap(), Some(Value::from(30)));
        assert_eq!(set(&f, &p(&["rules", "host", "nodes", "ao02", "enabled"]), None, h).unwrap(), Some(Value::Bool(false)));
        // the emptied node map and node are gone, the rule's own field stays
        let v: Y = serde_yaml::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert!(v["rules"]["host"].get("nodes").is_none(), "{v:?}");
        assert_eq!(v["rules"]["host"]["interval-secs"], Y::from(45));
        assert_eq!(v["rules"]["keycloak"]["min-up"], Y::from(2));
        // a reset of what is not there changes nothing
        assert_eq!(set(&f, &p(&["rules", "nope", "x"]), None, h).unwrap(), None);
        set(&f, &p(&["rules", "host", "interval-secs"]), None, h).unwrap();
        set(&f, &p(&["rules", "keycloak", "min-up"]), None, h).unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "# head\n", "everything reset: the head alone");
    }

    #[test]
    fn the_file_is_the_estate_stores_else_the_installations() {
        let t = tempfile::tempdir().unwrap();
        let c = cat();
        let s = c.get("moni.ruleset.evaluator").unwrap();
        let (home, data) = (t.path().join("home"), t.path().join("data"));
        // no estate store: under $AO_HOME/config (AO_ESTATE_STORE unset in the test process)
        if std::env::var("AO_ESTATE_STORE").is_err() {
            assert_eq!(file_of(&home, Some(&data), s).unwrap(), home.join("config/moni/ruleset.yaml"));
            std::fs::create_dir_all(data.join("cephfs/estate")).unwrap();
            assert_eq!(file_of(&home, Some(&data), s).unwrap(), data.join("cephfs/estate/moni/ruleset.yaml"));
            std::fs::create_dir_all(data.join("estm")).unwrap();
            std::fs::write(data.join("estm/estate-store"), "/srv/estate\n").unwrap();
            assert_eq!(file_of(&home, Some(&data), s).unwrap(), PathBuf::from("/srv/estate/moni/ruleset.yaml"));
        }
    }

    #[test]
    fn a_number_is_any_finite_number_in_range() {
        let c = parse("family: moni\nsettings:\n  - {key: moni.rules.<rule>.threshold, group: messages, scope: estate, store: estate-records, file: moni/r.yaml, label: t, type: number, default: 1, help: h}\n").unwrap();
        assert!(crate::check(&c).is_empty(), "{:?}", crate::check(&c));
        let s = &c.settings[0];
        assert_eq!(crate::validate(s, &Value::String("0.5".into())).unwrap(), Value::from(0.5));
        assert!(crate::validate(s, &Value::String("x".into())).is_err());
        let bad = parse("family: moni\nsettings:\n  - {key: moni.rules.<rule>.x, group: messages, scope: estate, store: env-file, file: config/x.env, env: X, label: t, type: int, default: 1, help: h}\n").unwrap();
        assert!(crate::check(&bad).iter().any(|e| e.contains("estate-records")), "a record key outside the records is refused");
    }
}
