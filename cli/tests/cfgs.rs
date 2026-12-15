//! `aoex cfgs` against a scratch installation: the catalogues installed
//! under a temporary AO_HOME, the data root a temporary AO_DATA — never the
//! operator's.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const DEMO: &str = r##"
family: demo
settings:
  - { key: demo.engine.account, group: security, scope: estate, store: ao-env, env: AO_DEMO_ACCOUNT, label: service account, type: string, default: demo, help: "The account scheduled work runs as.", examples: [{value: anna, gives: "runs as anna"}], applies: [next-command, "restart:ao-demo.service"] }
  - { key: demo.engine.mode, group: engines, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_MODE, label: mode, type: enum, values: [{value: tiny, meaning: "capped"}, {value: enterprise, meaning: "no caps"}], default: tiny, help: "The engine's mode.", applies: [next-command] }
  - { key: demo.engine.spawn, group: runs, scope: instance, store: fgui-settings, field: auto_spawn, label: auto-spawn, type: bool, default: false, help: "Spawn the engine." }
  - { key: demo.tables.rule, group: tables, scope: user, store: user-prefs, label: rule, type: enum, values: [{value: average, meaning: "the mean"}, {value: maximum, meaning: "the longest"}], default: average, help: "How a column is shortened.", gui: { key: ao_table_display, field: rule, as: json } }
  - { key: demo.tables.max-length, group: tables, scope: user, store: user-prefs, label: max, type: int, min: 1, max: 1000, default: 40, help: "The longest column.", gui: { key: ao_table_display, field: maxCh, as: json } }
  - { key: demo.look.firm, group: appearance, scope: instance, store: fgui-config, field: firm, label: firm, type: string, default: aomation, help: "The firm's name." }
  - { key: demo.storage.archiver, group: storage, scope: instance, store: cfgs, label: archiver, type: enum, values: [{value: tar-zstd}, {value: tar}, {value: zip}], default: tar-zstd, help: "The container archiver." }
"##;

/// The closure the layers read: ctnr is run by pkmg and prot.
const DEPS: &str = r#"
families:
- { family: ao, class: control, require-all: [ao, fgui] }
- { family: ctnr, class: substrate, require-all: [ao, ctnr] }
- { family: pkmg, class: substrate, require-all: [ao, ctnr, pkmg] }
- { family: prot, class: product, require-all: [ao, ctnr, pkmg, prot] }
"#;

struct Estate {
    _t: tempfile::TempDir,
    home: PathBuf,
    data: PathBuf,
    user_home: PathBuf,
}

/// A scratch installation with the demo catalogue and, where the sibling
/// checkouts are there, the fleet's shipped ones.
fn estate() -> Estate {
    let t = tempfile::tempdir().unwrap();
    let home = t.path().join("home");
    let data = t.path().join("data");
    let user_home = t.path().join("user");
    std::fs::create_dir_all(home.join("config")).unwrap();
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&user_home).unwrap();
    std::fs::write(home.join("config/ao.env"), "# the roots\nAO_HOME=/appl/ao\n").unwrap();
    let put = |fam: &str, body: &str| {
        let d = home.join(fam).join("specs/configs");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("settings.yaml"), body).unwrap();
    };
    put("demo", DEMO);
    std::fs::create_dir_all(home.join("ao/specs/deploy")).unwrap();
    std::fs::write(home.join("ao/specs/deploy/family-deps.yaml"), DEPS).unwrap();
    // the fleet above this checkout's side of the layout (op/, cl/, in/)
    let fleet = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    for f in ["fgui", "wfen", "pkmg"] {
        let src = ["op", "cl", "in"].iter().map(|s| fleet.join(s).join(f)).find(|d| d.is_dir()).unwrap_or_else(|| fleet.join(f)).join("specs/configs/settings.yaml");
        if let Ok(b) = std::fs::read_to_string(src) {
            put(f, &b);
        }
    }
    Estate { _t: t, home, data, user_home }
}

