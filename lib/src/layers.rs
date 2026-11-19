//! GLOBAL AND FAMILY CONFIGURATION — THE LAYERS OF A SETTING (user-ruled
//! 2026-10-27: "there should be a global in family ao and a family specific
//! in the family"; corrected the same day: "a substrate config overrides a
//! product or suite config which override the global; the global can be
//! forced to override all (all that is config item specific)").
//!
//! A LAYERED setting (store `user-prefs`, `fgui-config` or `cfgs`) has a
//! value per layer; the value in force for a family (the TARGET — the
//! family whose GUI shows it, or the family whose code reads it) is, from
//! the weakest to the strongest:
//!
//! 1. the catalogue's default;
//! 2. GLOBAL — the family ao's value;
//! 3. the CALLER — the family whose command is running (`AO_RUN_FAMILY`,
//!    a product or suite running the target as part of its work: ctnr in a
//!    pkmg run takes pkmg's value, in a prot run prot's), when that family's
//!    install closure (ao-ao specs/deploy/family-deps.yaml) holds the
//!    target. Outside a run the families that could be the caller and hold
//!    a value are shown as CANDIDATES and none is used;
//! 4. OWN — the target family's own value;
//! 5. ACCOUNT — an account's own value, for a per-account setting;
//!
//! and above all of them a FORCED global value: the family ao may force a
//! setting (or a whole group), and then its value holds for every family
//! and every account — a lower layer is read-only and a write there is
//! refused, naming the forcing layer.
//!
//! The setting that is not layered (an environment file of the
//! installation, the estate's authorization policy, a daemon's running
//! switches) keeps its one value; it is not inherited and not forced.
//!
//! WHERE A LAYER LIVES: `fgui-config` in the family's GUI file it always
//! lived in (`$AO_DATA/<family>/fgui/config.json`, a field — absent is
//! inherited); every other layered value in `$AO_DATA/<family>/cfgs/
//! layer.json` (`values`, and for ao also `forced` and `forced_groups`).
//! An account's value stays in its preferences (`$AO_DATA/ao/fgui-prefs/
//! <account>.json`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::catalogue::{validate, Setting};
use crate::stores;

/// The family of the global configuration.
pub const GLOBAL: &str = "ao";

/// A layered setting: one value per layer, inherited and overridable.
pub fn layered(s: &Setting) -> bool {
    matches!(s.store.as_str(), "user-prefs" | "fgui-config" | "cfgs")
}

/// The rights object a layer's change needs `configure` on: `ao` for the
/// global configuration, `ao:<family>` for a family's.
pub fn rights_object(family: &str) -> String {
    if family == GLOBAL {
        "ao".into()
    } else {
        format!("ao:{family}")
    }
}

/// THE FAMILY WHOSE COMMAND IS RUNNING — the caller layer of a run: the
/// workflow engine sets `AO_RUN_FAMILY` for every run it starts.
pub fn run_caller() -> Option<String> {
    std::env::var("AO_RUN_FAMILY").ok().map(|f| f.trim().to_string()).filter(|f| !f.is_empty())
}

// ── the install closure ─────────────────────────────────────────────

/// THE INSTALL CLOSURE AND THE CLASS of every family (ao-ao
/// specs/deploy/family-deps.yaml, generated from each repo.conf): which
/// families a family runs, and whether it is a product, a suite, a
/// substrate or control.
#[derive(Debug, Default, Clone)]
pub struct Deps {
    rows: BTreeMap<String, (String, Vec<String>)>,
}

#[derive(Deserialize)]
struct DepsFile {
    #[serde(default)]
    families: Vec<DepsRow>,
}
#[derive(Deserialize)]
struct DepsRow {
    family: String,
    #[serde(default)]
    class: String,
    #[serde(default, rename = "require-all")]
    require_all: Vec<String>,
}

pub const DEPS_REL: &str = "specs/deploy/family-deps.yaml";

