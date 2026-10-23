//! `aoex cfgs` — EVERY FAMILY'S SETTINGS ON THE COMMAND LINE (user-ruled
//! 2026-10-15: "i want to change the configs not only in the browser but
//! also on the command line (with an extensive help)"; "configs do not
//! only control the gui").
//!
//! The settings are the catalogues the installed families ship
//! (`$AO_HOME/<family>/specs/configs/settings.yaml`, read by cfgs-lib).
//! `help` explains them — with no daemon running; `list` and `get` show
//! the values in force; `set` and `reset` change one where it lives:
//!
//! - a family GUI daemon's store (an account's own preferences, a family's
//!   GUI configuration, the estate's authorization policy) THROUGH the
//!   running daemon (`/api/v1/settings`), with the caller's session — the
//!   daemon checks the value and the permission, and an open GUI takes the
//!   change;
//! - an environment file of the installation (`$AO_HOME/config/ao.env`,
//!   `config/<family>.env`) directly — the caller's permission checked
//!   here — and the command names the service to restart. It never
//!   restarts anything.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use cfgs_lib::catalogue::{daemon_store, env_store, shared_store};
use cfgs_lib::{allowed, permission_for, shown, stores, validate, Catalogue, Catalogues, Setting};
use clap::{Parser, Subcommand};
use serde_json::{json, Value};

/// Every family's settings: what each one does, its value, and changing it.
///
/// A setting is named `<family>.<section>.<name>` (fgui.tables.max-length,
/// wfen.engine.service-account). `aoex cfgs help` explains every one;
/// `aoex cfgs help <family|section|key>` one part in full.
#[derive(Parser)]
#[command(name = "aoex-cfgs", bin_name = "aoex cfgs", version, disable_help_subcommand = true)]
struct Cli {
    /// Read the catalogues of a fleet of checkouts (`<dir>/ao-*/specs/
    /// configs/settings.yaml`) instead of the installed families (a
    /// development host).
    #[arg(long, global = true, env = "AO_CFGS_CATALOGUE_ROOT", value_name = "DIR")]
    catalogue_root: Option<PathBuf>,
    #[command(subcommand)]
    command: Top,
}

