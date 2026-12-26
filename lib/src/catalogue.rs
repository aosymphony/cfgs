//! THE CATALOGUE — one per family, `specs/configs/settings.yaml` (user-ruled
//! 2026-10-15: "i want to change the configs not only in the browser but
//! also on the command line (with an extensive help)"; "configs do not only
//! control the gui" → the family cfgs owns the format).
//!
//! Lifted from the guip daemon's `settings` module with its behaviour kept:
//! the same fields, the same check, the same validation of a value from a
//! browser (typed JSON) or a command line (a string). Widened for every
//! family: the `estate` scope, the `env-file` store (`file` names it), the
//! `url` type, and `applies` — when a change takes effect.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalogue {
    pub family: String,
    /// THE FAMILY'S FORMER NAMES, for one release after a rename: a key
    /// `<former>.<part>.<name>` answers as `<family>.<part>.<name>` (`get`,
    /// `set`, `reset`, `force`, `help` name the key of today); a former
    /// key ([`Setting::aliases`]) may start with one. A former name equal
    /// to the family (a catalogue before its rename's sweep) changes
    /// nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formerly: Vec<String>,
    /// THE FORMER NAMES WHOSE ONE RELEASE IS OVER (moved here from
    /// `formerly`): a key or a catalogue named by one is refused, and the
    /// refusal says the name of today ([`Catalogue::refused`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired: Vec<String>,
    #[serde(default)]
    pub sections: Vec<Section>,
    #[serde(default)]
    pub settings: Vec<Setting>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub help: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    pub value: String,
    #[serde(default)]
    pub meaning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Example {
    pub value: String,
    #[serde(default)]
    pub gives: String,
}

/// A renamed variable's former name and the release that refuses it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnvLegacy {
    pub name: String,
    /// `vX.Y.Z`: from this release the former name is no longer read
    pub until: String,
}

/// Where the GUI keeps its browser copy of a user setting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuiCopy {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(default = "as_string", rename = "as")]
    pub encoding: String,
}
fn as_string() -> String {
    "string".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    /// THE GROUP (user-ruled 2026-10-27: "please do also a grouping of the
    /// config items"): one of the fleet's vocabulary (`crate::groups`,
    /// ao-cfgs specs/configs/groups.yaml) — every setting exactly one.
    #[serde(default)]
    pub group: String,
    /// A family's own section, from before the groups: read when a
    /// catalogue still names one (it must then be declared), never needed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    pub scope: String,
    pub store: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// THE VARIABLE of an environment setting: derived from the key
    /// (`fndn_prim::envname::setting_env`: `<family>.<group>.<key>` →
    /// `AO_<FAMILY>_<GROUP>_<KEY>`) when the catalogue leaves it out
    /// ([`Setting::env_name`]); written, it is the derived name, a fleet
    /// variable the parameter registry declares (`AO_WL`, `AO_WF`), or a
    /// name the registry still lists as pending (op/ao specs/params/envs.yaml
    /// — check-params E13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,
    /// THE FORMER VARIABLE of a renamed environment setting, still read
    /// until its release ([`EnvLegacy`]): the variable wins when both are
    /// set; `set`/`reset` write the variable and take the former line out;
    /// `aoex cfgs migrate envs` renames what a node still holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_legacy: Option<EnvLegacy>,
    /// THE FORMER VARIABLE of a renamed environment setting whose release
    /// is over (an `env_legacy` past its `until` moves here): no reader
    /// takes it; a node's file still holding it is refused, naming the
    /// variable — `aoex cfgs migrate envs` renames it (the install runs it
    /// and stops an activation while one remains).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_retired: Option<EnvLegacy>,
    /// THE PARAMETER this setting is the default of (a registry id, the flag
    /// as typed: `workload`, `bench-cephfs-size`): the commands whose
    /// `--<id>` (or card variable `<ID>`) is not given take the setting —
    /// `aoex cfgs help` and the command's help name each other
    /// (check-params E15 checks the parameter exists and reads this
    /// setting's variable).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// For store env-file: the file, relative to `$AO_HOME`
    /// (`config/wfen.env`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: String,
    /// an enum's values; a map's names (a choice of fields, each on or
    /// off) — a map without them takes any name
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<Choice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    pub default: Value,
    #[serde(default)]
    pub help: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<Example>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gui: Option<GuiCopy>,
    /// WHEN A CHANGE TAKES EFFECT: `now` (the running daemon applies it),
    /// `next-command` (every command started afterwards reads it), or
    /// `restart:<unit>` (a running service reads it at its start). Empty is
    /// `now`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applies: Vec<String>,
    /// FORMER KEYS of a renamed setting, accepted for one release by
    /// `get`, `set`, `reset`, `force` and `help` (the reader names the new
    /// key). The stored value does not move: the store, `env` and `field`
    /// stay what they were. A former key may break the `<family>.<part>.
    /// <name>` shape (that is why it was renamed), but it starts with the
    /// family and names no other setting.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// store estate-records: the value may differ per NODE of the estate
    /// (`set key … --node N` writes that node's override beside the
    /// estate-wide value).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nodes: bool,
    /// AN ENVIRONMENT SETTING OF THE HOST ALONE (`host_only: true`): it has
    /// no family and no account layer (`envlayers`) — what a family must
    /// not differ in, beyond the kinds that are never layered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub host_only: bool,
    /// An environment setting an ACCOUNT may have its own value of
    /// (`accounts: true`), over the family's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub accounts: bool,
}

