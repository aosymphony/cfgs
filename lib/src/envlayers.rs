//! THE LAYERS OF AN ENVIRONMENT SETTING — a setting in an environment file
//! of the installation (store `ao-env`, `env-file`) has the layers of every
//! other setting (`layers`), from the weakest to the strongest:
//!
//! 1. the catalogue's default;
//! 2. GLOBAL — the host's line in its environment file, where it always was;
//! 3. the CALLER — the product or suite whose command is running;
//! 4. OWN — the target family's own value;
//! 5. ACCOUNT — an account's own value, for a setting with `accounts: true`;
//!
//! and a FORCED global over all of them. Where no layer but the host's line
//! holds a value, the value is the line's — nothing else is read.
//!
//! ONE VALUE FOR THE HOST stay the settings [`host_bound`] names: a family
//! must not differ in what protects the host, in the Ceph cluster, in the
//! gates, or in what only a service reads at its start.
//!
//! WHERE A LAYER LIVES: `$AO_DATA/<family>/cfgs/env.json` (`values`, key →
//! value), an account's in `$AO_DATA/ao/cfgs/env-accounts/<account>.json`
//! (0600). What is forced is named where every force is, in family ao's
//! layer file.
//!
//! HOW A COMMAND TAKES IT: a family reads its settings from its process
//! environment, then from the file. The `aoex` dispatcher asks [`project`]
//! for the variables whose value in force comes from a layer over the
//! host's line and sets them for the command it starts ([`MARK`] names them,
//! so the next dispatcher down the line resolves them again for ITS family).
//! A daemon that decides for several families asks [`EnvLayers::value`].
//!
//! A VARIABLE GIVEN TO ONE CALL WINS over every layer, as it wins over the
//! file. One that says what the host's line says is the host's line (the
//! services get the files as their environment).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::catalogue::{env_store, shown, validate, Catalogue, Setting};
use crate::layers::{force_names, resolve, Candidate, Deps, Inputs, Resolved, Run, Source, GLOBAL};
use crate::stores;

/// The variable naming what a dispatcher set from the layers: a JSON map,
/// variable → value.
pub const MARK: &str = "AO_CFGS_LAYERED";

/// WHY A SETTING HAS ONE VALUE FOR THE HOST, or None — then it is layered.
pub fn host_bound(s: &Setting) -> Option<&'static str> {
    if !env_store(&s.store) {
        return Some("it does not live in an environment file");
    }
    if s.host_only {
        return Some("its catalogue says so (host_only)");
    }
    if s.family() == GLOBAL {
        return Some("it describes the installation itself (family ao)");
    }
    match s.group.as_str() {
        "security" => return Some("a security setting protects the whole host"),
        "ceph" => return Some("the estate has one Ceph cluster"),
        "gates" => return Some("the gates hold for every family"),
        _ => {}
    }
    if !s.applies.is_empty() && s.applies.iter().all(|a| a.starts_with("restart:")) {
        return Some("only a service reads it, at its start");
    }
    None
}

/// An environment setting with family layers.
pub fn env_layered(s: &Setting) -> bool {
    host_bound(s).is_none()
}

// ── the layer files ─────────────────────────────────────────────────

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct EnvFile {
    #[serde(default)]
    values: Map<String, Value>,
}

pub fn env_layer_path(ao_data: &Path, family: &str) -> PathBuf {
    ao_data.join(family).join("cfgs").join("env.json")
}

fn accounts_dir(ao_data: &Path) -> PathBuf {
    ao_data.join(GLOBAL).join("cfgs").join("env-accounts")
}

/// Does any account hold an environment value of its own? (Then, and only
/// then, a reader needs to know who is calling.)
pub fn any_account(ao_data: &Path) -> bool {
    accounts_dir(ao_data).is_dir()
}

fn load(p: &Path) -> Map<String, Value> {
    std::fs::read(p).ok().and_then(|b| serde_json::from_slice::<EnvFile>(&b).ok()).unwrap_or_default().values
}

/// [`load`] for a writer: a file that is there and cannot be read is an
/// error, never an empty layer written over it.
fn load_strict(p: &Path) -> Result<Map<String, Value>, String> {
    match crate::doc::bytes(p)? {
        Some(b) => serde_json::from_slice::<EnvFile>(&b).map(|f| f.values).map_err(|e| crate::doc::unreadable(p, e)),
        None => Ok(Map::new()),
    }
}

fn save(p: &Path, values: Map<String, Value>, private: bool) -> Result<(), String> {
    let body = serde_json::to_vec_pretty(&EnvFile { values }).map_err(|e| e.to_string())?;
    if private {
        private_dir(p)?;
        return crate::doc::replace(p, &body, 0o600, true);
    }
    crate::doc::replace(p, &body, 0o644, false)
}

