//! GLOBAL AND FAMILY CONFIGURATION — THE LAYERS OF A SETTING (user-ruled
//! 2026-10-27: "there should be a global in family ao and a family specific
//! in the family"; corrected the same day: "a substrate config overrides a
//! product or suite config which override the global; the global can be
//! forced to override all (all that is config item specific)").
//!
//! A LAYERED setting (store `user-prefs`, `guip-config` or `cfgs`) has a
//! value per layer; the value in force for a family (the TARGET — the
//! family whose GUI shows it, or the family whose code reads it) is, from
//! the weakest to the strongest:
//!
//! 1. the catalogue's default;
//! 2. GLOBAL — the family ao's value;
//! 3. the SUITE — the suite the whole call was started through (`AO_RUN_SUITE`, `aoex eams …` or the
//!    suite's GUI; the outermost one): the defaults it gives every product and substrate that runs
//!    under it. Never for a setting that guards something ([`guards`]) — the mark is a choice of
//!    defaults, not a right;
//! 4. the CALLER — the family whose command is running (`AO_RUN_FAMILY`,
//!    a product or suite running the target as part of its work: pkct in a
//!    pkgm run takes pkgm's value, in a prot run prot's), when that family's
//!    install closure (ao-ao specs/deploy/family-deps.yaml) holds the
//!    target. Outside a run the families that could be the caller and hold
//!    a value are shown as CANDIDATES and none is used;
//! 5. OWN — the target family's own value;
//! 6. ACCOUNT — an account's own value, for a per-account setting;
//!
//! and above all of them a FORCED global value: the family ao may force a
//! setting (or a whole group), and then its value holds for every family
//! and every account — a lower layer is read-only and a write there is
//! refused, naming the forcing layer.
//!
//! FOR WHOM A VALUE HOLDS — families and accounts (user 2026-12-22: the
//! Configuration table's columns `families` and `accounts`: all, current,
//! or a list): a value at GLOBAL holds for ALL families, one at OWN for
//! that family (a list of families: one value per family's layer); a
//! family layer's value holds for ALL accounts, an ACCOUNT's value for that
//! account alone — in every family, an account's value is not kept per
//! family. Any account may be named for a write (`aoex cfgs set key
//! --account A`), not only the caller's: [`At::Account`] takes the name.
//! [`Layers::keep_own`] names the families, [`Layers::accounts_own`] the
//! accounts that hold a value of their own.
//!
//! The setting that is not layered (the estate's authorization policy, a
//! daemon's running switches) keeps its one value; it is not inherited and
//! not forced. A setting in an environment file of the installation has the
//! same layers by a module of its own (`envlayers`): its global value is
//! the host's line.
//!
//! WHERE A LAYER LIVES: `guip-config` in the family's GUI file it always
//! lived in (`$AO_DATA/<family>/guip/config.json`, a field — absent is
//! inherited); every other layered value in `$AO_DATA/<family>/cfgs/
//! layer.json` (`values`, and for ao also `forced` and `forced_groups`).
//! An account's value stays in its preferences (`$AO_DATA/ao/guip-prefs/
//! <account>.json`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use crate::catalogue::{validate, Setting};
use crate::stores;

/// AN ACCOUNT AND ITS OWN VALUE of a per-account setting.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AccountValue {
    pub account: String,
    pub value: Value,
}

/// The family of the global configuration.
pub const GLOBAL: &str = "ao";

/// A layered setting: one value per layer, inherited and overridable.
pub fn layered(s: &Setting) -> bool {
    matches!(s.store.as_str(), "user-prefs" | "guip-config" | "cfgs")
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

/// WHO RUNS THE TARGET: the suite the call was started through and the family whose command is running.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Run<'a> {
    pub suite: Option<&'a str>,
    pub caller: Option<&'a str>,
}

impl<'a> From<Option<&'a str>> for Run<'a> {
    fn from(caller: Option<&'a str>) -> Self {
        Run { suite: None, caller }
    }
}