#[derive(Subcommand)]
enum Top {
    /// Explain the settings: with no topic the command, the scopes, the
    /// stores, the permissions and every family's settings; with a family,
    /// a section (`<family>.<section>`) or a key, that part in full —
    /// values with their meanings, default, where it is stored, who may
    /// change it, when a change counts, examples and the current value.
    Help {
        /// A family (`fgui`), a section (`fgui.tables`) or a setting
        /// (`fgui.tables.max-length`).
        topic: Option<String>,
    },
    /// The settings with their values in force and where each comes from.
    List {
        /// Only this family's settings.
        family: Option<String>,
        /// Only one scope: user | instance | estate.
        #[arg(long)]
        scope: Option<String>,
        /// Only one section (its id, e.g. `tables`).
        #[arg(long)]
        section: Option<String>,
        /// The value of a family's own GUI settings (instance scope) for
        /// this family's daemon; without it every family's value is shown.
        #[arg(long = "family", value_name = "F")]
        daemon: Option<String>,
        /// JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// One setting's value in force and where it comes from.
    Get {
        key: String,
        /// For a family's own GUI setting: this family's daemon only.
        #[arg(long)]
        family: Option<String>,
        /// JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Change one setting where it lives.
    ///
    /// An account's own setting goes to its preferences through a running
    /// GUI daemon; a family's GUI setting to every family's daemon (or
    /// --family's only); an estate setting into its environment file, and
    /// the command names the service that must restart.
    Set {
        key: String,
        value: String,
        /// For a family's own GUI setting: only this family's daemon.
        #[arg(long)]
        family: Option<String>,
    },
    /// Back to the default: the stored value is removed.
    Reset {
        key: String,
        /// For a family's own GUI setting: only this family's daemon.
        #[arg(long)]
        family: Option<String>,
    },
    /// Write the man pages (`aoex-cfgs.1`, `aoex-cfgs-<verb>.1`).
    #[command(hide = true)]
    GenMan {
        #[arg(long, default_value = "cli/man")]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    // the fleet policy: policy set | get, --policy P | none, the default policy
    let cli = command_spec::clap_bridge::parse_with_policy::<Cli>();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("aoex cfgs: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    if let Top::GenMan { out } = &cli.command {
        return gen_man(out);
    }
    let env = Env::from_process();
    let cats = catalogues(&env, cli.catalogue_root.as_deref());
    for p in &cats.problems {
        eprintln!("aoex cfgs: warning: {p}");
    }
    match cli.command {
        Top::Help { topic } => help(&env, &cats, topic.as_deref()),
        Top::List { family, scope, section, daemon, json } => list(&env, &cats, family.as_deref(), scope.as_deref(), section.as_deref(), daemon.as_deref(), json),
        Top::Get { key, family, json } => get(&env, &cats, &key, family.as_deref(), json),
        Top::Set { key, value, family } => change(&env, &cats, &key, Some(Value::String(value)), family.as_deref()),
        Top::Reset { key, family } => change(&env, &cats, &key, None, family.as_deref()),
        Top::GenMan { .. } => unreachable!(),
    }
}

// ── the estate ─────────────────────────────────────────────────────

/// The installation and data roots — the `aoex` dispatcher sets both from
/// `$AO_HOME/config/ao.env`. Never a guess for AO_DATA: without it nothing
/// that lives there is read or written.
struct Env {
    ao_home: PathBuf,
    ao_data: Option<PathBuf>,
}

impl Env {
    fn from_process() -> Self {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty()).map(PathBuf::from);
        Env { ao_home: var("AO_HOME").unwrap_or_else(|| PathBuf::from("/appl/ao")), ao_data: var("AO_DATA") }
    }
    fn data(&self) -> Result<&Path, String> {
        self.ao_data.as_deref().ok_or_else(|| "AO_DATA is not set — the `aoex` dispatcher sets it from $AO_HOME/config/ao.env".to_string())
    }
}

/// The catalogues: a fleet of checkouts when named, else the installed
/// families; with none installed, the fleet the installation records
/// (AO_FLEET_ROOT, a development host).
fn catalogues(env: &Env, root: Option<&Path>) -> Catalogues {
    if let Some(r) = root {
        return cfgs_lib::fleet(r);
    }
    let c = cfgs_lib::installed(&env.ao_home);
    if !c.is_empty() {
        return c;
    }
    match std::env::var("AO_FLEET_ROOT").ok().filter(|v| !v.is_empty()) {
        Some(f) => cfgs_lib::fleet(Path::new(&f)),
        None => c,
    }
}

fn find<'a>(cats: &'a Catalogues, key: &str) -> Result<&'a Setting, String> {
    if cats.is_empty() {
        return Err("no family ships a settings catalogue here — none installed under AO_HOME (or name --catalogue-root)".into());
    }
    cats.setting(key).ok_or_else(|| {
        let near: Vec<&str> = cats.all().map(|(_, s)| s.key.as_str()).filter(|k| k.starts_with(key.split('.').next().unwrap_or("")) && !key.is_empty()).take(8).collect();
        if near.is_empty() {
            format!("unknown setting `{key}` — `aoex cfgs help` lists them")
        } else {
            format!("unknown setting `{key}` — of that family: {}", near.join(", "))
        }
    })
}

// ── the GUI daemons ────────────────────────────────────────────────

/// What became of a request to one family's daemon.
enum Reach {
    Ok(Value),
    /// The daemon answered with a refusal: its status and reason.
    Refused(u16, String),
    /// Nothing listens, or no answer in time.
    Unreachable,
}

/// THE FAMILY GUI DAEMONS of the estate: `$AO_DATA/ao/fgui-ports.map`
/// (family → port, on this host's loopback), the caller's session sent
/// along.
struct Daemons {
    ports: Vec<(String, u16)>,
    session: Option<String>,
    agent: ureq::Agent,
    rows: std::cell::RefCell<BTreeMap<String, Option<Value>>>,
}