/// The directory of a private document, 0700.
fn private_dir(p: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let d = p.parent().expect("a layer file has a directory");
    let said = |e: std::io::Error| format!("{}: {e}", d.display());
    std::fs::create_dir_all(d).map_err(said)?;
    std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o700)).map_err(said)
}

/// WHERE A VALUE OVER THE HOST'S LINE IS WRITTEN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvAt {
    Family(String),
    Account(String),
}

impl EnvAt {
    fn path(&self, ao_data: &Path) -> Result<PathBuf, String> {
        match self {
            EnvAt::Family(f) => Ok(env_layer_path(ao_data, f)),
            EnvAt::Account(u) => Ok(accounts_dir(ao_data).join(stores::user_file_name(u)?)),
        }
    }
}

// ── the resolution ──────────────────────────────────────────────────

/// The layers of the environment settings on disk.
pub struct EnvLayers<'a> {
    pub ao_home: &'a Path,
    pub ao_data: &'a Path,
    pub deps: &'a Deps,
}

impl EnvLayers<'_> {
    /// A layer's own valid value (none, or no longer valid: inherited).
    pub fn held(&self, at: &EnvAt, s: &Setting) -> Option<Value> {
        load(&at.path(self.ao_data).ok()?).get(&s.key).and_then(|v| validate(s, v).ok())
    }

    /// WHICH ACCOUNTS HOLD A VALUE OF THEIR OWN of an environment setting
    /// (`accounts: true`), and that value, by name.
    pub fn accounts_own(&self, s: &Setting) -> Vec<crate::layers::AccountValue> {
        if !s.accounts || !env_layered(s) {
            return Vec::new();
        }
        let mut names: Vec<String> = std::fs::read_dir(accounts_dir(self.ao_data))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".json")).map(str::to_string))
            .collect();
        names.sort();
        names.into_iter().filter_map(|a| self.held(&EnvAt::Account(a.clone()), s).map(|value| crate::layers::AccountValue { account: a, value })).collect()
    }

    /// The host's line, as a value of the setting.
    pub fn host(&self, s: &Setting) -> Option<Value> {
        stores::setting_env_value(self.ao_home, s).and_then(|(v, _)| validate(s, &Value::String(v)).ok())
    }

    pub fn forced(&self, s: &Setting) -> bool {
        env_layered(s) && force_names(self.ao_data, s)
    }

    /// Every layer's value of `s` for `target`, `run` who runs it
    /// ([`Run`]), `user` the account.
    pub fn inputs<'r>(&self, s: &Setting, target: &str, run: impl Into<Run<'r>>, user: Option<&str>) -> Inputs {
        let global = self.host(s);
        if !env_layered(s) {
            return Inputs { global, ..Default::default() };
        }
        let family = |f: &str| self.held(&EnvAt::Family(f.to_string()), s);
        let own = if target == GLOBAL { None } else { family(target) };
        let run = run.into().of(self.deps, s, target);
        let held = |f: &str| family(f).map(|v| (f.to_string(), v));
        let (suite, caller) = (run.suite.and_then(held), run.caller.and_then(held));
        let candidates = if caller.is_none() && target != GLOBAL {
            self.deps.callers_of(target).into_iter().filter(|f| suite.as_ref().is_none_or(|(x, _)| x != f)).filter_map(|f| family(&f).map(|value| Candidate { family: f, value })).collect()
        } else {
            Vec::new()
        };
        let account = user.filter(|_| s.accounts).and_then(|u| self.held(&EnvAt::Account(u.to_string()), s));
        Inputs { global, suite, caller, own, account, forced: self.forced(s), candidates }
    }

    pub fn resolve<'r>(&self, s: &Setting, target: &str, run: impl Into<Run<'r>>, user: Option<&str>) -> Resolved {
        resolve(s, self.inputs(s, target, run, user))
    }

    /// THE VALUE IN FORCE FOR A FAMILY in a process that decides for several
    /// of them (a daemon): the variable when it was given to this call, else
    /// the resolution.
    pub fn value<'r>(&self, s: &Setting, target: &str, run: impl Into<Run<'r>>, user: Option<&str>, env: &dyn Fn(&str) -> Option<String>) -> Value {
        if let Some(v) = self.given(s, env).and_then(|t| validate(s, &Value::String(t)).ok()) {
            return v;
        }
        self.resolve(s, target, run, user).value
    }

    /// The variable as this call was given it: set, not by a dispatcher from
    /// the layers, and not what the host's line says.
    fn given(&self, s: &Setting, env: &dyn Fn(&str) -> Option<String>) -> Option<String> {
        let name = s.env_name()?;
        let v = env(&name).filter(|v| !v.trim().is_empty())?;
        if marked(env).get(&name) == Some(&v) {
            return None;
        }
        (stores::setting_env_value(self.ao_home, s).map(|(h, _)| h).as_deref() != Some(v.as_str())).then_some(v)
    }

    /// SET (Some) OR RESET TO INHERITED (None) a value over the host's line:
    /// the value checked, a setting with one value for the host and a forced
    /// one refused. The caller checks the permission.
    pub fn write(&self, s: &Setting, at: &EnvAt, value: Option<&Value>) -> Result<Option<Value>, String> {
        if let Some(why) = host_bound(s) {
            return Err(format!("{}: one value for the host, no family layer — {why}; drop --family", s.key));
        }
        match at {
            EnvAt::Family(f) if f == GLOBAL => return Err(format!("{}: the global value is the host's line in its environment file", s.key)),
            EnvAt::Account(_) if !s.accounts => return Err(format!("{}: not a per-account setting", s.key)),
            _ => {}
        }
        let typed = value.map(|v| validate(s, v)).transpose()?;
        if let Some(v) = &typed {
            stores::env_text(v).map_err(|e| format!("{}: {e}", s.key))?;
            // a reset below a force only removes a value that does not count
            if self.forced(s) {
                return Err(format!("{}: forced by global (family ao) — only the host's value counts; lifting it needs `configure` on ao (`aoex cfgs force key --key … --clear true`)", s.key));
            }
        }
        let p = at.path(self.ao_data)?;
        if typed.is_none() && !load_strict(&p)?.contains_key(&s.key) {
            return Ok(None);
        }
        let private = matches!(at, EnvAt::Account(_));
        if private {
            private_dir(&p)?;
        }
        crate::doc::locked(&p, || {
            let mut m = load_strict(&p)?;
            match &typed {
                Some(v) => {
                    m.insert(s.key.clone(), v.clone());
                }
                None => {
                    m.remove(&s.key);
                }
            }
            save(&p, m, private)
        })?;
        Ok(typed)
    }
}