impl Deps {
    pub fn parse(yaml: &str) -> Result<Deps, String> {
        let f: DepsFile = serde_yaml::from_str(yaml).map_err(|e| format!("family-deps: {e}"))?;
        let mut rows = BTreeMap::new();
        for r in f.families {
            // an alternative is written `a|b`: either is in the closure
            let closure = r.require_all.iter().flat_map(|x| x.split('|')).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            rows.insert(r.family, (r.class, closure));
        }
        Ok(Deps { rows })
    }
    fn read(p: &Path) -> Deps {
        std::fs::read_to_string(p).ok().and_then(|t| Deps::parse(&t).ok()).unwrap_or_default()
    }
    /// The installed family ao's file (`$AO_HOME/ao/specs/deploy/…`).
    pub fn installed(ao_home: &Path) -> Deps {
        Deps::read(&ao_home.join(GLOBAL).join(DEPS_REL))
    }
    /// A fleet of checkouts' (the ao checkout's `specs/deploy/…`,
    /// `<root>/op/ao`).
    pub fn fleet(root: &Path) -> Deps {
        let root = crate::discover::fleet_root(root);
        Deps::read(&crate::discover::checkout_dir(&root, "ao").join(DEPS_REL))
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn class(&self, family: &str) -> Option<&str> {
        self.rows.get(family).map(|(c, _)| c.as_str())
    }
    pub fn families(&self) -> impl Iterator<Item = &str> {
        self.rows.keys().map(String::as_str)
    }
    /// Does `caller` run `target` — the target in the caller's closure, and
    /// neither of them the global family nor the same family?
    pub fn runs(&self, caller: &str, target: &str) -> bool {
        caller != target && caller != GLOBAL && target != GLOBAL && self.rows.get(caller).is_some_and(|(_, c)| c.iter().any(|x| x == target))
    }
    /// Every family that may run `target` (its callers), by name.
    pub fn callers_of(&self, target: &str) -> Vec<String> {
        self.rows.keys().filter(|f| self.runs(f, target)).cloned().collect()
    }
}

// ── the layer files ─────────────────────────────────────────────────

/// One family's layer file.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct LayerFile {
    #[serde(default)]
    pub values: Map<String, Value>,
    /// ao only: the settings forced over every family and account
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forced: Vec<String>,
    /// ao only: the groups forced as a whole
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forced_groups: Vec<String>,
}

pub fn layer_path(ao_data: &Path, family: &str) -> PathBuf {
    ao_data.join(family).join("cfgs").join("layer.json")
}

pub fn load_layer(ao_data: &Path, family: &str) -> LayerFile {
    std::fs::read(layer_path(ao_data, family)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn save_layer(ao_data: &Path, family: &str, l: &LayerFile) -> Result<(), String> {
    let p = layer_path(ao_data, family);
    let d = p.parent().expect("a layer file has a directory");
    std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    let tmp = p.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec_pretty(l).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &p).map_err(|e| format!("{}: {e}", p.display()))
}

fn gui_config(ao_data: &Path, family: &str) -> PathBuf {
    stores::fgui_state_dir(ao_data, family).join("config.json")
}

/// A layer's own value of a setting — None when the layer holds none (or
/// holds one that is no longer valid: then it is inherited).
pub fn layer_value(ao_data: &Path, family: &str, s: &Setting) -> Option<Value> {
    let v = match s.store.as_str() {
        "fgui-config" => stores::json_field(&gui_config(ao_data, family), &s.store_field()),
        _ => load_layer(ao_data, family).values.get(&s.key).cloned(),
    }?;
    validate(s, &v).ok()
}

/// Write (Some) or remove (None — back to inherited) a layer's value.
/// The value must already be the setting's typed value.
pub fn set_layer_value(ao_data: &Path, family: &str, s: &Setting, v: Option<Value>) -> Result<(), String> {
    if !layered(s) {
        return Err(format!("{}: it is not layered (store {}) — one value, not inherited", s.key, s.store));
    }
    match s.store.as_str() {
        // absent = inherited: a missing file starts EMPTY, not with defaults
        "fgui-config" => stores::set_json_field(&gui_config(ao_data, family), &s.store_field(), v, Value::Object(Map::new())).map(|_| ()),
        _ => {
            let mut l = load_layer(ao_data, family);
            match v {
                Some(v) => {
                    l.values.insert(s.key.clone(), v);
                }
                None => {
                    l.values.remove(&s.key);
                }
            }
            save_layer(ao_data, family, &l)
        }
    }
}

/// What a FORCE names: one setting, or a whole group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Key(String),
    Group(String),
}

impl Item {
    /// A setting's key has dots; a group's id has none.
    pub fn parse(s: &str) -> Item {
        if s.contains('.') {
            Item::Key(s.to_string())
        } else {
            Item::Group(s.to_string())
        }
    }
}

/// Is the setting forced by the global configuration — itself, or its group?
pub fn forced(ao_data: &Path, s: &Setting) -> bool {
    layered(s) && {
        let g = load_layer(ao_data, GLOBAL);
        g.forced.iter().any(|k| k == &s.key) || g.forced_groups.iter().any(|x| x == &s.group)
    }
}