impl Daemons {
    fn new(env: &Env) -> Self {
        let ports = env
            .ao_data
            .as_ref()
            .and_then(|d| std::fs::read_to_string(d.join("ao").join("fgui-ports.map")).ok())
            .map(|t| {
                t.lines()
                    .filter_map(|l| {
                        let mut it = l.split_whitespace();
                        let f = it.next()?;
                        let p = it.next()?.parse().ok()?;
                        (!f.starts_with('#')).then(|| (f.to_string(), p))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_millis(800)).timeout(Duration::from_secs(15)).build();
        Daemons { ports, session: user_lib::current_session(), agent, rows: Default::default() }
    }

    fn port(&self, family: &str) -> Option<u16> {
        self.ports.iter().find(|(f, _)| f == family).map(|(_, p)| *p)
    }

    fn call(&self, family: &str, method: &str, path: &str, body: Option<Value>) -> Reach {
        let Some(port) = self.port(family) else {
            return Reach::Unreachable;
        };
        let url = format!("http://127.0.0.1:{port}{path}");
        let mut req = self.agent.request(method, &url);
        if let Some(t) = &self.session {
            req = req.set("Authorization", &format!("Bearer {t}"));
        }
        let res = match body {
            Some(b) => req.send_json(b),
            None => req.call(),
        };
        match res {
            Ok(r) => match r.into_json::<Value>() {
                Ok(v) => Reach::Ok(v),
                // a daemon without the settings routes answers an unknown
                // path with the GUI's page
                Err(_) => Reach::Refused(0, "this daemon has no settings routes yet — install the fgui family and restart the estate".into()),
            },
            Err(ureq::Error::Status(code, r)) => {
                let why = r.into_json::<Value>().ok().and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string)).unwrap_or_default();
                let why = match code {
                    404 | 405 if why.is_empty() || !path.contains("/settings/") => {
                        "this daemon has no settings routes yet — install the fgui family and restart the estate".to_string()
                    }
                    _ if why.is_empty() => format!("HTTP {code}"),
                    _ => why,
                };
                Reach::Refused(code, why)
            }
            Err(_) => Reach::Unreachable,
        }
    }

    /// One family's settings rows (GET /api/v1/settings), cached.
    fn rows(&self, family: &str) -> Option<Value> {
        if let Some(v) = self.rows.borrow().get(family) {
            return v.clone();
        }
        let v = match self.call(family, "GET", "/api/v1/settings", None) {
            Reach::Ok(v) => Some(v),
            _ => None,
        };
        self.rows.borrow_mut().insert(family.to_string(), v.clone());
        v
    }

    /// The setting's row as one family's daemon serves it.
    fn row(&self, family: &str, key: &str) -> Option<Value> {
        self.rows(family)?.get("settings")?.as_array()?.iter().find(|r| r.get("key").and_then(|k| k.as_str()) == Some(key)).cloned()
    }

    /// The daemon to ask about a store shared by every family: `ao` first
    /// (the platform's own), else any that answers.
    fn any(&self) -> Option<String> {
        let mut order: Vec<&str> = self.ports.iter().map(|(f, _)| f.as_str()).collect();
        order.sort_by_key(|f| (*f != "ao", *f));
        order.into_iter().find(|f| self.rows(f).is_some()).map(str::to_string)
    }
}

// ── values in force ────────────────────────────────────────────────

/// A value and where it comes from.
struct Current {
    value: Value,
    source: String,
}

fn typed_or_default(s: &Setting, v: Option<Value>, from: &str) -> Current {
    match v.and_then(|v| validate(s, &v).ok()) {
        Some(v) => Current { value: v, source: from.into() },
        None => Current { value: s.default.clone(), source: "default".into() },
    }
}

/// The account a user setting belongs to, read here (no daemon): the
/// session's account, or the OS user on an estate without accounts.
fn caller(env: &Env) -> Result<Option<String>, String> {
    let Some(auth) = accounts(env)? else {
        return Ok(Some(stores::local_user()));
    };
    Ok(user_lib::current_session().and_then(|t| auth.session(&t)).map(|i| i.user))
}

/// THE ESTATE'S ACCOUNTS, when it has any: None for an estate without an
/// account store (local mode). Never opened where there is no store — the
/// account plane would make its session key there.
fn accounts(env: &Env) -> Result<Option<user_lib::Auth>, String> {
    let users = env.data()?.join("ao").join("users.toml");
    if !users.is_file() {
        return Ok(None);
    }
    let auth = user_lib::Auth::with_paths(users, roles_file(env));
    Ok(auth.enrolled().then_some(auth))
}

fn roles_file(env: &Env) -> PathBuf {
    std::env::var("AO_ROLES_FILE").ok().filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| env.ao_home.join("config").join("roles.yaml"))
}