// ── the dispatcher's part ───────────────────────────────────────────

/// What a dispatcher above set from the layers (variable → value).
pub fn marked(env: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    env(MARK).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// THE VARIABLES A DISPATCHER TAKES OUT before it reads the estate's
/// configuration: what a dispatcher above it set from the layers for
/// another family, still as it was set (one changed since is the caller's).
pub fn inherited(env: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    marked(env).into_iter().filter(|(k, v)| env(k).as_ref() == Some(v)).map(|(k, _)| k).collect()
}

/// THE VARIABLES TO SET FOR A COMMAND OF `target`: each setting a layer over
/// the host's line holds a value of, and that value is the one in force.
/// Empty — with no catalogue read — when no such layer holds anything.
/// `user` is asked only when an account holds a value.
pub fn project<'r>(ao_home: &Path, ao_data: &Path, target: &str, run: impl Into<Run<'r>>, user: &dyn Fn() -> Option<String>, env: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let run = run.into();
    let mut out = BTreeMap::new();
    if target == GLOBAL {
        return out;
    }
    let account = any_account(ao_data).then(user).flatten();
    let files = [Some(env_layer_path(ao_data, target)), run.suite.map(|c| env_layer_path(ao_data, c)), run.caller.map(|c| env_layer_path(ao_data, c)), account.as_ref().and_then(|u| EnvAt::Account(u.clone()).path(ao_data).ok())];
    let keys: BTreeSet<String> = files.into_iter().flatten().flat_map(|p| load(&p).into_iter().map(|(k, _)| k)).collect();
    if keys.is_empty() {
        return out;
    }
    let deps = Deps::installed(ao_home);
    let l = EnvLayers { ao_home, ao_data, deps: &deps };
    let mut cats: BTreeMap<String, Option<Catalogue>> = BTreeMap::new();
    for k in keys {
        let fam = k.split('.').next().unwrap_or_default().to_string();
        // a family is one directory name, so a key cannot lead out of the installation
        if fam.is_empty() || !fam.chars().all(|c| c.is_ascii_alphanumeric()) {
            continue;
        }
        let cat = cats.entry(fam.clone()).or_insert_with(|| crate::discover::read(&ao_home.join(&fam).join(crate::CATALOGUE_REL)).ok());
        let Some(s) = cat.as_ref().and_then(|c| c.settings.iter().find(|s| s.key == k)) else { continue };
        let Some(name) = s.env_name().filter(|_| env_layered(s)) else { continue };
        if l.given(s, env).is_some() {
            continue;
        }
        let r = l.resolve(s, target, run, account.as_deref());
        if ![Source::Default.word(), Source::Global.word(), Source::Forced.word()].contains(&r.source) {
            out.insert(name, shown(&r.value));
        }
    }
    out
}