/// Force (true) or free (false) a setting or a group.
pub fn set_forced(ao_data: &Path, item: &Item, on: bool) -> Result<(), String> {
    let mut g = load_layer(ao_data, GLOBAL);
    let (list, name) = match item {
        Item::Key(k) => (&mut g.forced, k),
        Item::Group(x) => {
            if crate::groups::get(x).is_none() {
                return Err(format!("`{x}` is no group — {}", crate::groups::ids().join(" | ")));
            }
            (&mut g.forced_groups, x)
        }
    };
    list.retain(|k| k != name);
    if on {
        list.push(name.clone());
        list.sort();
    }
    save_layer(ao_data, GLOBAL, &g)
}

// ── the resolution ──────────────────────────────────────────────────

/// WHERE A VALUE IN FORCE COMES FROM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    Default,
    Global,
    /// the family whose command is running
    Caller(String),
    Own,
    Account,
    Forced,
}

impl Source {
    /// As the GUI and the command line say it: default · global · <family>
    /// · own · account · forced.
    pub fn word(&self) -> String {
        match self {
            Source::Default => "default".into(),
            Source::Global => "global".into(),
            Source::Caller(f) => f.clone(),
            Source::Own => "own".into(),
            Source::Account => "account".into(),
            Source::Forced => "forced".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Candidate {
    pub family: String,
    pub value: Value,
}

/// Every layer's value of one setting for one target.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub global: Option<Value>,
    pub caller: Option<(String, Value)>,
    pub own: Option<Value>,
    pub account: Option<Value>,
    pub forced: bool,
    pub candidates: Vec<Candidate>,
}

/// A setting's value in force for a target, and every layer behind it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resolved {
    pub value: Value,
    pub source: String,
    pub forced: bool,
    pub global: Option<Value>,
    pub caller: Option<Candidate>,
    pub own: Option<Value>,
    pub account: Option<Value>,
    /// outside a run: the families that could be the caller and hold a
    /// value — shown, none used
    pub candidates: Vec<Candidate>,
    /// the value the family would have without its own value (and without
    /// the account's): what "reset to inherited" of the family gives
    pub inherited: Value,
    pub inherited_from: String,
    /// the family's value (without the account's): what "reset to
    /// inherited" of the account gives
    pub family_value: Value,
    pub family_from: String,
}

/// THE PRECEDENCE, pure: forced global > account > own > caller > global >
/// default.
pub fn resolve(s: &Setting, inp: Inputs) -> Resolved {
    let (inherited, inherited_src) = match (&inp.caller, &inp.global) {
        (Some((f, v)), _) => (v.clone(), Source::Caller(f.clone())),
        (None, Some(v)) => (v.clone(), Source::Global),
        (None, None) => (s.default.clone(), Source::Default),
    };
    let (family_value, family_src) = match &inp.own {
        Some(v) => (v.clone(), Source::Own),
        None => (inherited.clone(), inherited_src.clone()),
    };
    let (value, source) = if inp.forced {
        (inp.global.clone().unwrap_or_else(|| s.default.clone()), Source::Forced)
    } else {
        match &inp.account {
            Some(v) => (v.clone(), Source::Account),
            None => (family_value.clone(), family_src.clone()),
        }
    };
    Resolved {
        value,
        source: source.word(),
        forced: inp.forced,
        global: inp.global,
        caller: inp.caller.map(|(family, value)| Candidate { family, value }),
        own: inp.own,
        account: inp.account,
        candidates: inp.candidates,
        inherited,
        inherited_from: inherited_src.word(),
        family_value,
        family_from: family_src.word(),
    }
}

/// WHERE A WRITE GOES: an account's own value, or a family's layer (ao =
/// the global configuration).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum At {
    Account(String),
    Layer(String),
}

/// THE LAYERS ON DISK: the data root and the install closure.
pub struct Layers<'a> {
    pub ao_data: &'a Path,
    pub deps: &'a Deps,
}