impl Estate {
    fn cfgs(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_aoex-cfgs"))
            .args(args)
            .env("AO_HOME", &self.home)
            .env("AO_DATA", &self.data)
            // a scratch HOME: the operator's own session file never reaches the test
            .env("HOME", &self.user_home)
            .env_remove("AO_SESSION")
            .env_remove("AO_SESSION_FILE")
            .env_remove("AO_CFGS_CATALOGUE_ROOT")
            .env_remove("AO_FLEET_ROOT")
            .env_remove("AO_DEMO_MODE")
            .env_remove("AO_ROLES_FILE")
            .env_remove("AO_USERS_FILE")
            .env_remove("AO_RUN_FAMILY")
            .env("USER", "anna")
            .output()
            .unwrap()
    }
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn help_names_every_setting_of_every_installed_family() {
    let e = estate();
    let o = e.cfgs(&["help"]);
    assert!(o.status.success(), "{}", err(&o));
    let text = out(&o);
    for word in ["GLOBAL AND FAMILY CONFIGURATION", "FORCED", "SCOPES", "GROUPS", "WHO MAY CHANGE WHAT", "WHEN A CHANGE COUNTS"] {
        assert!(text.contains(word), "{word}");
    }
    let mut n = 0;
    for fam in std::fs::read_dir(&e.home).unwrap().flatten() {
        let f = fam.path().join("specs/configs/settings.yaml");
        let Ok(c) = cfgs_lib::discover::read(&f) else { continue };
        for s in &c.settings {
            assert!(text.contains(&s.key), "{} missing from the help", s.key);
            n += 1;
        }
    }
    assert!(n >= 3, "{n}");
    // a family BY GROUP (in the vocabulary's order), a family's group, a
    // group across the families and a key in full
    let fam = out(&e.cfgs(&["help", "demo"]));
    assert!(fam.contains("  engines — engines") && fam.contains("demo.tables.rule"), "{fam}");
    let (a, b) = (fam.find("  engines — engines").unwrap(), fam.find("  tables — tables").unwrap());
    assert!(a < b && fam.find("  runs — runs").unwrap() < b, "{fam}");
    let sec = out(&e.cfgs(&["help", "demo.engines"]));
    assert!(sec.contains("demo.engine.mode") && !sec.contains("demo.tables.rule"), "{sec}");
    let grp = out(&e.cfgs(&["help", "tables"]));
    assert!(grp.starts_with("TABLES — tables") && grp.contains("demo.tables.rule") && !grp.contains("demo.engine.mode"), "{grp}");
    let key = out(&e.cfgs(&["help", "demo.engine.account"]));
    for part in ["The account scheduled work runs as.", "default   demo", "group     security", "scope     host", "layers    one value — not inherited", "AO_DEMO_ACCOUNT=… in $AO_HOME/config/ao.env", "restart of ao-demo.service", "aoex cfgs set kv demo.engine.account anna", "now       demo"] {
        assert!(key.contains(part), "{part}: {key}");
    }
    // help reads, it never writes: nothing under AO_DATA
    assert_eq!(std::fs::read_dir(&e.data).unwrap().count(), 0);
}

#[test]
fn an_estate_setting_is_set_read_and_reset_in_its_file() {
    let e = estate();
    let o = e.cfgs(&["set", "kv", "demo.engine.account", "anna"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("restart ao-demo.service (cfgs never restarts a service)"), "{}", out(&o));
    let env = std::fs::read_to_string(e.home.join("config/ao.env")).unwrap();
    assert_eq!(env, "# the roots\nAO_HOME=/appl/ao\nAO_DEMO_ACCOUNT=anna\n");
    assert!(out(&e.cfgs(&["get", "key", "demo.engine.account"])).contains("demo.engine.account = anna   [host]"));
    // its own file, made beside ao.env
    assert!(e.cfgs(&["set", "kv", "demo.engine.mode", "enterprise"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/demo.env")).unwrap(), "AO_DEMO_MODE=enterprise\n");
    let j: serde_json::Value = serde_json::from_slice(&e.cfgs(&["get", "key", "demo.engine.mode", "--json"]).stdout).unwrap();
    assert_eq!(j["values"][0]["value"], "enterprise");
    // back to the default: the line goes, the comment stays
    assert!(e.cfgs(&["reset", "key", "demo.engine.account"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap(), "# the roots\nAO_HOME=/appl/ao\n");
    let l = out(&e.cfgs(&["list", "kvs", "demo", "--scope", "estate"]));
    assert!(l.contains("demo.engine.account") && l.contains("[default]") && l.contains("enterprise   [host]"), "{l}");
}

#[test]
fn a_bad_value_or_key_is_refused_by_name() {
    let e = estate();
    let o = e.cfgs(&["set", "kv", "demo.engine.mode", "turbo"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(err(&o).contains("demo.engine.mode: `turbo` is not one of its values — allowed: tiny | enterprise"), "{}", err(&o));
    let o = e.cfgs(&["get", "key", "demo.nope"]);
    assert!(!o.status.success() && err(&o).contains("unknown key-value `demo.nope`"), "{}", err(&o));
    // a value no environment file can hold alike for every reader
    let o = e.cfgs(&["set", "kv", "demo.engine.account", "a$b"]);
    assert!(!o.status.success() && err(&o).contains("cannot stand in an environment file"), "{}", err(&o));
    assert!(!std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("AO_DEMO_ACCOUNT"));
}

#[test]
fn an_estate_with_accounts_asks_for_the_permission() {
    let e = estate();
    let users = e.data.join("ao/users.toml");
    std::fs::create_dir_all(users.parent().unwrap()).unwrap();
    usrl_lib::Auth::with_paths(users, e.home.join("config/roles.yaml")).register("anna", "correct-horse-1", &[], None).unwrap();
    let o = e.cfgs(&["set", "kv", "demo.engine.account", "anna"]);
    assert!(!o.status.success(), "{}", out(&o));
    assert!(err(&o).contains("log in (`aoex usrm login`) — this change needs the configure permission"), "{}", err(&o));
    let o = Command::new(env!("CARGO_BIN_EXE_aoex-cfgs"))
        .args(["set", "kv", "demo.engine.account", "anna"])
        .env("AO_HOME", &e.home)
        .env("AO_DATA", &e.data)
        .env("HOME", &e.user_home)
        .env("AO_SESSION", "not-a-session")
        .output()
        .unwrap();
    assert!(!o.status.success() && err(&o).contains("not logged in"), "{}", err(&o));
    assert!(!std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("AO_DEMO_ACCOUNT"));
}

#[test]
fn a_gui_daemon_switch_without_a_running_daemon_says_so() {
    let e = estate();
    let o = e.cfgs(&["set", "kv", "demo.engine.spawn", "true"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("no GUI daemon is recorded"), "{}", err(&o));
}

/// THE LAYERS ON THE COMMAND LINE: global (ao) → the running product →
/// the family's own → the account; a forced global over all; reset to
/// inherited; the source said by `get key <family> <key>`.
#[test]
fn global_and_family_configuration_on_the_command_line() {
    let e = estate();
    let ok = |args: &[&str]| {
        let o = e.cfgs(args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        out(&o)
    };
    // nothing stored: the default
    assert!(ok(&["get", "key", "ctnr", "demo.storage.archiver"]).starts_with("ctnr: demo.storage.archiver = tar-zstd   [default]"));
    // global writes go to family ao
    assert!(ok(&["set", "kv", "demo.storage.archiver", "tar"]).contains("global (family ao)"));
    assert!(e.data.join("ao/cfgs/layer.json").is_file());
    assert!(ok(&["get", "key", "ctnr", "demo.storage.archiver"]).starts_with("ctnr: demo.storage.archiver = tar   [global]"));
    // a product's value: the default it gives the substrates it runs
    ok(&["set", "kv", "demo.storage.archiver", "zip", "--family", "prot"]);
    let g = ok(&["get", "key", "ctnr", "demo.storage.archiver"]);
    assert!(g.starts_with("ctnr: demo.storage.archiver = tar   [global]") && g.contains("candidates  prot = zip"), "{g}");
    let g = ok(&["get", "key", "ctnr", "demo.storage.archiver", "--for", "prot"]);
    assert!(g.starts_with("ctnr: demo.storage.archiver = zip   [prot]"), "{g}");
    // the running family from the engine's AO_RUN_FAMILY
    let o = Command::new(env!("CARGO_BIN_EXE_aoex-cfgs")).args(["get", "key", "ctnr", "demo.storage.archiver"]).env("AO_HOME", &e.home).env("AO_DATA", &e.data).env("HOME", &e.user_home).env("AO_RUN_FAMILY", "prot").output().unwrap();
    assert!(out(&o).contains("= zip   [prot]"), "{}", out(&o));
    // THE SUBSTRATE'S OWN VALUE BEATS THE PRODUCT'S
    ok(&["set", "kv", "demo.storage.archiver", "tar-zstd", "--family", "ctnr"]);
    let g = ok(&["get", "key", "ctnr", "demo.storage.archiver", "--for", "prot"]);
    assert!(g.starts_with("ctnr: demo.storage.archiver = tar-zstd   [own]") && g.contains("reset to inherited (ctnr) → zip [prot]"), "{g}");
    // FORCED global over the substrate's own; a set below is refused
    assert!(ok(&["force", "key", "demo.storage.archiver"]).contains("forced — the global value tar"));
    assert!(ok(&["get", "key", "ctnr", "demo.storage.archiver", "--for", "prot"]).starts_with("ctnr: demo.storage.archiver = tar   [forced]"));
    let o = e.cfgs(&["set", "kv", "demo.storage.archiver", "zip", "--family", "ctnr"]);
    assert!(!o.status.success() && err(&o).contains("forced by global (family ao, the item)"), "{}", err(&o));
    ok(&["force", "key", "demo.storage.archiver", "--clear"]);
    // reset to inherited
    assert!(ok(&["reset", "key", "demo.storage.archiver", "--family", "ctnr"]).contains("now tar [global]"));
    // AN ACCOUNT on top of the family layers (the OS user in local mode)
    ok(&["set", "kv", "demo.tables.max-length", "60", "--family", "pkmg"]);
    ok(&["set", "kv", "demo.tables.max-length", "30"]);
    let g = ok(&["get", "key", "pkmg", "demo.tables.max-length"]);
    assert!(g.starts_with("pkmg: demo.tables.max-length = 30   [account]") && g.contains("reset to inherited (your account) → 60 [own]"), "{g}");
    assert!(cfgs_lib::stores::load_prefs(&e.data, "anna").contains_key("demo.tables.max-length"));
    // forced over the account, per GROUP
    ok(&["set", "kv", "demo.tables.max-length", "80", "--family", "ao"]);
    assert!(ok(&["force", "key", "tables"]).contains("group tables: forced"));
    assert!(ok(&["get", "key", "pkmg", "demo.tables.max-length"]).starts_with("pkmg: demo.tables.max-length = 80   [forced]"));
    let o = e.cfgs(&["set", "kv", "demo.tables.max-length", "31"]);
    assert!(!o.status.success() && err(&o).contains("its group tables"), "{}", err(&o));
    ok(&["force", "key", "tables", "--clear"]);
    assert!(ok(&["get", "key", "pkmg", "demo.tables.max-length"]).contains("= 30   [account]"));
    // reset a whole group at a layer
    assert!(ok(&["reset", "key", "--group", "tables", "--family", "pkmg"]).contains("1 key-value(s): demo.tables.max-length"));
    assert!(ok(&["reset", "key", "--group", "tables", "--family", "pkmg"]).contains("nothing to reset"));
    // a security setting has one value for the host: no family layer, no force
    assert!(err(&e.cfgs(&["set", "kv", "demo.engine.account", "tiny", "--family", "pkmg"])).contains("drop --family"));
    assert!(err(&e.cfgs(&["force", "key", "demo.engine.account"])).contains("not layered"));
    assert!(err(&e.cfgs(&["force", "key", "colours"])).contains("nor a group"));
}

/// `list` BY GROUP, in the vocabulary's order; `--group` one of them;
/// `--family F` the family's Configuration.
#[test]
fn the_listing_follows_the_groups() {
    let e = estate();
    let o = e.cfgs(&["list", "kvs", "demo"]);
    assert!(o.status.success(), "{}", err(&o));
    let l = out(&o);
    assert!(l.starts_with("the global Configuration (family ao)"), "{l}");
    let pos = |h: &str| l.find(h).unwrap_or_else(|| panic!("{h}: {l}"));
    assert!(pos("ENGINES") < pos("RUNS") && pos("RUNS") < pos("STORAGE") && pos("STORAGE") < pos("SECURITY") && pos("SECURITY") < pos("APPEARANCE") && pos("APPEARANCE") < pos("TABLES"), "{l}");
    let g = out(&e.cfgs(&["list", "kvs", "demo", "--group", "tables"]));
    assert!(g.contains("demo.tables.rule") && g.contains("account") && !g.contains("demo.engine.mode"), "{g}");
    assert!(err(&e.cfgs(&["list", "kvs", "--group", "colours"])).contains("--group colours: one of engines"));
    e.cfgs(&["set", "kv", "demo.look.firm", "AKA", "--family", "pkmg"]);
    let f = out(&e.cfgs(&["list", "kvs", "demo", "--family", "pkmg", "--group", "appearance"]));
    assert!(f.contains("the Configuration of pkmg") && f.contains("AKA   [own]"), "{f}");
    let f = out(&e.cfgs(&["list", "kvs", "demo", "--family", "ctnr", "--group", "appearance"]));
    assert!(f.contains("aomation   [default; in a run of pkmg=AKA]"), "{f}");
    let j: serde_json::Value = serde_json::from_slice(&e.cfgs(&["list", "kvs", "demo", "--family", "pkmg", "--json"]).stdout).unwrap();
    let firm = j["settings"].as_array().unwrap().iter().find(|r| r["key"] == "demo.look.firm").unwrap();
    assert_eq!((firm["source"].as_str(), firm["group"].as_str(), firm["scope"].as_str()), (Some("own"), Some("appearance"), Some("family")));
}

/// The setting cfgs.catalogue.root defaults to empty: an empty
/// AO_CFGS_CATALOGUE_ROOT (as an environment file may carry it) means the
/// installed catalogues, never a refused option.
#[test]
fn an_empty_catalogue_root_means_the_installed_catalogues() {
    let e = estate();
    let o = Command::new(env!("CARGO_BIN_EXE_aoex-cfgs"))
        .args(["get", "key", "demo.engine.account"])
        .env("AO_HOME", &e.home)
        .env("AO_DATA", &e.data)
        .env("HOME", &e.user_home)
        .env("AO_CFGS_CATALOGUE_ROOT", "")
        .env_remove("AO_SESSION")
        .env_remove("AO_SESSION_FILE")
        .env_remove("AO_DEMO_ACCOUNT")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("demo.engine.account = demo"), "{}", out(&o));
}

/// THE AUDIT (`aoex cfgs list changes`): set, reset and force are recorded with
/// the account, the layer and the values before and after, hash-chained;
/// an edited line is reported.
#[test]
fn every_change_is_in_the_audit_and_history_shows_it() {
    let e = estate();
    let ok = |args: &[&str]| {
        let o = e.cfgs(args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        out(&o)
    };
    ok(&["set", "kv", "demo.storage.archiver", "tar"]);
    ok(&["set", "kv", "demo.storage.archiver", "zip", "--family", "ctnr"]);
    ok(&["set", "kv", "demo.engine.account", "anna"]);
    ok(&["force", "key", "demo.storage.archiver"]);
    ok(&["reset", "key", "demo.storage.archiver", "--family", "ctnr"]);
    let h = ok(&["list", "changes"]);
    assert_eq!(h.lines().count(), 5, "{h}");
    assert!(h.contains("set") && h.contains("demo.storage.archiver") && h.contains("family ctnr") && h.contains("→ zip"), "{h}");
    assert!(h.contains("host") && h.contains("demo.engine.account"), "{h}");
    assert!(h.contains("force"), "{h}");
    let one = ok(&["list", "changes", "demo.engine.account"]);
    assert_eq!(one.lines().count(), 1, "{one}");
    let j: serde_json::Value = serde_json::from_str(&ok(&["list", "changes", "--json"])).unwrap();
    assert_eq!(j["chain"], "ok");
    let ch = &j["changes"][4];
    assert_eq!((ch["action"].as_str(), ch["layer"].as_str(), ch["family"].as_str()), (Some("reset"), Some("family"), Some("ctnr")));
    assert_eq!(ch["old"], "zip");
    assert_eq!(ch["account"], "anna");
    // an edited line breaks the chain
    let f = e.data.join("state/cfgs/audit.jsonl");
    let t = std::fs::read_to_string(&f).unwrap().replacen("\"tar\"", "\"tar-zstd\"", 1);
    std::fs::write(&f, t).unwrap();
    let o = e.cfgs(&["list", "changes"]);
    assert!(!o.status.success() && err(&o).contains("chain is broken"), "{}", err(&o));
}

/// STAGE 2 OF THE COMMAND NAMING: each command names its object — `key`
/// (it takes a key), `kv` (a key and a value), `kvs` (the keys with their
/// values). A released form is refused with its new command (exit 2) and
/// runs nothing; the other order (`key get`) is the command.
#[test]
fn the_released_forms_are_refused_and_the_other_order_is_the_command() {
    let e = estate();
    for (old, new) in [
        (&["get", "demo.engine.account"][..], "aoex cfgs get key demo.engine.account"),
        (&["get", "ctnr", "demo.storage.archiver"], "aoex cfgs get key ctnr demo.storage.archiver"),
        (&["set", "demo.engine.account", "anna"], "aoex cfgs set kv demo.engine.account anna"),
        (&["set", "--family", "pkmg", "demo.tables.max-length", "60"], "aoex cfgs set kv --family pkmg demo.tables.max-length 60"),
        (&["list", "demo"], "aoex cfgs list kvs demo"),
        (&["list"], "aoex cfgs list kvs"),
        (&["reset", "--group", "tables"], "aoex cfgs reset key --group tables"),
        (&["force", "tables", "--clear"], "aoex cfgs force key tables --clear"),
        (&["history", "demo.engine.account"], "aoex cfgs list changes demo.engine.account"),
        (&["history"], "aoex cfgs list changes"),
    ] {
        let o = e.cfgs(old);
        assert_eq!(o.status.code(), Some(2), "{old:?}: {}", err(&o));
        assert!(err(&o).contains(new) && err(&o).contains("renamed to"), "{old:?}: {}", err(&o));
    }
    assert_eq!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap(), "# the roots\nAO_HOME=/appl/ao\n", "a refused call wrote nothing");
    // the other order, and the object in its other number
    let o = e.cfgs(&["key", "get", "demo.engine.account"]);
    assert!(o.status.success() && out(&o).contains("demo.engine.account = demo"), "{}", err(&o));
    let o = e.cfgs(&["kvs", "list", "demo"]);
    assert!(o.status.success() && out(&o).contains("demo.engine.account"), "{}", err(&o));
    let o = e.cfgs(&["list", "kv", "demo"]);
    assert!(o.status.success() && out(&o).contains("demo.engine.account"), "{}", err(&o));
    assert!(e.cfgs(&["kv", "set", "demo.engine.account", "anna"]).status.success());
    assert!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("AO_DEMO_ACCOUNT=anna"));
    assert!(e.cfgs(&["keys", "reset", "demo.engine.account"]).status.success());
    let o = e.cfgs(&["changes", "list", "--json"]);
    assert!(o.status.success() && out(&o).contains("\"chain\""), "{}", err(&o));
    // the help of a verb is no released form
    assert!(e.cfgs(&["get", "--help"]).status.success());
}

/// THE DRY RUN of set, reset and force: every check made, the change said,
/// nothing written — no layer file, no env file line, no audit line.
#[test]
fn a_dry_run_says_the_change_and_writes_nothing() {
    let e = estate();
    let ok = |args: &[&str]| {
        let o = e.cfgs(args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        out(&o)
    };
    let said = ok(&["set", "kv", "demo.storage.archiver", "tar", "--dry-run"]);
    assert!(said.starts_with("DRY RUN — would change: demo.storage.archiver (not set) → tar   (global (family ao)"), "{said}");
    assert!(ok(&["set", "kv", "demo.engine.account", "anna", "--dry-run", "true"]).contains("demo.engine.account (unset) → anna"));
    assert!(ok(&["force", "key", "demo.storage.archiver", "--dry-run"]).contains("forced false → true"));
    assert!(ok(&["reset", "key", "--group", "tables", "--family", "pkmg", "--dry-run"]).contains("0 key-value(s) would be reset"));
    // a refusal is the real run's
    let o = e.cfgs(&["set", "kv", "demo.engine.mode", "turbo", "--dry-run"]);
    assert_eq!(o.status.code(), Some(1));
    // nothing written: no data, ao.env unchanged
    assert_eq!(std::fs::read_dir(&e.data).unwrap().count(), 0);
    assert_eq!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap(), "# the roots\nAO_HOME=/appl/ao\n");
    // a real value, then its dry reset: it stays
    ok(&["set", "kv", "demo.storage.archiver", "tar"]);
    let layer = std::fs::read_to_string(e.data.join("ao/cfgs/layer.json")).unwrap();
    assert!(ok(&["reset", "key", "demo.storage.archiver", "--dry-run"]).contains("demo.storage.archiver tar → (inherited)"));
    assert_eq!(std::fs::read_to_string(e.data.join("ao/cfgs/layer.json")).unwrap(), layer);
    assert!(ok(&["get", "key", "ctnr", "demo.storage.archiver"]).contains("= tar   [global]"));
}

// tests: migrate units
#[test]
fn migrate_units_converts_a_nodes_bare_sizes_with_the_former_reading() {
    let e = estate();
    std::fs::create_dir_all(e.home.join("config/bnch")).unwrap();
    std::fs::write(e.home.join("config/bnch/bench.env"), "AO_BNCH_BENCH_CEPHFS_SIZE=16G\n").unwrap();
    std::fs::create_dir_all(e.data.join("prot/policies/backup")).unwrap();
    std::fs::write(e.data.join("prot/policies/backup/backup.yaml"), "full-container-min-size: 2G\ncontainer-archiver-frame-size: 8MiB\n").unwrap();
    // the activation check fails and names the values
    let o = e.cfgs(&["migrate", "units", "--check"]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(out(&o).contains("bnch.bench.cephfs.size  16G → 16GiB") && err(&o).contains("2 size value(s) in 2 file(s) carry no unit"), "{}{}", out(&o), err(&o));
    // the dry run writes nothing
    assert!(e.cfgs(&["migrate", "units", "--dry-run"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/bnch/bench.env")).unwrap(), "AO_BNCH_BENCH_CEPHFS_SIZE=16G\n");
    // the conversion: the binary unit the value meant, an explicit one left alone, every change audited
    let o = e.cfgs(&["migrate", "units"]);
    assert!(o.status.success(), "{}", err(&o));
    assert_eq!(std::fs::read_to_string(e.home.join("config/bnch/bench.env")).unwrap(), "AO_BNCH_BENCH_CEPHFS_SIZE=16GiB\n");
    assert_eq!(std::fs::read_to_string(e.data.join("prot/policies/backup/backup.yaml")).unwrap(), "full-container-min-size: 2GiB\ncontainer-archiver-frame-size: 8MiB\n");
    let changes = out(&e.cfgs(&["list", "changes"]));
    assert_eq!(changes.matches("migrate-units").count(), 2, "{changes}");
    assert!(e.cfgs(&["migrate", "units", "--check"]).status.success(), "nothing left");
}

// tests: migrate units
/// THE INSTALLER'S RUN (ao-ao deploy/host/migrate-units.sh): an estate with
/// accounts refuses the conversion without a session; the install has none
/// and converts as the account that owns the installation — the audit says
/// so. A file that cannot be rewritten fails the run after the others were
/// converted, and the check still names what remains.
#[test]
fn migrate_units_as_the_installer_needs_no_session_and_names_what_it_could_not_convert() {
    let e = estate();
    let users = e.data.join("ao/users.toml");
    std::fs::create_dir_all(users.parent().unwrap()).unwrap();
    usrl_lib::Auth::with_paths(users, e.home.join("config/roles.yaml")).register("anna", "correct-horse-1", &[], None).unwrap();
    std::fs::create_dir_all(e.data.join("pkmg/policies/pack")).unwrap();
    std::fs::create_dir_all(e.data.join("prot/policies/backup")).unwrap();
    std::fs::write(e.data.join("pkmg/policies/pack/big.yaml"), "container-max-size: 2G\n").unwrap();
    std::fs::write(e.data.join("prot/policies/backup/backup.yaml"), "full-container-min-size: 4G\n").unwrap();
    // no session: refused, nothing written
    let o = e.cfgs(&["migrate", "units"]);
    assert!(!o.status.success() && err(&o).contains("log in (`aoex usrm login`)"), "{}", err(&o));
    assert_eq!(std::fs::read_to_string(e.data.join("pkmg/policies/pack/big.yaml")).unwrap(), "container-max-size: 2G\n");
    // the rewrite of prot's file has no place for its new copy: that file stays, the other is converted
    std::fs::create_dir(e.data.join("prot/policies/backup/backup.yaml.units-tmp")).unwrap();
    let o = e.cfgs(&["migrate", "units", "--installer"]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(out(&o).contains("converted 1 size value(s) in 1 file(s)"), "{}", out(&o));
    assert!(err(&o).contains("1 file(s) not converted") && err(&o).contains("backup.yaml"), "{}", err(&o));
    assert_eq!(std::fs::read_to_string(e.data.join("pkmg/policies/pack/big.yaml")).unwrap(), "container-max-size: 2GiB\n");
    assert_eq!(std::fs::read_to_string(e.data.join("prot/policies/backup/backup.yaml")).unwrap(), "full-container-min-size: 4G\n");
    let rows = cfgs_lib::audit::read(&e.data, None, None);
    assert_eq!(rows.iter().filter(|r| r.action == "migrate-units").count(), 1, "what was converted is audited");
    assert!(rows.iter().all(|r| r.account == "install:anna"), "{rows:?}");
    let o = e.cfgs(&["migrate", "units", "--check"]);
    assert!(o.status.code() == Some(1) && err(&o).contains("1 size value(s) in 1 file(s) carry no unit"), "{}", err(&o));
    // the place free again: the rest converts, a further run converts nothing
    std::fs::remove_dir(e.data.join("prot/policies/backup/backup.yaml.units-tmp")).unwrap();
    assert!(e.cfgs(&["migrate", "units", "--installer"]).status.success());
    assert!(out(&e.cfgs(&["migrate", "units", "--installer"])).contains("nothing to convert"));
    assert_eq!(cfgs_lib::audit::read(&e.data, None, None).iter().filter(|r| r.action == "migrate-units").count(), 2);
    assert!(e.cfgs(&["migrate", "units", "--check"]).status.success());
}

/// AN ENVIRONMENT SETTING HAS THE LAYERS OF EVERY OTHER: the host's line is
/// the global value, a family's own stands over it, `get key` names where a
/// value is from, a force refuses it, a group reset of the family takes it
/// out and leaves the host's line.
#[test]
fn a_family_has_its_own_value_of_an_environment_setting() {
    let e = estate();
    let ok = |a: &[&str]| {
        let o = e.cfgs(a);
        assert!(o.status.success(), "{a:?}: {}", err(&o));
        out(&o)
    };
    let before = ok(&["list", "kvs", "--json"]);
    assert!(ok(&["get", "key", "demo.engine.mode"]).contains("= tiny   [default]"));
    ok(&["set", "kv", "demo.engine.mode", "tiny"]);
    assert!(ok(&["get", "key", "ctnr", "demo.engine.mode"]).contains("= tiny   [host]"));
    assert!(ok(&["set", "kv", "demo.engine.mode", "enterprise", "--family", "pkmg", "--dry-run"]).contains("DRY RUN"));
    assert!(!e.data.join("pkmg/cfgs/env.json").exists());
    assert!(ok(&["set", "kv", "demo.engine.mode", "enterprise", "--family", "pkmg"]).contains("pkmg's own value"));
    assert_eq!(std::fs::read_to_string(e.home.join("config/demo.env")).unwrap(), "AO_DEMO_MODE=tiny\n", "the host's line stays");
    assert!(ok(&["get", "key", "pkmg", "demo.engine.mode"]).contains("= enterprise   [own]"));
    assert!(ok(&["get", "key", "demo.engine.mode"]).contains("= tiny   [host]"));
    assert!(ok(&["get", "key", "ctnr", "demo.engine.mode"]).contains("candidates  pkmg = enterprise"));
    assert!(ok(&["get", "key", "ctnr", "demo.engine.mode", "--for", "pkmg"]).contains("= enterprise   [pkmg]"));
    assert!(ok(&["list", "kvs", "--family", "pkmg"]).contains("demo.engine.mode"), "pkmg's view holds the value it has");
    let o = e.cfgs(&["set", "kv", "demo.engine.mode", "turbo", "--family", "pkmg"]);
    assert!(!o.status.success() && err(&o).contains("is not one of its values"), "{}", err(&o));
    let o = e.cfgs(&["set", "kv", "demo.engine.account", "anna", "--family", "pkmg"]);
    assert!(!o.status.success() && err(&o).contains("a security setting protects the whole host"), "{}", err(&o));
    assert!(ok(&["force", "key", "demo.engine.mode"]).contains("the global value tiny [global]"));
    assert!(ok(&["get", "key", "pkmg", "demo.engine.mode"]).contains("= tiny   [forced]"));
    let o = e.cfgs(&["set", "kv", "demo.engine.mode", "tiny", "--family", "ctnr"]);
    assert!(!o.status.success() && err(&o).contains("forced by global"), "{}", err(&o));
    ok(&["force", "key", "demo.engine.mode", "--clear"]);
    assert!(ok(&["reset", "key", "--group", "engines", "--family", "pkmg"]).contains("demo.engine.mode"));
    assert!(ok(&["get", "key", "pkmg", "demo.engine.mode"]).contains("= tiny   [host]"));
    let log = ok(&["list", "changes", "demo.engine.mode"]);
    assert!(log.contains("family pkmg"), "{log}");
    ok(&["reset", "key", "demo.engine.mode"]);
    assert_eq!(ok(&["list", "kvs", "--json"]), before, "as before the test");
}