/// A setting's value read from its store's file (no daemon): `family` is
/// the daemon's family for a per-family store.
fn from_file(env: &Env, s: &Setting, family: Option<&str>, user: Option<&str>) -> Option<Current> {
    let field = s.store_field();
    let data = env.ao_data.as_deref();
    let v = match s.store.as_str() {
        "user-prefs" => {
            let (d, u) = (data?, user?);
            stores::load_prefs(d, u).get(&s.key).cloned()
        }
        "fgui-config" => stores::json_field(&stores::fgui_state_dir(data?, family?).join("config.json"), &field),
        "fgui-settings" => stores::json_field(&stores::fgui_state_dir(data?, family?).join("settings.json"), &field),
        "fgui-auth" => stores::auth_mode(&stores::auth_policy_path(data?)).map(Value::String),
        "ao-env" | "env-file" => stores::env_file_path(&env.ao_home, s).and_then(|f| stores::env_value(&f, s.env.as_deref()?)).map(Value::String),
        _ => None,
    };
    Some(typed_or_default(s, v, "file"))
}

/// The value in force of a setting kept by the GUI daemons, as `family`'s
/// daemon reports it, else from the file.
fn daemon_value(env: &Env, d: &Daemons, s: &Setting, family: &str, user: &dyn Fn() -> Option<String>) -> Option<Current> {
    if let Some(r) = d.row(family, &s.key) {
        let v = r.get("value").cloned().unwrap_or(Value::Null);
        let src = r.get("source").and_then(|x| x.as_str()).unwrap_or("daemon");
        return Some(Current { value: v, source: format!("{src}, via {family}'s daemon") });
    }
    from_file(env, s, Some(family), user().as_deref())
}

/// The families whose GUI daemon keeps a per-family setting: the ports
/// map's, or one named.
fn per_family_targets(d: &Daemons, only: Option<&str>) -> Result<Vec<String>, String> {
    match only {
        Some(f) => {
            if d.port(f).is_none() {
                return Err(format!("no GUI daemon of family `{f}` in fgui-ports.map"));
            }
            Ok(vec![f.to_string()])
        }
        None => {
            let v: Vec<String> = d.ports.iter().map(|(f, _)| f.clone()).collect();
            if v.is_empty() {
                return Err("no GUI daemon is recorded ($AO_DATA/ao/fgui-ports.map is missing or empty)".into());
            }
            Ok(v)
        }
    }
}

/// Every value of a setting in force: one line per family for a
/// per-family store, else one.
fn values(env: &Env, d: &Daemons, s: &Setting, only: Option<&str>) -> Result<Vec<(Option<String>, Current)>, String> {
    let user_cell = std::cell::OnceCell::new();
    let user = || user_cell.get_or_init(|| caller(env).ok().flatten()).clone();
    if env_store(&s.store) {
        return Ok(vec![(None, from_file(env, s, None, None).unwrap_or(Current { value: s.default.clone(), source: "default".into() }))]);
    }
    if !daemon_store(&s.store) {
        return Ok(vec![(None, Current { value: s.default.clone(), source: format!("default — store `{}` is not one cfgs reads", s.store) })]);
    }
    if shared_store(&s.store) {
        let fam = only.map(str::to_string).or_else(|| d.any());
        let cur = match &fam {
            Some(f) => daemon_value(env, d, s, f, &user),
            None => from_file(env, s, None, user().as_deref()),
        };
        return Ok(vec![(None, cur.unwrap_or(Current { value: s.default.clone(), source: "default (no session or no AO_DATA)".into() }))]);
    }
    let mut out = Vec::new();
    for f in per_family_targets(d, only)? {
        let cur = daemon_value(env, d, s, &f, &user).unwrap_or(Current { value: s.default.clone(), source: "default".into() });
        out.push((Some(f), cur));
    }
    Ok(out)
}

// ── list / get ─────────────────────────────────────────────────────