impl Layers<'_> {
    /// Every layer's value of `s` for `target`, with `caller` the family
    /// whose command is running (if any) and `user` the account.
    pub fn inputs(&self, s: &Setting, target: &str, caller: Option<&str>, user: Option<&str>) -> Inputs {
        let d = self.ao_data;
        let account = match (s.is_user(), user) {
            (true, Some(u)) => stores::load_prefs(d, u).get(&s.key).and_then(|v| validate(s, v).ok()),
            _ => None,
        };
        if !layered(s) {
            return Inputs { account, ..Default::default() };
        }
        let global = layer_value(d, GLOBAL, s);
        let own = if target == GLOBAL { None } else { layer_value(d, target, s) };
        let caller = caller.filter(|c| self.deps.runs(c, target)).and_then(|c| layer_value(d, c, s).map(|v| (c.to_string(), v)));
        let candidates = if caller.is_none() && target != GLOBAL {
            self.deps.callers_of(target).into_iter().filter_map(|f| layer_value(d, &f, s).map(|value| Candidate { family: f, value })).collect()
        } else {
            Vec::new()
        };
        Inputs { global, caller, own, account, forced: forced(d, s), candidates }
    }

    pub fn resolve(&self, s: &Setting, target: &str, caller: Option<&str>, user: Option<&str>) -> Resolved {
        resolve(s, self.inputs(s, target, caller, user))
    }

    /// A WRITE IS REFUSED BELOW A FORCED GLOBAL, naming the forcing layer.
    pub fn refuse_if_forced(&self, s: &Setting, at: &At) -> Result<(), String> {
        if forced(self.ao_data, s) && *at != At::Layer(GLOBAL.into()) {
            let by = if load_layer(self.ao_data, GLOBAL).forced.iter().any(|k| k == &s.key) { "the item".to_string() } else { format!("its group {}", s.group) };
            return Err(format!(
                "{}: forced by global (family ao, {by}) — only the global value counts; lifting it needs `configure` on ao (`aoex cfgs force key {} --clear`)",
                s.key,
                if by == "the item" { s.key.clone() } else { s.group.clone() }
            ));
        }
        Ok(())
    }

    /// SET (Some) OR RESET TO INHERITED (None) one setting at one layer:
    /// the value checked, a forced global respected (a set below it is
    /// refused). The caller checks
    /// the permission (`configure` on the layer's family; an account its
    /// own session).
    pub fn write(&self, s: &Setting, at: &At, value: Option<&Value>) -> Result<Option<Value>, String> {
        let typed = value.map(|v| validate(s, v)).transpose()?;
        // a SET below a forced global is refused; a reset is not — it only
        // removes a value that does not count while the force holds
        if typed.is_some() {
            self.refuse_if_forced(s, at)?;
        }
        match at {
            At::Account(u) => {
                if !s.is_user() {
                    return Err(format!("{}: not a per-account setting", s.key));
                }
                stores::set_pref(self.ao_data, u, &s.key, typed.clone())?;
            }
            At::Layer(f) => set_layer_value(self.ao_data, f, s, typed.clone())?,
        }
        Ok(typed)
    }

    /// RESET A WHOLE GROUP TO INHERITED at one layer: every layered setting
    /// of the group that layer holds; the keys reset.
    pub fn reset_group<'s>(&self, settings: impl IntoIterator<Item = &'s Setting>, group: &str, at: &At) -> Result<Vec<String>, String> {
        if crate::groups::get(group).is_none() {
            return Err(format!("`{group}` is no group — {}", crate::groups::ids().join(" | ")));
        }
        let mut done = Vec::new();
        for s in settings.into_iter().filter(|s| s.group == group && layered(s)) {
            let holds = match at {
                At::Account(u) => s.is_user() && stores::load_prefs(self.ao_data, u).contains_key(&s.key),
                At::Layer(f) => layer_value(self.ao_data, f, s).is_some() || (s.store != "fgui-config" && load_layer(self.ao_data, f).values.contains_key(&s.key)),
            };
            if !holds {
                continue;
            }
            self.write(s, at, None)?;
            done.push(s.key.clone());
        }
        Ok(done)
    }
}

/// THE SCOPE TAG a window and the command line show beside a value:
/// `account` (each account its own, over the family's), `family` (one per
/// family, inherited from global), `instance` (one family GUI daemon's
/// running switch), `estate` (one for every GUI of the estate), `host` (a
/// line of the installation's environment files).
pub fn scope_tag(s: &Setting) -> &'static str {
    match s.store.as_str() {
        "user-prefs" => "account",
        "fgui-config" | "cfgs" => "family",
        "fgui-settings" => "instance",
        "fgui-auth" | "login-policy" => "estate",
        _ if s.scope == "estate" => "host",
        _ => "instance",
    }
}

/// THE SETTINGS OF A FAMILY'S CONFIGURATION: the global one (family ao)
/// holds every setting of every catalogue; any other family's its own
/// catalogue's, every layered setting (it inherits or overrides each) and
/// its GUI daemon's running switches.
pub fn in_view(s: &Setting, target: &str) -> bool {
    target == GLOBAL || s.family() == target || layered(s) || s.store == "fgui-settings"
}