impl<'a> Run<'a> {
    /// The suite and the caller that are a layer of `s` for `target` (a caller that is the suite itself
    /// is the suite's layer).
    pub(crate) fn of(self, deps: &Deps, s: &Setting, target: &str) -> Run<'a> {
        let suite = self.suite.filter(|x| *x != GLOBAL);
        Run {
            suite: suite.filter(|x| *x != target && target != GLOBAL && guards(s).is_none()),
            caller: self.caller.filter(|c| Some(*c) != suite && deps.runs(c, target)),
        }
    }
}

/// THE SUITE OF THIS PROCESS (`AO_RUN_SUITE`) when it is a suite and installed in `ao_home`; else the
/// reason it is ignored.
pub fn run_suite(ao_home: &Path, deps: &Deps) -> Result<Option<String>, String> {
    suite_named(fndn_prim::suite::mark(), ao_home, deps)
}

/// [`run_suite`] for a name.
pub fn suite_named(name: Option<String>, ao_home: &Path, deps: &Deps) -> Result<Option<String>, String> {
    let Some(s) = name else { return Ok(None) };
    let ignored = |why: &str| Err(format!("{}={s:?} is ignored: {why}", fndn_prim::suite::RUN_ENV));
    if !deps.is_suite(&s) {
        return ignored("not a suite");
    }
    if !ao_home.join(&s).is_dir() {
        return ignored("this suite is not installed here");
    }
    Ok(Some(s))
}

/// WHAT A SUITE'S VALUE NEVER CHANGES, and why — a setting that guards something: anyone can set the mark
/// in the environment, so it must not choose who may do what, how a secret or a connection is protected, or
/// what is recorded. By the group, else by a word of the key.
pub fn guards(s: &Setting) -> Option<&'static str> {
    const WORDS: [(&str, &[&str]); 5] = [
        ("it decides who may do something", &["account", "accounts", "roles", "role", "right", "rights", "permission", "permissions", "grants", "quotas", "login", "session", "approval", "approvals", "eyes"]),
        ("it is about a secret", &["password", "secret", "secrets", "token", "credential", "credentials"]),
        ("it protects a connection or data", &["tls", "encryption", "verify", "protect", "guard", "quarantine", "allow"]),
        ("it decides what is recorded", &["audit"]),
        ("it is about the licence", &["licence", "license"]),
    ];
    match s.group.as_str() {
        "security" => return Some("a security setting"),
        "gates" => return Some("a gate's setting"),
        _ => {}
    }
    if s.key.ends_with("-ref") {
        return Some("it is about a secret");
    }
    let mut parts = s.key.split(['.', '-']).skip(1);
    parts.find_map(|p| WORDS.iter().find(|(_, w)| w.contains(&p)).map(|(why, _)| *why))
}

// ── the install closure ─────────────────────────────────────────────

/// THE INSTALL CLOSURE AND THE CLASS of every family (ao-ao
/// specs/deploy/family-deps.yaml, generated from each repo.conf): which
/// families a family runs, and whether it is a product, a suite, a
/// substrate or control.
#[derive(Debug, Default, Clone)]
pub struct Deps {
    rows: BTreeMap<String, (String, Vec<String>)>,
    /// the ao plane whose registry names the suites
    ao: PathBuf,
    suites: Arc<OnceLock<BTreeSet<String>>>,
}

/// The file's place in the ao plane — the schema's own constant.
pub const DEPS_REL: &str = fndn_prim::fleet::FamilyDeps::REL;