impl Setting {
    /// The key or one of the former keys ([`Setting::aliases`]).
    pub fn answers_to(&self, key: &str) -> bool {
        self.key == key || self.aliases.iter().any(|a| a == key)
    }
    /// A RECORD KEY's placeholder: the one segment written `<name>`
    /// (`moni.rules.<rule>.interval-secs` — one key-value per rule of the
    /// family's records); `None` for a plain key.
    pub fn placeholder(&self) -> Option<(usize, &str)> {
        self.key.split('.').enumerate().find_map(|(i, p)| p.strip_prefix('<').and_then(|p| p.strip_suffix('>')).map(|n| (i, n)))
    }
    /// The record a concrete key names under this record key
    /// (`moni.rules.host.interval-secs` → `host`); `None` when it does not
    /// match. A record's name: letters, digits, `-` and `_`, not hidden.
    pub fn record_of(&self, key: &str) -> Option<String> {
        let (at, _) = self.placeholder()?;
        let want: Vec<&str> = self.key.split('.').collect();
        let got: Vec<&str> = key.split('.').collect();
        if want.len() != got.len() {
            return None;
        }
        for (i, (w, g)) in want.iter().zip(&got).enumerate() {
            if i == at {
                if !record_name_ok(g) {
                    return None;
                }
            } else if w != g {
                return None;
            }
        }
        Some(got[at].to_string())
    }
    /// THE VARIABLE of an environment setting: `env` as written, else the
    /// name derived from the key; `None` for a setting in no environment
    /// file.
    pub fn env_name(&self) -> Option<String> {
        if !env_store(&self.store) {
            return self.env.clone();
        }
        self.env.clone().or_else(|| fndn_prim::envname::setting_env(&self.key))
    }
    /// The former variable still read ([`EnvLegacy`]).
    pub fn legacy_env(&self) -> Option<&str> {
        self.env_legacy.as_ref().map(|l| l.name.as_str())
    }
    /// The former variable refused ([`Setting::env_retired`]).
    pub fn retired_env(&self) -> Option<&str> {
        self.env_retired.as_ref().map(|l| l.name.as_str())
    }
    /// Every former variable a node's file may still hold — `(name, until,
    /// refused)`: the one still read, then the one refused.
    pub fn former_envs(&self) -> Vec<(&str, &str, bool)> {
        let mut out = Vec::new();
        if let Some(l) = &self.env_legacy {
            out.push((l.name.as_str(), l.until.as_str(), false));
        }
        if let Some(l) = &self.env_retired {
            out.push((l.name.as_str(), l.until.as_str(), true));
        }
        out
    }
    pub fn is_user(&self) -> bool {
        self.scope == "user"
    }
    /// The name inside the store: `field`, else the key's last part.
    pub fn store_field(&self) -> String {
        self.field.clone().unwrap_or_else(|| self.key.rsplit('.').next().unwrap_or(&self.key).to_string())
    }
    /// The family that owns the setting: the key's first part.
    pub fn family(&self) -> &str {
        self.key.split('.').next().unwrap_or("")
    }
    /// The services a running estate must restart for the change to count.
    pub fn restarts(&self) -> Vec<String> {
        self.applies.iter().filter_map(|a| a.strip_prefix("restart:").map(str::to_string)).collect()
    }
    /// When the change counts, in words.
    pub fn applies_text(&self) -> String {
        if self.applies.is_empty() {
            return "at once".into();
        }
        self.applies
            .iter()
            .map(|a| match a.as_str() {
                "now" => "at once".to_string(),
                "next-command" => "from the next command started".to_string(),
                r => match r.strip_prefix("restart:") {
                    Some(u) => format!("after a restart of {u}"),
                    None => r.to_string(),
                },
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// The stores this library knows how to read and write. A catalogue may name
/// others (a family's own); those are shown and refused for a change.
pub const STORES: &[&str] = &["user-prefs", "guip-config", "guip-settings", "guip-auth", "login-policy", "ao-env", "env-file", "cfgs", "estate-records"];
pub const TYPES: &[&str] = &["enum", "int", "number", "bool", "string", "colour", "path", "count", "map", "url", "text", "secret-ref"];

/// A record's name in a record key: letters, digits, `-`, `_`; not hidden,
/// at most 63.
pub fn record_name_ok(n: &str) -> bool {
    !n.is_empty() && n.len() <= 63 && !n.starts_with(['-', '_']) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// THE ESTATE'S RECORDS (store `estate-records`): a family's YAML file of
/// records — `<estate store>/<file>` (the shared filesystem every node
/// mounts), else `$AO_HOME/config/<file>` — one source for every node
/// (`records`).
pub fn records_store(store: &str) -> bool {
    store == "estate-records"
}
pub const SCOPES: &[&str] = &["user", "instance", "estate"];

/// A store a family's GUI daemon keeps (written through the daemon).
pub fn daemon_store(store: &str) -> bool {
    matches!(store, "user-prefs" | "guip-config" | "guip-settings" | "guip-auth" | "login-policy")
}

/// A store kept once for EVERY family's daemon (one write reaches all):
/// the accounts' preferences, the estate's authorization policy and its
/// login policy (the accounts plane's `[policy]`, `aoex usrm login-policy`).
/// The others (guip-config, guip-settings) are one per family.
pub fn shared_store(store: &str) -> bool {
    matches!(store, "user-prefs" | "guip-auth" | "login-policy")
}

/// An environment file of the installation.
pub fn env_store(store: &str) -> bool {
    matches!(store, "ao-env" | "env-file")
}

pub fn parse(yaml: &str) -> Result<Catalogue, String> {
    serde_yaml::from_str(yaml).map_err(|e| format!("settings catalogue: {e}"))
}

impl Catalogue {
    /// The setting by its key, else by a former key (an alias), else by
    /// the key under one of the family's former names.
    pub fn get(&self, key: &str) -> Option<&Setting> {
        self.get_here(key).or_else(|| self.key_of_today(key).and_then(|k| self.get_here(&k)))
    }
    fn get_here(&self, key: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.key == key).or_else(|| self.settings.iter().find(|s| s.answers_to(key))).or_else(|| self.settings.iter().find(|s| s.record_of(key).is_some()))
    }
    /// A key under one of the family's former names ([`Catalogue::formerly`])
    /// written under its name of today; `None` for any other key.
    pub fn key_of_today(&self, key: &str) -> Option<String> {
        self.formerly.iter().filter(|f| **f != self.family).find_map(|f| key.strip_prefix(&format!("{f}.")).map(|rest| format!("{}.{rest}", self.family)))
    }
    /// The family's name or a key of it under a retired name
    /// ([`Catalogue::retired`]), written under the name of today; `None` for
    /// any other word.
    pub fn refused(&self, word: &str) -> Option<String> {
        let (f, rest) = word.split_once('.').map_or((word, None), |(f, r)| (f, Some(r)));
        self.retired.iter().any(|x| x == f).then(|| match rest {
            Some(r) => format!("{}.{r}", self.family),
            None => self.family.clone(),
        })
    }
    /// The family's name of today or one of its former names.
    pub fn answers_to_family(&self, f: &str) -> bool {
        self.family == f || self.formerly.iter().any(|x| x == f)
    }
}

/// WHAT IS WRONG WITH A CATALOGUE — every key owned by the family and
/// unique, every section declared, every type, scope and store known (a
/// store not known is allowed but named), every default a valid value,
/// every user setting with its browser copy, every environment setting
/// with its variable (and file).
pub fn check(c: &Catalogue) -> Vec<String> {
    let mut bad = Vec::new();
    for f in &c.formerly {
        if f.is_empty() || !f.chars().all(|x| x.is_ascii_lowercase() || x.is_ascii_digit()) {
            bad.push(format!("formerly: `{f}` is no family name"));
        }
    }
    for f in &c.retired {
        if f.is_empty() || !f.chars().all(|x| x.is_ascii_lowercase() || x.is_ascii_digit()) {
            bad.push(format!("retired: `{f}` is no family name"));
        } else if *f == c.family || c.formerly.contains(f) {
            bad.push(format!("retired: `{f}` is refused and read (it is the family or one of formerly)"));
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for s in &c.settings {
        if !s.key.starts_with(&format!("{}.", c.family)) {
            bad.push(format!("{}: the key must start with the family `{}.`", s.key, c.family));
        }
        if !seen.insert(s.key.clone()) {
            bad.push(format!("{}: the key is there twice", s.key));
        }
        if let Some(sec) = &s.section {
            if !c.sections.iter().any(|x| &x.id == sec) {
                bad.push(format!("{}: section `{sec}` is not declared", s.key));
            }
        }
        if s.key.split('.').count() < 3 || s.key.split('.').any(str::is_empty) {
            bad.push(format!("{}: the key must be <family>.<part>.<name>", s.key));
        }
        for a in &s.aliases {
            // a renamed family's former key may start with its former name (formerly)
            if !std::iter::once(&c.family).chain(&c.formerly).any(|f| a.starts_with(&format!("{f}."))) || a.split('.').any(str::is_empty) {
                bad.push(format!("{}: the former key `{a}` must start with the family `{}.`", s.key, c.family));
            }
            if c.settings.iter().any(|o| o.key == *a) || c.settings.iter().filter(|o| o.aliases.contains(a)).count() > 1 {
                bad.push(format!("{}: the former key `{a}` names another setting too", s.key));
            }
        }
        if s.group.is_empty() {
            bad.push(format!("{}: no group — every setting names one of {}", s.key, crate::groups::ids().join(" | ")));
        } else if crate::groups::get(&s.group).is_none() {
            bad.push(format!("{}: group `{}` is not one of {}", s.key, s.group, crate::groups::ids().join(" | ")));
        }
        if !TYPES.contains(&s.kind.as_str()) {
            bad.push(format!("{}: type `{}` is not one of {}", s.key, s.kind, TYPES.join(" | ")));
        }
        if !SCOPES.contains(&s.scope.as_str()) {
            bad.push(format!("{}: scope must be {}", s.key, SCOPES.join(", ")));
        }
        if s.is_user() != (s.store == "user-prefs") {
            bad.push(format!("{}: a user setting lives in user-prefs, an instance one elsewhere", s.key));
        }
        if (s.scope == "estate") != (env_store(&s.store) || records_store(&s.store)) && STORES.contains(&s.store.as_str()) {
            bad.push(format!("{}: an estate setting lives in an environment file (ao-env, env-file) or the estate's records (estate-records), and one there is an estate setting", s.key));
        }
        if records_store(&s.store) && s.file.as_deref().is_none_or(|f| f.is_empty() || f.starts_with('/') || f.contains("..")) {
            bad.push(format!("{}: store estate-records names its file, relative to the estate store (file: <family>/<name>.yaml)", s.key));
        }
        let holes = s.key.split('.').filter(|p| p.starts_with('<') || p.ends_with('>')).count();
        if holes > 0 {
            match s.placeholder() {
                Some((i, n)) if holes == 1 && i >= 2 && i + 1 < s.key.split('.').count() && !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c == '-') => {}
                _ => bad.push(format!("{}: a record key has one placeholder `<name>`, after <family>.<part> and before the field", s.key)),
            }
            if !records_store(&s.store) {
                bad.push(format!("{}: a record key lives in the estate's records (store estate-records)", s.key));
            }
        }
        if s.nodes && !records_store(&s.store) {
            bad.push(format!("{}: only a value of the estate's records may differ per node (nodes: true)", s.key));
        }
        if s.is_user() && s.gui.is_none() {
            bad.push(format!("{}: a user setting names its browser copy (gui)", s.key));
        }
        if !STORES.contains(&s.store.as_str()) {
            bad.push(format!("{}: store `{}` is not one this reader knows — shown, never changed", s.key, s.store));
        }
        if env_store(&s.store) && s.env_name().is_none() {
            bad.push(format!("{}: store {} names its variable (env) — a record key derives none", s.key, s.store));
        }
        if (s.host_only || s.accounts) && !env_store(&s.store) {
            bad.push(format!("{}: host_only and accounts belong to a setting in an environment file", s.key));
        }
        if s.accounts {
            if let Some(why) = crate::envlayers::host_bound(s) {
                bad.push(format!("{}: accounts: true, but it has one value for the host — {why}", s.key));
            }
        }
        for (field, l) in [("env_legacy", &s.env_legacy), ("env_retired", &s.env_retired)] {
            let Some(l) = l else { continue };
            if !env_store(&s.store) {
                bad.push(format!("{}: a former variable ({field}) belongs to a setting in an environment file", s.key));
            }
            if Some(&l.name) == s.env_name().as_ref() || l.name.is_empty() || !l.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                bad.push(format!("{}: {field} `{}` must be another shell name than the variable", s.key, l.name));
            }
            if !release_ok(&l.until) {
                bad.push(format!("{}: {field} until `{}` is not a release vX.Y.Z", s.key, l.until));
            }
        }
        if let Some(p) = &s.parameter {
            if p.is_empty() || !p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') || p.starts_with('-') {
                bad.push(format!("{}: parameter `{p}` is a registry id — the flag as typed, without dashes (workload, bench-cephfs-size)", s.key));
            }
        }
        if s.store == "env-file" && s.file.as_deref().is_none_or(|f| f.is_empty() || f.starts_with('/') || f.contains("..")) {
            bad.push(format!("{}: store env-file names its file, relative to $AO_HOME (file: config/<name>.env)", s.key));
        }
        for a in &s.applies {
            if !(a == "now" || a == "next-command" || a.strip_prefix("restart:").is_some_and(|u| !u.is_empty())) {
                bad.push(format!("{}: applies `{a}` is not now | next-command | restart:<unit>", s.key));
            }
        }
        if s.kind == "enum" && s.values.is_empty() {
            bad.push(format!("{}: an enum lists its values", s.key));
        }
        if s.help.trim().is_empty() {
            bad.push(format!("{}: no help", s.key));
        }
        if let Err(e) = validate(s, &s.default) {
            bad.push(format!("{}: the default is not a valid value — {e}", s.key));
        }
    }
    bad
}

/// `vX.Y.Z`.
fn release_ok(r: &str) -> bool {
    r.strip_prefix('v').is_some_and(|v| {
        let p: Vec<&str> = v.split('.').collect();
        p.len() == 3 && p.iter().all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    })
}

/// What a setting may be, in words — the tail of every refusal and a line
/// of the help.
pub fn allowed(s: &Setting) -> String {
    match s.kind.as_str() {
        "enum" => s.values.iter().map(|v| v.value.as_str()).collect::<Vec<_>>().join(" | "),
        "number" => match (s.min, s.max) {
            (Some(a), Some(b)) => format!("a number {a}…{b}"),
            (Some(a), None) => format!("a number ≥ {a}"),
            _ => "a number".into(),
        },
        "int" => match (s.min, s.max) {
            (Some(a), Some(b)) => format!("a whole number {a}…{b}"),
            (Some(a), None) => format!("a whole number ≥ {a}"),
            _ => "a whole number".into(),
        },
        "count" => format!("a whole number ≥ {} or `all`", s.min.unwrap_or(1)),
        "bool" => "true | false".into(),
        "colour" => "#rrggbb".into(),
        // a map that lists its values (a choice of fields, each on or off)
        // keeps its names to them
        "map" if !s.values.is_empty() => format!("a JSON object of {} → true | false", s.values.iter().map(|v| v.value.as_str()).collect::<Vec<_>>().join(" | ")),
        "map" => "a JSON object of name → true | false".into(),
        "path" => "a path, or empty".into(),
        "url" => "an http:// or https:// address, or empty (off)".into(),
        "text" => "a text, or empty".into(),
        "secret-ref" => format!("a secret reference, never the secret — {}; or empty (none)", fndn_prim::secret::SCHEMES),
        _ => "a text".into(),
    }
}

fn as_text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn as_int(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64)),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// A VALUE BECOMES THE SETTING'S TYPED VALUE, or is refused by name with what
/// it may be. A browser sends typed JSON, a command line a string — both are
/// taken: `"40"` is the int 40, `"on"` is true, a map may come as its JSON.
pub fn validate(s: &Setting, v: &Value) -> Result<Value, String> {
    let refuse = |what: &str| Err(format!("{}: {what} — allowed: {}", s.key, allowed(s)));
    match s.kind.as_str() {
        "enum" => {
            let Some(t) = as_text(v) else { return refuse("not a value") };
            if s.values.iter().any(|c| c.value == t) {
                Ok(Value::String(t))
            } else {
                refuse(&format!("`{t}` is not one of its values"))
            }
        }
        "int" | "count" => {
            if s.kind == "count" && as_text(v).is_some_and(|t| t.eq_ignore_ascii_case("all")) {
                return Ok(Value::String("all".into()));
            }
            let Some(n) = as_int(v) else { return refuse("not a whole number") };
            if s.min.is_some_and(|m| n < m) || s.max.is_some_and(|m| n > m) {
                return refuse(&format!("{n} is out of range"));
            }
            Ok(Value::from(n))
        }
        "number" => {
            let n = match v {
                Value::Number(n) => n.as_f64(),
                Value::String(t) => t.trim().parse::<f64>().ok(),
                _ => None,
            };
            let Some(n) = n.filter(|n| n.is_finite()) else { return refuse("not a number") };
            if s.min.is_some_and(|m| n < m as f64) || s.max.is_some_and(|m| n > m as f64) {
                return refuse(&format!("{n} is out of range"));
            }
            Ok(serde_json::Number::from_f64(n).map(Value::Number).unwrap_or(Value::Null))
        }
        "bool" => match v {
            Value::Bool(b) => Ok(Value::Bool(*b)),
            _ => match as_text(v).map(|t| t.to_ascii_lowercase()).as_deref() {
                Some("true" | "on" | "yes" | "1") => Ok(Value::Bool(true)),
                Some("false" | "off" | "no" | "0") => Ok(Value::Bool(false)),
                _ => refuse("not true or false"),
            },
        },
        "colour" => {
            let Some(t) = as_text(v) else { return refuse("not a colour") };
            let hex = t.strip_prefix('#').unwrap_or("");
            if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
                Ok(Value::String(format!("#{}", hex.to_ascii_lowercase())))
            } else {
                refuse(&format!("`{t}` is not #rrggbb"))
            }
        }
        "map" => {
            let obj = match v {
                Value::Object(o) => o.clone(),
                Value::String(t) => match serde_json::from_str::<Value>(t) {
                    Ok(Value::Object(o)) => o,
                    _ => return refuse("not a JSON object"),
                },
                _ => return refuse("not a JSON object"),
            };
            let mut out = Map::new();
            for (k, x) in obj {
                if !s.values.is_empty() && !s.values.iter().any(|c| c.value == k) {
                    return refuse(&format!("`{k}` is not one of its names"));
                }
                let b = match &x {
                    Value::Bool(b) => *b,
                    _ => match as_text(&x).map(|t| t.to_ascii_lowercase()).as_deref() {
                        Some("true" | "on" | "yes" | "1") => true,
                        Some("false" | "off" | "no" | "0") => false,
                        _ => return refuse(&format!("`{k}` is not true or false")),
                    },
                };
                out.insert(k, Value::Bool(b));
            }
            Ok(Value::Object(out))
        }
        "path" => match v {
            Value::String(t) => Ok(Value::String(t.trim().to_string())),
            Value::Null => Ok(Value::String(String::new())),
            _ => refuse("not a path"),
        },
        "url" => {
            let t = match v {
                Value::Null => String::new(),
                _ => match as_text(v) {
                    Some(t) => t,
                    None => return refuse("not an address"),
                },
            };
            if t.is_empty() || ((t.starts_with("http://") || t.starts_with("https://")) && !t.chars().any(|c| c.is_whitespace() || c.is_control())) {
                Ok(Value::String(t))
            } else {
                refuse(&format!("`{t}` is not an http(s) address"))
            }
        }
        // a text whose empty value means "none" or "the default the help names"
        "text" => {
            let t = match v {
                Value::Null => String::new(),
                _ => match as_text(v) {
                    Some(t) => t,
                    None => return refuse("not a text"),
                },
            };
            if t.chars().any(|c| c.is_control()) {
                return refuse("control characters");
            }
            Ok(Value::String(t))
        }
        // A SECRET BY REFERENCE (`secret-ref`): only a reference of the five
        // schemes is taken — a value that is the secret itself is refused,
        // and nothing here resolves one (cfgs stores and shows the reference)
        "secret-ref" => {
            let t = match v {
                Value::Null => String::new(),
                Value::String(t) => t.trim().to_string(),
                _ => return refuse("not a reference"),
            };
            if t.is_empty() {
                return Ok(Value::String(t));
            }
            match fndn_prim::secret::SecretRef::parse(&t) {
                Ok(_) => Ok(Value::String(t)),
                // the refusal never repeats a value that may be the secret
                Err(fndn_prim::secret::RefError::Plain) => Err(format!("{}: a secret is kept by reference, never as its value (the value given is not shown) — allowed: {}", s.key, allowed(s))),
                Err(fndn_prim::secret::RefError::UnknownScheme { scheme }) => Err(format!("{}: `{scheme}:` is no reference scheme (the rest of the value is not shown) — allowed: {}", s.key, allowed(s))),
                Err(e) => refuse(&e.to_string()),
            }
        }
        _ => {
            let Some(t) = as_text(v) else { return refuse("not a text") };
            if t.is_empty() {
                return refuse("empty");
            }
            if t.chars().any(|c| c.is_control()) {
                return refuse("control characters");
            }
            Ok(Value::String(t))
        }
    }
}

/// THE PERMISSION A CHANGE NEEDS once the estate enforces logins — the same
/// as the setting's own route: none for a user's own setting (a session
/// suffices), `configure` for an instance or an estate one (PUT /config,
/// /queue/config, /docs/engine; the installation's environment files),
/// `admin-users` for the authorization policy (PUT /auth/policy) — that
/// setting would otherwise be its own bypass — and for the accounts the
/// documents gate never holds (the gate's bypass).
pub fn permission_for(s: &Setting) -> Option<&'static str> {
    if s.is_user() {
        return None;
    }
    // the login policy too: the accounts plane checks the admin session
    // itself (set_policy), this is the window's gate before it
    if s.store == "guip-auth" || s.store == "login-policy" || s.key == "user.account-documents.exempt" {
        return Some("admin-users");
    }
    Some("configure")
}

/// A value as a line of text: a string bare, anything else as JSON.
pub fn shown(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
