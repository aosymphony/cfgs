//! `aoex cfgs` against a scratch installation: the catalogues installed
//! under a temporary AO_HOME, the data root a temporary AO_DATA — never the
//! operator's.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const DEMO: &str = r##"
family: demo
sections:
  - { id: engine, title: the engine, help: "The demo engine's settings." }
  - { id: tables, title: tables, help: "How tables show." }
settings:
  - { key: demo.engine.account, section: engine, scope: estate, store: ao-env, env: AO_DEMO_ACCOUNT, label: service account, type: string, default: demo, help: "The account scheduled work runs as.", examples: [{value: anna, gives: "runs as anna"}], applies: [next-command, "restart:ao-demo.service"] }
  - { key: demo.engine.mode, section: engine, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_MODE, label: mode, type: enum, values: [{value: tiny, meaning: "capped"}, {value: enterprise, meaning: "no caps"}], default: tiny, help: "The engine's mode.", applies: [next-command] }
  - { key: demo.tables.rule, section: tables, scope: user, store: user-prefs, label: rule, type: enum, values: [{value: average, meaning: "the mean"}, {value: maximum, meaning: "the longest"}], default: average, help: "How a column is shortened.", gui: { key: ao_table_display, field: rule, as: json } }
"##;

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
    for f in ["fgui", "wfen", "pkmg"] {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(format!("ao-{f}/specs/configs/settings.yaml"));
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
    for word in ["SCOPES", "STORES", "WHO MAY CHANGE WHAT", "WHEN A CHANGE COUNTS"] {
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
    // a family, a section and a key in full
    let fam = out(&e.cfgs(&["help", "demo"]));
    assert!(fam.contains("The demo engine's settings.") && fam.contains("demo.tables.rule"), "{fam}");
    let sec = out(&e.cfgs(&["help", "demo.engine"]));
    assert!(sec.contains("demo.engine.mode") && !sec.contains("demo.tables.rule"), "{sec}");
    let key = out(&e.cfgs(&["help", "demo.engine.account"]));
    for part in ["The account scheduled work runs as.", "default   demo", "AO_DEMO_ACCOUNT=… in $AO_HOME/config/ao.env", "restart of ao-demo.service", "aoex cfgs set demo.engine.account anna", "now       demo"] {
        assert!(key.contains(part), "{part}: {key}");
    }
    // help reads, it never writes: nothing under AO_DATA
    assert_eq!(std::fs::read_dir(&e.data).unwrap().count(), 0);
}

#[test]
fn an_estate_setting_is_set_read_and_reset_in_its_file() {
    let e = estate();
    let o = e.cfgs(&["set", "demo.engine.account", "anna"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("restart ao-demo.service (cfgs never restarts a service)"), "{}", out(&o));
    let env = std::fs::read_to_string(e.home.join("config/ao.env")).unwrap();
    assert_eq!(env, "# the roots\nAO_HOME=/appl/ao\nAO_DEMO_ACCOUNT=anna\n");
    assert!(out(&e.cfgs(&["get", "demo.engine.account"])).contains("demo.engine.account = anna   [file]"));
    // its own file, made beside ao.env
    assert!(e.cfgs(&["set", "demo.engine.mode", "enterprise"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/demo.env")).unwrap(), "AO_DEMO_MODE=enterprise\n");
    let j: serde_json::Value = serde_json::from_slice(&e.cfgs(&["get", "demo.engine.mode", "--json"]).stdout).unwrap();
    assert_eq!(j["values"][0]["value"], "enterprise");
    // back to the default: the line goes, the comment stays
    assert!(e.cfgs(&["reset", "demo.engine.account"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap(), "# the roots\nAO_HOME=/appl/ao\n");
    let l = out(&e.cfgs(&["list", "demo", "--scope", "estate"]));
    assert!(l.contains("demo.engine.account") && l.contains("[default]") && l.contains("enterprise   [file]"), "{l}");
}

#[test]
fn a_bad_value_or_key_is_refused_by_name() {
    let e = estate();
    let o = e.cfgs(&["set", "demo.engine.mode", "turbo"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(err(&o).contains("demo.engine.mode: `turbo` is not one of its values — allowed: tiny | enterprise"), "{}", err(&o));
    let o = e.cfgs(&["get", "demo.nope"]);
    assert!(!o.status.success() && err(&o).contains("unknown setting `demo.nope`"), "{}", err(&o));
    // a value no environment file can hold alike for every reader
    let o = e.cfgs(&["set", "demo.engine.account", "a$b"]);
    assert!(!o.status.success() && err(&o).contains("cannot stand in an environment file"), "{}", err(&o));
    assert!(!std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("AO_DEMO_ACCOUNT"));
}

#[test]
fn an_estate_with_accounts_asks_for_the_permission() {
    let e = estate();
    let users = e.data.join("ao/users.toml");
    std::fs::create_dir_all(users.parent().unwrap()).unwrap();
    user_lib::Auth::with_paths(users, e.home.join("config/roles.yaml")).register("anna", "correct-horse-1", &[], None).unwrap();
    let o = e.cfgs(&["set", "demo.engine.account", "anna"]);
    assert!(!o.status.success(), "{}", out(&o));
    assert!(err(&o).contains("log in (`aoex user login`) — this change needs the configure permission"), "{}", err(&o));
    let o = Command::new(env!("CARGO_BIN_EXE_aoex-cfgs"))
        .args(["set", "demo.engine.account", "anna"])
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
fn a_gui_setting_without_a_running_daemon_says_so() {
    let e = estate();
    let o = e.cfgs(&["set", "demo.tables.rule", "maximum"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("no GUI daemon answers"), "{}", err(&o));
    // read without a daemon: the default (nothing stored for this account)
    assert!(out(&e.cfgs(&["get", "demo.tables.rule"])).contains("demo.tables.rule = average"));
}