impl Deps {
    /// The file through its typed schema (fndn_prim::fleet::FamilyDeps, the
    /// one parse of family-deps.yaml); here every option of an engine choice
    /// `a|b` is in the closure.
    pub fn parse(yaml: &str) -> Result<Deps, String> {
        let f = fndn_prim::fleet::FamilyDeps::parse(yaml)?;
        let mut rows = BTreeMap::new();
        for r in f.families {
            let closure = r.require_all.iter().flat_map(|c| c.options().iter().cloned()).collect();
            rows.insert(r.family, (r.class, closure));
        }
        Ok(Deps { rows, ..Default::default() })
    }
    fn read(ao: &Path) -> Deps {
        let d = std::fs::read_to_string(ao.join(DEPS_REL)).ok().and_then(|t| Deps::parse(&t).ok()).unwrap_or_default();
        Deps { ao: ao.to_path_buf(), ..d }
    }
    /// Is the family a suite (the registry's `offering = "suite"`, read at the first question).
    pub fn is_suite(&self, family: &str) -> bool {
        let read = || {
            let t = std::fs::read_to_string(self.ao.join(fndn_prim::fleet::Registry::FILE)).ok();
            t.and_then(|t| fndn_prim::fleet::Registry::parse(&t).ok()).map(|r| r.suites().into_keys().collect()).unwrap_or_default()
        };
        self.suites.get_or_init(read).contains(family)
    }
    /// The installed family ao's file (`$AO_HOME/ao/specs/deploy/…`).
    pub fn installed(ao_home: &Path) -> Deps {
        Deps::read(&ao_home.join(GLOBAL))
    }
    /// A fleet of checkouts' (the ao checkout's `specs/deploy/…`,
    /// `<root>/op/ao`).
    pub fn fleet(root: &Path) -> Deps {
        let root = crate::discover::fleet_root(root);
        Deps::read(&crate::discover::checkout_dir(&root, "ao"))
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
    crate::doc::replace(&layer_path(ao_data, family), &serde_json::to_vec_pretty(l).map_err(|e| e.to_string())?, 0o644, false)
}

/// CHANGE A LAYER FILE: under its lock, from what is there. A file that cannot
/// be read stays as it is (read as empty, the next change wrote only its own
/// value: every other one and the forced marks were gone).
fn change_layer(ao_data: &Path, family: &str, change: impl FnOnce(&mut LayerFile)) -> Result<(), String> {
    let p = layer_path(ao_data, family);
    crate::doc::locked(&p, || {
        let mut l = match crate::doc::bytes(&p)? {
            Some(b) => serde_json::from_slice(&b).map_err(|e| crate::doc::unreadable(&p, e))?,
            None => LayerFile::default(),
        };
        change(&mut l);
        save_layer(ao_data, family, &l)
    })
}

fn gui_config(ao_data: &Path, family: &str) -> PathBuf {
    stores::guip_state_dir(ao_data, family).join("config.json")
}

/// A layer's own value of a setting — None when the layer holds none (or
/// holds one that is no longer valid: then it is inherited).
pub fn layer_value(ao_data: &Path, family: &str, s: &Setting) -> Option<Value> {
    let v = match s.store.as_str() {
        "guip-config" => stores::json_field(&gui_config(ao_data, family), &s.store_field()),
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
        "guip-config" => stores::set_json_field(&gui_config(ao_data, family), &s.store_field(), v, Value::Object(Map::new())).map(|_| ()),
        _ => change_layer(ao_data, family, |l| match v {
            Some(v) => {
                l.values.insert(s.key.clone(), v);
            }
            None => {
                l.values.remove(&s.key);
            }
        }),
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
    layered(s) && force_names(ao_data, s)
}

/// Does family ao's force name the setting — itself, or its group?
/// (For a layered setting that is [`forced`]; for an environment setting
/// `envlayers` asks it.)
pub(crate) fn force_names(ao_data: &Path, s: &Setting) -> bool {
    let g = load_layer(ao_data, GLOBAL);
    g.forced.iter().any(|k| k == &s.key) || g.forced_groups.iter().any(|x| x == &s.group)
}

/// Force (true) or free (false) a setting or a group.
pub fn set_forced(ao_data: &Path, item: &Item, on: bool) -> Result<(), String> {
    if let Item::Group(x) = item {
        if crate::groups::get(x).is_none() {
            return Err(format!("`{x}` is no group — {}", crate::groups::ids().join(" | ")));
        }
    }
    change_layer(ao_data, GLOBAL, |g| {
        let (list, name) = match item {
            Item::Key(k) => (&mut g.forced, k),
            Item::Group(x) => (&mut g.forced_groups, x),
        };
        list.retain(|k| k != name);
        if on {
            list.push(name.clone());
            list.sort();
        }
    })
}

// ── the resolution ──────────────────────────────────────────────────

/// WHERE A VALUE IN FORCE COMES FROM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    Default,
    Global,
    /// the suite the call was started through
    Suite(String),
    /// the family whose command is running
    Caller(String),
    Own,
    Account,
    Forced,
}

impl Source {
    /// As the GUI and the command line say it: default · global · suite <suite> · <family>
    /// · own · account · forced.
    pub fn word(&self) -> String {
        match self {
            Source::Default => "default".into(),
            Source::Global => "global".into(),
            Source::Suite(f) => format!("suite {f}"),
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
    pub suite: Option<(String, Value)>,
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
    pub suite: Option<Candidate>,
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

/// THE PRECEDENCE, pure: forced global > account > own > caller > suite >
/// global > default.
pub fn resolve(s: &Setting, inp: Inputs) -> Resolved {
    let (inherited, inherited_src) = match (&inp.caller, &inp.suite, &inp.global) {
        (Some((f, v)), _, _) => (v.clone(), Source::Caller(f.clone())),
        (None, Some((f, v)), _) => (v.clone(), Source::Suite(f.clone())),
        (None, None, Some(v)) => (v.clone(), Source::Global),
        (None, None, None) => (s.default.clone(), Source::Default),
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
        suite: inp.suite.map(|(family, value)| Candidate { family, value }),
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

/// WHAT ONE RESOLUTION READ (when on, [`Layers::cached`]): each layer file, each account's preferences
/// and each family's GUI configuration file read and parsed ONCE for as
/// long as the [`Layers`] lives (one request, one command). A whole view
/// resolves hundreds of settings, each of them against the global layer,
/// the forcing list, the family's layer and the account's values — read
/// per setting, that was thousands of reads and parses of the same files.
/// A write through the [`Layers`] drops what was read.
#[derive(Default)]
pub struct Reads {
    /// on only for a read that must not see its own writes or another's
    /// meanwhile ([`Layers::cached`]); off, every read goes to the file
    on: bool,
    layers: Mutex<HashMap<String, Arc<LayerFile>>>,
    prefs: Mutex<HashMap<String, Arc<Map<String, Value>>>>,
    gui: Mutex<HashMap<String, Arc<Option<Value>>>>,
}

impl Reads {
    fn layer(&self, ao_data: &Path, family: &str) -> Arc<LayerFile> {
        if !self.on {
            return Arc::new(load_layer(ao_data, family));
        }
        let mut m = self.layers.lock().unwrap_or_else(|e| e.into_inner());
        m.entry(family.to_string()).or_insert_with(|| Arc::new(load_layer(ao_data, family))).clone()
    }

    fn prefs(&self, ao_data: &Path, user: &str) -> Arc<Map<String, Value>> {
        if !self.on {
            return Arc::new(stores::load_prefs(ao_data, user));
        }
        let mut m = self.prefs.lock().unwrap_or_else(|e| e.into_inner());
        m.entry(user.to_string()).or_insert_with(|| Arc::new(stores::load_prefs(ao_data, user))).clone()
    }

    fn gui(&self, ao_data: &Path, family: &str) -> Arc<Option<Value>> {
        if !self.on {
            return Arc::new(std::fs::read(gui_config(ao_data, family)).ok().and_then(|b| serde_json::from_slice(&b).ok()));
        }
        let mut m = self.gui.lock().unwrap_or_else(|e| e.into_inner());
        m.entry(family.to_string())
            .or_insert_with(|| Arc::new(std::fs::read(gui_config(ao_data, family)).ok().and_then(|b| serde_json::from_slice(&b).ok())))
            .clone()
    }

    /// Forget every read (after a write).
    pub fn clear(&self) {
        self.layers.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.prefs.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.gui.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

/// THE LAYERS ON DISK: the data root and the install closure, and what was
/// read of them ([`Reads`]).
pub struct Layers<'a> {
    pub ao_data: &'a Path,
    pub deps: &'a Deps,
    pub reads: Reads,
}

impl<'a> Layers<'a> {
    /// Every read from the files (a command that writes and reads again).
    pub fn new(ao_data: &'a Path, deps: &'a Deps) -> Self {
        Layers { ao_data, deps, reads: Reads::default() }
    }

    /// Each file read ONCE while it lives — one request's view of many
    /// settings (a write through it drops what was read; a write beside it
    /// is not seen).
    pub fn cached(ao_data: &'a Path, deps: &'a Deps) -> Self {
        Layers { ao_data, deps, reads: Reads { on: true, ..Reads::default() } }
    }

    /// A layer's own value of a setting, as [`layer_value`] — read once.
    pub fn layer_value(&self, family: &str, s: &Setting) -> Option<Value> {
        let v = match s.store.as_str() {
            "guip-config" => self.reads.gui(self.ao_data, family).as_ref().as_ref().and_then(|v| v.get(s.store_field().as_str()).cloned()),
            _ => self.reads.layer(self.ao_data, family).values.get(&s.key).cloned(),
        }?;
        validate(s, &v).ok()
    }

    /// Is the setting forced by the global configuration, as [`forced`] —
    /// read once.
    pub fn forced(&self, s: &Setting) -> bool {
        layered(s) && {
            let g = self.reads.layer(self.ao_data, GLOBAL);
            g.forced.iter().any(|k| k == &s.key) || g.forced_groups.iter().any(|x| x == &s.group)
        }
    }

    /// WHOM A CHANGE OF THE GLOBAL VALUE DOES NOT REACH: the families of
    /// `families` with a value of their own, and that value. None while the
    /// global value is forced — then it holds over all of them.
    pub fn keep_own<'f>(&self, s: &Setting, families: impl IntoIterator<Item = &'f str>) -> Vec<Candidate> {
        if !layered(s) || self.forced(s) {
            return Vec::new();
        }
        families.into_iter().filter(|f| *f != GLOBAL).filter_map(|f| self.layer_value(f, s).map(|value| Candidate { family: f.to_string(), value })).collect()
    }

    /// WHICH ACCOUNTS HOLD A VALUE OF THEIR OWN of a per-account setting,
    /// and that value — every account with preferences, by name. None for a
    /// setting that is not per account, and none while the global value is
    /// forced (an account's own value does not count then).
    pub fn accounts_own(&self, s: &Setting) -> Vec<AccountValue> {
        if !s.is_user() || self.forced(s) {
            return Vec::new();
        }
        stores::pref_accounts(self.ao_data)
            .into_iter()
            .filter_map(|a| self.prefs(&a).get(&s.key).and_then(|v| validate(s, v).ok()).map(|value| AccountValue { account: a, value }))
            .collect()
    }

    /// An account's stored values, as [`stores::load_prefs`] — read once.
    pub fn prefs(&self, user: &str) -> Arc<Map<String, Value>> {
        self.reads.prefs(self.ao_data, user)
    }

    /// Every layer's value of `s` for `target`, with `run` who runs it
    /// ([`Run`]; a caller alone is `Some(family)`) and `user` the account.
    pub fn inputs<'r>(&self, s: &Setting, target: &str, run: impl Into<Run<'r>>, user: Option<&str>) -> Inputs {
        let account = match (s.is_user(), user) {
            (true, Some(u)) => self.prefs(u).get(&s.key).and_then(|v| validate(s, v).ok()),
            _ => None,
        };
        if !layered(s) {
            return Inputs { account, ..Default::default() };
        }
        let global = self.layer_value(GLOBAL, s);
        let own = if target == GLOBAL { None } else { self.layer_value(target, s) };
        let run = run.into().of(self.deps, s, target);
        let held = |f: &str| self.layer_value(f, s).map(|v| (f.to_string(), v));
        let (suite, caller) = (run.suite.and_then(held), run.caller.and_then(held));
        let candidates = if caller.is_none() && target != GLOBAL {
            self.deps.callers_of(target).into_iter().filter(|f| suite.as_ref().is_none_or(|(x, _)| x != f)).filter_map(|f| self.layer_value(&f, s).map(|value| Candidate { family: f, value })).collect()
        } else {
            Vec::new()
        };
        Inputs { global, suite, caller, own, account, forced: self.forced(s), candidates }
    }

    pub fn resolve<'r>(&self, s: &Setting, target: &str, run: impl Into<Run<'r>>, user: Option<&str>) -> Resolved {
        resolve(s, self.inputs(s, target, run, user))
    }

    /// A WRITE IS REFUSED BELOW A FORCED GLOBAL, naming the forcing layer.
    pub fn refuse_if_forced(&self, s: &Setting, at: &At) -> Result<(), String> {
        if self.forced(s) && *at != At::Layer(GLOBAL.into()) {
            let by = if self.reads.layer(self.ao_data, GLOBAL).forced.iter().any(|k| k == &s.key) { "the item".to_string() } else { format!("its group {}", s.group) };
            return Err(format!(
                // former-form: keep (the new form; a placeholder stands where the value is)
                "{}: forced by global (family ao, {by}) — only the global value counts; lifting it needs `configure` on ao (`aoex cfgs force key {} --clear true`)",
                s.key,
                if by == "the item" { format!("--key {}", s.key) } else { format!("--group {}", s.group) }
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
        // what was read is no longer what is on disk
        self.reads.clear();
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
                At::Account(u) => s.is_user() && self.prefs(u).contains_key(&s.key),
                At::Layer(f) => self.layer_value(f, s).is_some() || (s.store != "guip-config" && self.reads.layer(self.ao_data, f).values.contains_key(&s.key)),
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
        "guip-config" | "cfgs" => "family",
        "guip-settings" => "instance",
        "guip-auth" | "login-policy" | "estate-records" => "estate",
        _ if s.scope == "estate" => "host",
        _ => "instance",
    }
}

/// THE SETTINGS OF A FAMILY'S CONFIGURATION: the global one (family ao)
/// holds every setting of every catalogue; any other family's its own
/// catalogue's, every layered setting (it inherits or overrides each) and
/// its GUI daemon's running switches.
pub fn in_view(s: &Setting, target: &str) -> bool {
    target == GLOBAL || s.family() == target || layered(s) || s.store == "guip-settings"
}

/// THE TWO ITEMS OF A FAMILY'S CONFIGURATION: every setting of the view
/// stands in exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ViewItem {
    /// what every family inherits from family ao and may override
    Common,
    /// the family's own catalogue and its daemon's switches; in family ao
    /// every setting that is not layered
    Family,
}

impl ViewItem {
    pub fn parse(s: &str) -> Option<ViewItem> {
        match s {
            "common" => Some(ViewItem::Common),
            "family" => Some(ViewItem::Family),
            _ => None,
        }
    }
}

/// The item a setting stands under in `target`'s configuration. One that is
/// not layered is never common: a family cannot have its own value of it.
pub fn view_item(s: &Setting, target: &str) -> ViewItem {
    if layered(s) && (target == GLOBAL || s.family() != target) {
        ViewItem::Common
    } else {
        ViewItem::Family
    }
}