fn selected<'a>(cats: &'a Catalogues, family: Option<&str>, scope: Option<&str>, section: Option<&str>) -> Result<Vec<(&'a Catalogue, &'a Setting)>, String> {
    if let Some(sc) = scope {
        if !cfgs_lib::catalogue::SCOPES.contains(&sc) {
            return Err(format!("--scope {sc}: user | instance | estate"));
        }
    }
    if let Some(f) = family {
        if cats.family(f).is_none() {
            return Err(format!("no settings catalogue of family `{f}` — those there: {}", cats.families.iter().map(|(c, _)| c.family.as_str()).collect::<Vec<_>>().join(", ")));
        }
    }
    Ok(cats
        .all()
        .filter(|(c, s)| family.is_none_or(|f| c.family == f) && scope.is_none_or(|x| s.scope == x) && section.is_none_or(|x| s.section == x))
        .collect())
}

/// One setting's values as one cell: the same everywhere, or by family.
fn summary(vals: &[(Option<String>, Current)]) -> (String, String) {
    if vals.len() == 1 {
        return (shown(&vals[0].1.value), vals[0].1.source.clone());
    }
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (f, c) in vals {
        by.entry(shown(&c.value)).or_default().push(f.clone().unwrap_or_default());
    }
    if by.len() == 1 {
        let (v, fs) = by.into_iter().next().unwrap();
        return (v, format!("every family's daemon ({})", fs.len()));
    }
    let mut parts: Vec<(String, Vec<String>)> = by.into_iter().collect();
    parts.sort_by_key(|(_, fs)| std::cmp::Reverse(fs.len()));
    let text = parts
        .iter()
        .enumerate()
        .map(|(i, (v, fs))| if i == 0 && fs.len() > 4 { format!("{v} ({} families)", fs.len()) } else { format!("{v} ({})", fs.join(", ")) })
        .collect::<Vec<_>>()
        .join(" | ");
    (text, "per family".into())
}

fn list(env: &Env, cats: &Catalogues, family: Option<&str>, scope: Option<&str>, section: Option<&str>, daemon: Option<&str>, as_json: bool) -> Result<(), String> {
    let rows = selected(cats, family, scope, section)?;
    if rows.is_empty() {
        return Err("no setting matches".into());
    }
    let d = Daemons::new(env);
    let mut out = Vec::new();
    for (_, s) in rows {
        let vals = values(env, &d, s, daemon)?;
        out.push((s, vals));
    }
    if as_json {
        let v: Vec<Value> = out
            .iter()
            .map(|(s, vals)| {
                let per: Vec<Value> = vals.iter().map(|(f, c)| json!({ "family": f, "value": c.value, "source": c.source })).collect();
                json!({ "key": s.key, "scope": s.scope, "store": s.store, "default": s.default, "values": per })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let w = out.iter().map(|(s, _)| s.key.len()).max().unwrap_or(10);
    for (s, vals) in &out {
        let (v, src) = summary(vals);
        println!("{:<w$}  {:<8}  {}   [{}]", s.key, s.scope, v, src, w = w);
    }
    Ok(())
}

fn get(env: &Env, cats: &Catalogues, key: &str, family: Option<&str>, as_json: bool) -> Result<(), String> {
    let s = find(cats, key)?;
    let d = Daemons::new(env);
    let vals = values(env, &d, s, family)?;
    if as_json {
        let per: Vec<Value> = vals.iter().map(|(f, c)| json!({ "family": f, "value": c.value, "source": c.source })).collect();
        println!("{}", serde_json::to_string_pretty(&json!({ "key": s.key, "values": per })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if vals.len() == 1 {
        println!("{} = {}   [{}]", s.key, shown(&vals[0].1.value), vals[0].1.source);
    } else {
        for (f, c) in &vals {
            println!("{} = {}   [{}: {}]", s.key, shown(&c.value), f.as_deref().unwrap_or(""), c.source);
        }
    }
    Ok(())
}

// ── set / reset ────────────────────────────────────────────────────

/// GATE A CHANGE OF AN ENVIRONMENT FILE on the caller's permission, as the
/// daemon gates its stores: on an estate with accounts the session must
/// carry it; without accounts (local mode) the file's own permissions are
/// the only gate.
fn require(env: &Env, perm: &str) -> Result<(), String> {
    let Some(auth) = accounts(env)? else {
        return Ok(());
    };
    let tok = user_lib::current_session().ok_or_else(|| format!("log in (`aoex user login`) — this change needs the {perm} permission"))?;
    auth.require_permission(&tok, perm).map(|_| ())
}

fn change(env: &Env, cats: &Catalogues, key: &str, value: Option<Value>, family: Option<&str>) -> Result<(), String> {
    let s = find(cats, key)?;
    // the value is checked here first — a refusal names what it may be
    let typed = match &value {
        Some(v) => Some(validate(s, v)?),
        None => None,
    };
    if env_store(&s.store) {
        return change_env(env, s, typed);
    }
    if !daemon_store(&s.store) {
        return Err(format!("{}: it lives in `{}`, a store cfgs does not write — change it the way its family documents", s.key, s.store));
    }
    let d = Daemons::new(env);
    let targets: Vec<String> = if shared_store(&s.store) {
        match family.map(str::to_string).or_else(|| d.any()) {
            Some(f) => vec![f],
            None => return Err(format!("{}: no GUI daemon answers — it is kept by the running daemons (start the estate, or change it in the GUI later)", s.key)),
        }
    } else {
        per_family_targets(&d, family)?
    };
    let (method, path, body) = match &typed {
        Some(v) => ("PUT", "/api/v1/settings".to_string(), Some(json!({ s.key.clone(): v }))),
        None => ("DELETE", format!("/api/v1/settings/{}", s.key), None),
    };
    let what = match &typed {
        Some(v) => format!("{} = {}", s.key, shown(v)),
        None => format!("{} reset to its default {}", s.key, shown(&s.default)),
    };
    let (mut ok, mut refused, mut gone) = (Vec::new(), Vec::new(), Vec::new());
    for f in &targets {
        match d.call(f, method, &path, body.clone()) {
            Reach::Ok(_) => ok.push(f.clone()),
            Reach::Refused(code, why) => refused.push(format!("{f}: refused ({code}) — {why}")),
            Reach::Unreachable => gone.push(f.clone()),
        }
    }
    let whose = if s.is_user() { "for your account — every family's GUI".to_string() } else if shared_store(&s.store) { "for the whole estate".to_string() } else { String::new() };
    if !ok.is_empty() {
        if shared_store(&s.store) {
            println!("{what}   ({whose}; through {}'s daemon)", ok[0]);
        } else {
            println!("{what}   (OK in {} of {}: {})", ok.len(), targets.len(), ok.join(", "));
        }
    }
    for r in &refused {
        println!("  {r}");
    }
    if !gone.is_empty() {
        println!("  not running, unchanged: {}", gone.join(", "));
    }
    if ok.is_empty() {
        return Err(format!("{}: changed nowhere", s.key));
    }
    if !refused.is_empty() {
        return Err(format!("{}: refused by {} daemon(s)", s.key, refused.len()));
    }
    Ok(())
}

fn change_env(env: &Env, s: &Setting, typed: Option<Value>) -> Result<(), String> {
    let perm = permission_for(s).unwrap_or("configure");
    require(env, perm).map_err(|e| format!("{}: {e}", s.key))?;
    let file = stores::env_file_path(&env.ao_home, s).ok_or_else(|| format!("{}: no file named for store {}", s.key, s.store))?;
    let name = s.env.as_deref().ok_or_else(|| format!("{}: no variable named", s.key))?;
    let text = match &typed {
        Some(v) => Some(stores::env_text(v).map_err(|e| format!("{}: {e}", s.key))?),
        None => None,
    };
    stores::set_env_value(&file, name, text.as_deref()).map_err(|e| format!("{}: {e}", s.key))?;
    match &typed {
        Some(v) => println!("{} = {}   ({name} in {})", s.key, shown(v), file.display()),
        None => println!("{} reset to its default {}   ({name} removed from {})", s.key, shown(&s.default), file.display()),
    }
    println!("  takes effect {}", s.applies_text());
    let units = s.restarts();
    if !units.is_empty() {
        println!("  a running service reads it at its start — restart {} (cfgs never restarts a service)", units.join(", "));
    }
    // A VALUE IN THE ENVIRONMENT WINS over the file: say so, where this
    // shell already carries one (the dispatcher loads ao.env's AO_* lines,
    // so a wfen.env variable that ao.env also sets is shadowed by it)
    if let Ok(cur) = std::env::var(name) {
        let ours = text.as_deref().map(|t| t.trim_matches('"').to_string());
        if s.store == "env-file" && ours.as_deref() != Some(cur.as_str()) {
            println!("  note: {name}={cur} is set in this environment (ao.env or the shell) and wins over {}", file.display());
        }
    }
    Ok(())
}

// ── help ───────────────────────────────────────────────────────────

const WIDTH: usize = 78;

/// Fill a paragraph to the width, every line after an indent.
fn fill(text: &str, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let mut out = String::new();
    let mut line = String::new();
    for w in text.split_whitespace() {
        if !line.is_empty() && indent + line.chars().count() + 1 + w.chars().count() > WIDTH {
            out.push_str(&pad);
            out.push_str(&line);
            out.push('\n');
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() {
        out.push_str(&pad);
        out.push_str(&line);
        out.push('\n');
    }
    out
}

const OVERVIEW: &str = "\
aoex cfgs — every family's settings, explained and changed on the command line
by the same rules as in the GUI.

  aoex cfgs help [<family>|<family>.<section>|<key>]   this text, or one part in full
  aoex cfgs list [<family>] [--scope S] [--section S] [--family F] [--json]
  aoex cfgs get <key> [--family F] [--json]
  aoex cfgs set <key> <value> [--family F]
  aoex cfgs reset <key> [--family F]

A setting is named <family>.<section>.<name>. Each installed family ships its
catalogue ($AO_HOME/<family>/specs/configs/settings.yaml); a value is checked
against it before anything is written, and a refusal names what is allowed.

SCOPES
  user      each account its own value — your GUI preferences, the same in
            every browser and every family's GUI
  instance  one value for every user of a family's GUI daemon (or of the
            estate's GUI policy)
  estate    one value for the host — a line of an environment file of the
            installation

STORES (where a value lives)
  user-prefs     $AO_DATA/ao/fgui-prefs/<account>.json — through a GUI daemon
  fgui-config    $AO_DATA/<family>/fgui/config.json — every family's daemon,
                 or --family F's only
  fgui-settings  $AO_DATA/<family>/fgui/settings.json — likewise
  fgui-auth      $AO_DATA/ao/fgui-auth.toml — through any one GUI daemon
  ao-env         $AO_HOME/config/ao.env — written here
  env-file       $AO_HOME/<file> (config/wfen.env, …) — written here

WHO MAY CHANGE WHAT (an estate with accounts; `aoex user login` first)
  user settings      your session
  instance, estate   the configure permission
  the authorization policy (fgui.general.auth-errors)   admin-users

WHEN A CHANGE COUNTS
  A GUI setting at once (an open GUI takes it within 30 s or on focus). An
  environment setting from the next command started, and in a running
  service after its restart — cfgs names the service and never restarts it.
";

fn help(env: &Env, cats: &Catalogues, topic: Option<&str>) -> Result<(), String> {
    let Some(t) = topic else {
        print!("{OVERVIEW}");
        if cats.is_empty() {
            println!("\nNo family ships a settings catalogue here (none under {}).", env.ao_home.display());
            return Ok(());
        }
        for (c, _) in &cats.families {
            println!();
            print!("{}", family_text(c, false));
        }
        println!("\n`aoex cfgs help <key>` gives a setting's full help, its examples and its current value.");
        return Ok(());
    };
    if let Some(c) = cats.family(t) {
        print!("{}", family_text(c, true));
        return Ok(());
    }
    if let Some((fam, sec)) = t.split_once('.').filter(|(_, r)| !r.contains('.')) {
        if let Some(c) = cats.family(fam) {
            if let Some(x) = c.sections.iter().find(|x| x.id == sec) {
                println!("{}.{} — {}", c.family, x.id, x.title);
                print!("{}", fill(&x.help, 2));
                for s in c.settings.iter().filter(|s| s.section == sec) {
                    println!();
                    print!("{}", setting_text(s, None));
                }
                return Ok(());
            }
        }
    }
    let s = find(cats, t)?;
    let d = Daemons::new(env);
    let cur = values(env, &d, s, None).ok();
    print!("{}", setting_text(s, cur.as_deref()));
    Ok(())
}

fn family_text(c: &Catalogue, full: bool) -> String {
    let mut o = format!("{} — {} setting(s)\n", c.family.to_uppercase(), c.settings.len());
    for x in &c.sections {
        o.push_str(&format!("\n  {}.{} — {}\n", c.family, x.id, x.title));
        if full {
            o.push_str(&fill(&x.help, 4));
        }
        for s in c.settings.iter().filter(|s| s.section == x.id) {
            if full {
                o.push('\n');
                o.push_str(&indent(&setting_text(s, None), 4));
            } else {
                o.push_str(&format!("    {:<38} {} · {} · default {}\n", s.key, s.scope, allowed(s), shown(&s.default)));
                o.push_str(&fill(&s.label, 6));
            }
        }
    }
    o
}

fn indent(t: &str, n: usize) -> String {
    let pad = " ".repeat(n);
    t.lines().map(|l| if l.is_empty() { "\n".to_string() } else { format!("{pad}{l}\n") }).collect()
}

fn where_text(s: &Setting) -> String {
    match s.store.as_str() {
        "user-prefs" => "your account's preferences, $AO_DATA/ao/fgui-prefs/<account>.json (written through a GUI daemon)".into(),
        "fgui-config" => format!("$AO_DATA/<family>/fgui/config.json, field {} (each family's GUI daemon)", s.store_field()),
        "fgui-settings" => format!("$AO_DATA/<family>/fgui/settings.json, field {} (each family's GUI daemon)", s.store_field()),
        "fgui-auth" => "$AO_DATA/ao/fgui-auth.toml (the estate's; through any GUI daemon)".into(),
        "ao-env" => format!("{}=… in $AO_HOME/config/ao.env", s.env.as_deref().unwrap_or("?")),
        "env-file" => format!("{}=… in $AO_HOME/{}", s.env.as_deref().unwrap_or("?"), s.file.as_deref().unwrap_or("?")),
        other => format!("store `{other}` (not one cfgs writes)"),
    }
}

fn setting_text(s: &Setting, cur: Option<&[(Option<String>, Current)]>) -> String {
    let mut o = format!("{} — {}\n", s.key, s.label);
    o.push_str(&fill(&s.help, 2));
    o.push_str(&format!("  type      {} — {}\n", s.kind, allowed(s)));
    if !s.values.is_empty() {
        o.push_str("  values\n");
        let w = s.values.iter().map(|v| v.value.len()).max().unwrap_or(4);
        for v in &s.values {
            o.push_str(&format!("    {:<w$}  {}\n", v.value, v.meaning, w = w));
        }
    }
    o.push_str(&format!("  default   {}\n", if shown(&s.default).is_empty() { "(empty)".to_string() } else { shown(&s.default) }));
    o.push_str(&format!("  scope     {}\n", s.scope));
    o.push_str(&format!("  stored in {}\n", where_text(s)));
    o.push_str(&format!(
        "  who       {}\n",
        match permission_for(s) {
            None => "your own session (each account its own value)".to_string(),
            Some(p) => format!("the {p} permission (an estate with accounts)"),
        }
    ));
    o.push_str(&format!("  counts    {}\n", s.applies_text()));
    if !s.examples.is_empty() {
        o.push_str("  examples\n");
        for e in &s.examples {
            let v = if e.value.is_empty() { "\"\"".to_string() } else if e.value.contains(' ') { format!("'{}'", e.value) } else { e.value.clone() };
            o.push_str(&format!("    aoex cfgs set {} {v}\n", s.key));
            if !e.gives.is_empty() {
                o.push_str(&fill(&format!("→ {}", e.gives), 6));
            }
        }
    }
    if let Some(vals) = cur {
        let (v, src) = summary(vals);
        o.push_str(&format!("  now       {}   [{}]\n", if v.is_empty() { "(empty)".into() } else { v }, src));
    }
    o
}

// ── man pages ──────────────────────────────────────────────────────

fn gen_man(out: &Path) -> Result<(), String> {
    use clap::CommandFactory;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    fn write(cmd: &clap::Command, name: &str, out: &Path) -> Result<(), String> {
        let mut buf = Vec::new();
        clap_mangen::Man::new(cmd.clone().name(name.to_string())).render(&mut buf).map_err(|e| e.to_string())?;
        std::fs::write(out.join(format!("{name}.1")), buf).map_err(|e| e.to_string())?;
        for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set()) {
            write(sub, &format!("{name}-{}", sub.get_name()), out)?;
        }
        Ok(())
    }
    write(&command_spec::clap_bridge::with_policy(Cli::command(), "cfgs"), "aoex-cfgs", out)
}
