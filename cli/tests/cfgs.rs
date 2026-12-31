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
  - { key: demo.engine.spawn, group: runs, scope: instance, store: guip-settings, field: auto_spawn, label: auto-spawn, type: bool, default: false, help: "Spawn the engine." }
  - { key: demo.tables.rule, group: tables, scope: user, store: user-prefs, label: rule, type: enum, values: [{value: average, meaning: "the mean"}, {value: maximum, meaning: "the longest"}], default: average, help: "How a column is shortened.", gui: { key: ao_table_display, field: rule, as: json } }
  - { key: demo.tables.max-length, group: tables, scope: user, store: user-prefs, label: max, type: int, min: 1, max: 1000, default: 40, help: "The longest column.", gui: { key: ao_table_display, field: maxCh, as: json } }
  - { key: demo.look.firm, group: appearance, scope: instance, store: guip-config, field: firm, label: firm, type: string, default: aomation, help: "The firm's name." }
  - { key: demo.storage.archiver, group: storage, scope: instance, store: cfgs, label: archiver, type: enum, values: [{value: tar-zstd}, {value: tar}, {value: zip}], default: tar-zstd, help: "The container archiver." }
"##;

/// The closure the layers read: pkct is run by pkgm and prot.
const DEPS: &str = r#"
families:
- { family: ao, class: control, require-all: [ao, guip] }
- { family: pkct, class: substrate, require-all: [ao, pkct] }
- { family: pkgm, class: substrate, require-all: [ao, pkct, pkgm] }
- { family: prot, class: product, require-all: [ao, pkct, pkgm, prot] }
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
    // the fleet above this checkout's side of the layout (op/, cl/, internal/)
    let fleet = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    for f in ["guip", "wfen", "pkgm"] {
        let src = ["op", "cl", "internal", "in"].iter().map(|s| fleet.join(s).join(f)).find(|d| d.is_dir()).unwrap_or_else(|| fleet.join(f)).join("specs/configs/settings.yaml");
        if let Ok(b) = std::fs::read_to_string(src) {
            put(f, &b);
        }
    }
    Estate { _t: t, home, data, user_home }
}

impl Estate {
    fn cfgs(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// The call, ready to run (a test adds its own variables).
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_aoex-cfgs"));
        c.args(args)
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
            .env_remove("AO_RUN_SUITE")
            .env("AO_FORMER_AS_OF", "1.1.70") // the release before the refusal: an old form still runs, with its warning
            .env_remove("AO_FORMER_QUIET")
            .env("USER", "anna");
        c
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
    for part in ["The account scheduled work runs as.", "default   demo", "group     security", "scope     host", "layers    one value — not inherited", "AO_DEMO_ACCOUNT=… in $AO_HOME/config/ao.env", "restart of ao-demo.service", "aoex cfgs set key --key demo.engine.account --value anna", "now       demo"] {
        assert!(key.contains(part), "{part}: {key}");
    }
    // help reads, it never writes: nothing under AO_DATA
    assert_eq!(written(&e.data), Vec::<std::path::PathBuf>::new());
}

#[test]
fn an_estate_setting_is_set_read_and_reset_in_its_file() {
    let e = estate();
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("restart ao-demo.service (cfgs never restarts a service)"), "{}", out(&o));
    let env = std::fs::read_to_string(e.home.join("config/ao.env")).unwrap();
    assert_eq!(env, "# the roots\nAO_HOME=/appl/ao\nAO_DEMO_ACCOUNT=anna\n");
    assert!(out(&e.cfgs(&["get", "key", "--key", "demo.engine.account"])).contains("demo.engine.account = anna   [host]"));
    // its own file, made beside ao.env
    assert!(e.cfgs(&["set", "key", "--key", "demo.engine.mode", "--value", "enterprise"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/demo.env")).unwrap(), "AO_DEMO_MODE=enterprise\n");
    let j: serde_json::Value = serde_json::from_slice(&e.cfgs(&["get", "key", "--key", "demo.engine.mode", "--output", "json"]).stdout).unwrap();
    assert_eq!(j["values"][0]["value"], "enterprise");
    // back to the default: the line goes, the comment stays
    assert!(e.cfgs(&["reset", "key", "--key", "demo.engine.account"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap(), "# the roots\nAO_HOME=/appl/ao\n");
    let l = out(&e.cfgs(&["list", "keys", "--catalogue-family", "demo", "--scope", "estate"]));
    assert!(l.contains("demo.engine.account") && l.contains("[default]") && l.contains("enterprise   [host]"), "{l}");
}

#[test]
fn a_bad_value_or_key_is_refused_by_name() {
    let e = estate();
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.mode", "--value", "turbo"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(err(&o).contains("demo.engine.mode: `turbo` is not one of its values — allowed: tiny | enterprise"), "{}", err(&o));
    let o = e.cfgs(&["get", "key", "--key", "demo.nope"]);
    assert!(!o.status.success() && err(&o).contains("unknown key-value `demo.nope`"), "{}", err(&o));
    // a value no environment file can hold alike for every reader
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.account", "--value", "a$b"]);
    assert!(!o.status.success() && err(&o).contains("cannot stand in an environment file"), "{}", err(&o));
    assert!(!std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("AO_DEMO_ACCOUNT"));
}

#[test]
fn an_estate_with_accounts_asks_for_the_permission() {
    let e = estate();
    let users = e.data.join("ao/users.toml");
    std::fs::create_dir_all(users.parent().unwrap()).unwrap();
    usrl_lib::Auth::with_paths(users, e.home.join("config/roles.yaml")).register("anna", "correct-horse-1", &[], None).unwrap();
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]);
    assert!(!o.status.success(), "{}", out(&o));
    assert!(err(&o).contains("log in (`aoex usrm login`) — this change needs the configure permission"), "{}", err(&o));
    let o = Command::new(env!("CARGO_BIN_EXE_aoex-cfgs"))
        .args(["set", "key", "--key", "demo.engine.account", "--value", "anna"])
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
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.spawn", "--value", "true"]);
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
    assert!(ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver"]).starts_with("pkct: demo.storage.archiver = tar-zstd   [default]"));
    // global writes go to family ao
    assert!(ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]).contains("global (family ao)"));
    assert!(e.data.join("ao/cfgs/layer.json").is_file());
    assert!(ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver"]).starts_with("pkct: demo.storage.archiver = tar   [global]"));
    // a product's value: the default it gives the substrates it runs
    ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "prot"]);
    let g = ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver"]);
    assert!(g.starts_with("pkct: demo.storage.archiver = tar   [global]") && g.contains("candidates  prot = zip"), "{g}");
    let g = ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver", "--for", "prot"]);
    assert!(g.starts_with("pkct: demo.storage.archiver = zip   [prot]"), "{g}");
    // THE SUITE the call was started through: named as the layer that won, with a value it may not give said
    std::fs::write(e.home.join("ao/REPOS.toml"), "[repo.ictm]\noffering = \"suite\"\n").unwrap();
    std::fs::create_dir_all(e.home.join("ictm")).unwrap();
    std::fs::create_dir_all(e.data.join("ictm/cfgs")).unwrap();
    std::fs::write(e.data.join("ictm/cfgs/layer.json"), r#"{"values": {"demo.storage.archiver": "zip"}}"#).unwrap();
    let g = ok(&["get", "key", "--family", "wfen", "--key", "demo.storage.archiver", "--suite", "ictm"]);
    assert!(g.starts_with("wfen: demo.storage.archiver = zip   [suite ictm]") && g.contains("  suite ictm  zip   (the suite the command is started through)"), "{g}");
    let l = out(&e.command(&["list", "keys", "--family", "wfen"]).env("AO_RUN_SUITE", "ictm").output().unwrap());
    assert!(l.contains("[suite ictm"), "{l}");
    let o = e.command(&["get", "key", "--family", "wfen", "--key", "demo.storage.archiver"]).env("AO_RUN_SUITE", "nope").output().unwrap();
    assert!(o.status.success() && out(&o).contains("[global]") && err(&o).contains("warning: AO_RUN_SUITE=\"nope\" is ignored: not a suite"), "{}{}", out(&o), err(&o));
    std::fs::remove_file(e.data.join("ictm/cfgs/layer.json")).unwrap();
    // the running family from the engine's AO_RUN_FAMILY
    let o = Command::new(env!("CARGO_BIN_EXE_aoex-cfgs")).args(["get", "key", "--family", "pkct", "--key", "demo.storage.archiver"]).env("AO_HOME", &e.home).env("AO_DATA", &e.data).env("HOME", &e.user_home).env("AO_RUN_FAMILY", "prot").output().unwrap();
    assert!(out(&o).contains("= zip   [prot]"), "{}", out(&o));
    // THE SUBSTRATE'S OWN VALUE BEATS THE PRODUCT'S
    ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar-zstd", "--family", "pkct"]);
    let g = ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver", "--for", "prot"]);
    assert!(g.starts_with("pkct: demo.storage.archiver = tar-zstd   [own]") && g.contains("reset to inherited (pkct) → zip [prot]"), "{g}");
    // FORCED global over the substrate's own; a set below is refused
    assert!(ok(&["force", "key", "--key", "demo.storage.archiver"]).contains("forced — the global value tar"));
    assert!(ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver", "--for", "prot"]).starts_with("pkct: demo.storage.archiver = tar   [forced]"));
    let o = e.cfgs(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]);
    assert!(!o.status.success() && err(&o).contains("forced by global (family ao, the item)"), "{}", err(&o));
    ok(&["force", "key", "--key", "demo.storage.archiver", "--clear", "true"]);
    // reset to inherited
    assert!(ok(&["reset", "key", "--key", "demo.storage.archiver", "--family", "pkct"]).contains("now tar [global]"));
    // AN ACCOUNT on top of the family layers (the OS user in local mode)
    ok(&["set", "key", "--key", "demo.tables.max-length", "--value", "60", "--family", "pkgm"]);
    ok(&["set", "key", "--key", "demo.tables.max-length", "--value", "30"]);
    let g = ok(&["get", "key", "--family", "pkgm", "--key", "demo.tables.max-length"]);
    assert!(g.starts_with("pkgm: demo.tables.max-length = 30   [account]") && g.contains("reset to inherited (your account) → 60 [own]"), "{g}");
    assert!(cfgs_lib::stores::load_prefs(&e.data, "anna").contains_key("demo.tables.max-length"));
    // forced over the account, per GROUP
    ok(&["set", "key", "--key", "demo.tables.max-length", "--value", "80", "--family", "ao"]);
    assert!(ok(&["force", "key", "--group", "tables"]).contains("group tables: forced"));
    assert!(ok(&["get", "key", "--family", "pkgm", "--key", "demo.tables.max-length"]).starts_with("pkgm: demo.tables.max-length = 80   [forced]"));
    let o = e.cfgs(&["set", "key", "--key", "demo.tables.max-length", "--value", "31"]);
    assert!(!o.status.success() && err(&o).contains("its group tables"), "{}", err(&o));
    ok(&["force", "key", "--group", "tables", "--clear", "true"]);
    assert!(ok(&["get", "key", "--family", "pkgm", "--key", "demo.tables.max-length"]).contains("= 30   [account]"));
    // reset a whole group at a layer
    assert!(ok(&["reset", "key", "--group", "tables", "--family", "pkgm"]).contains("1 key-value(s): demo.tables.max-length"));
    assert!(ok(&["reset", "key", "--group", "tables", "--family", "pkgm"]).contains("nothing to reset"));
    // a security setting has one value for the host: no family layer, no force
    assert!(err(&e.cfgs(&["set", "key", "--key", "demo.engine.account", "--value", "tiny", "--family", "pkgm"])).contains("drop --family"));
    assert!(err(&e.cfgs(&["force", "key", "--key", "demo.engine.account"])).contains("not layered"));
    assert!(err(&e.cfgs(&["force", "key", "--group", "colours"])).contains("nor a group"));
}

/// A NAMED ACCOUNT'S OWN VALUE (`--account A`, the Configuration table's
/// `accounts` column): set, read and reset for any account of a per-account
/// key-value; it holds in every family; never with --family, never for a
/// key-value that has one value for all accounts; another account's needs
/// `configure` on ao on an estate with accounts.
#[test]
fn a_named_accounts_own_value_on_the_command_line() {
    let e = estate();
    let ok = |args: &[&str]| {
        let o = e.cfgs(args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        out(&o)
    };
    let k = "demo.tables.max-length";
    ok(&["set", "key", "--key", k, "--value", "60", "--family", "pkgm"]);
    // a list of accounts: one call per account
    for a in ["bob", "carl"] {
        assert!(ok(&["set", "key", "--key", k, "--value", "30", "--account", a]).contains(&format!("{k} = 30   (account {a} — over the family values, in every family)")));
    }
    assert_eq!(cfgs_lib::stores::load_prefs(&e.data, "bob").get(k), Some(&serde_json::json!(30)));
    // the caller's own account (anna) holds none: the family's value
    assert!(ok(&["get", "key", "--key", k, "--family", "pkgm"]).starts_with(&format!("pkgm: {k} = 60   [own]")));
    let g = ok(&["get", "key", "--key", k, "--family", "pkgm", "--account", "bob"]);
    assert!(g.starts_with(&format!("pkgm: {k} = 30   [account]")) && g.contains("reset to inherited (account bob) → 60 [own]"), "{g}");
    // in every family
    assert!(ok(&["get", "key", "--key", k, "--family", "pkct", "--account", "carl"]).contains("= 30   [account]"));
    // who holds a value of its own
    let j: serde_json::Value = serde_json::from_str(&ok(&["get", "key", "--key", k, "--output", "json"])).unwrap();
    assert_eq!(j["families_own"], serde_json::json!([{"family": "pkgm", "value": 60}]), "{j}");
    assert_eq!(j["accounts_own"], serde_json::json!([{"account": "bob", "value": 30}, {"account": "carl", "value": 30}]), "{j}");
    // a dry run writes nothing
    assert!(ok(&["set", "key", "--key", k, "--value", "31", "--account", "bob", "--dry-run", "true"]).contains("30 → 31   (account bob"));
    assert_eq!(cfgs_lib::stores::load_prefs(&e.data, "bob").get(k), Some(&serde_json::json!(30)));
    // reset: all accounts but carl take the family's value again
    assert!(ok(&["reset", "key", "--key", k, "--account", "bob"]).contains("reset to inherited at account bob"));
    assert!(!cfgs_lib::stores::load_prefs(&e.data, "bob").contains_key(k));
    assert!(cfgs_lib::stores::load_prefs(&e.data, "carl").contains_key(k));
    // an empty --account (a card's) is the command without it
    assert!(ok(&["get", "key", "--key", k, "--family", "pkgm", "--account", ""]).contains("= 60   [own]"));
    // the audit names the account
    assert!(ok(&["list", "changes", "--key", k]).contains("account:bob") || ok(&["list", "changes", "--key", k]).contains("bob"));
    // refusals
    let no = |args: &[&str], why: &str| {
        let o = e.cfgs(args);
        assert!(!o.status.success() && err(&o).contains(why), "{args:?}: {} {}", out(&o), err(&o));
    };
    no(&["set", "key", "--key", k, "--value", "30", "--account", "bob", "--family", "pkgm"], "drop --family");
    no(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--account", "bob"], "not a per-account key-value");
    no(&["set", "key", "--key", k, "--value", "30", "--account", "../x"], "cannot name a preferences file");
    no(&["set", "key", "--key", k, "--value", "many", "--account", "bob"], k);
    no(&["reset", "key", "--group", "tables", "--account", "bob"], "one key-value at a time");
    // an estate with accounts: another account's value needs the permission
    let users = e.data.join("ao/users.toml");
    usrl_lib::Auth::with_paths(users, e.home.join("config/roles.yaml")).register("anna", "correct-horse-1", &[], None).unwrap();
    no(&["set", "key", "--key", k, "--value", "30", "--account", "bob"], "the value of another account (bob)");
    assert!(!cfgs_lib::stores::load_prefs(&e.data, "bob").contains_key(k));
}

/// A session for `name` (password, then the authenticator code).
fn session(a: &usrl_lib::Auth, name: &str, password: &str, secret: &str) -> String {
    let alpha = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let (mut buf, mut bits, mut key) = (0u64, 0u32, Vec::new());
    for c in secret.trim_end_matches('=').bytes() {
        buf = (buf << 5) | alpha.iter().position(|x| *x == c.to_ascii_uppercase()).unwrap() as u64;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            key.push((buf >> bits) as u8);
        }
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let ch = a.login(name, password).unwrap();
    a.mfa(&ch, &usrl_lib::totp_at(&key, now / 30)).unwrap().0
}

/// `--account A` NAMES AN ACCOUNT THAT EXISTS (an estate with accounts,
/// another account than one's own): usrm is asked — here a stand-in
/// `aoex-usrm` that answers `list local-accounts --output json` — and an
/// account it does not list is refused by set, reset and get; so is the
/// call when usrm gives no answer or is not installed. One's own account
/// is not asked about. Nothing is written for a refused name.
#[test]
fn a_named_account_that_does_not_exist_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let e = estate();
    let k = "demo.tables.max-length";
    let users = e.data.join("ao/users.toml");
    std::fs::create_dir_all(users.parent().unwrap()).unwrap();
    let auth = usrl_lib::Auth::with_paths(users, e.home.join("config/roles.yaml"));
    let (secret, _) = auth.register("anna", "correct-horse-1", &[], None).unwrap();
    let tok = session(&auth, "anna", "correct-horse-1", &secret);
    // the stand-in: its arguments kept, its answer and exit code from files
    let bin = e.home.join("standin");
    std::fs::create_dir_all(&bin).unwrap();
    let usrm = bin.join("aoex-usrm");
    std::fs::write(&usrm, "#!/bin/sh\nd=$(dirname \"$0\")\necho \"$*\" >> \"$d/asked\"\nif [ -f \"$d/refuse\" ]; then cat \"$d/refuse\" >&2; exit 1; fi\ncat \"$d/answer\"\n").unwrap();
    std::fs::set_permissions(&usrm, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(bin.join("answer"), r#"[{"name": "anna", "roles": ["admin"]}, {"name": "bob", "roles": []}]"#).unwrap();
    // the binary under test in a folder of its own: usrm is also looked for
    // beside the running binary, and a shared build folder holds an
    // `aoex-usrm` there — "not installed here" would never be seen
    let alone = e.home.join("alone");
    std::fs::create_dir_all(&alone).unwrap();
    let exe = alone.join("aoex-cfgs");
    if std::fs::hard_link(env!("CARGO_BIN_EXE_aoex-cfgs"), &exe).is_err() {
        std::fs::copy(env!("CARGO_BIN_EXE_aoex-cfgs"), &exe).unwrap();
    }
    let run = |args: &[&str]| {
        let from = e.command(args);
        let mut c = Command::new(&exe);
        c.args(from.get_args());
        for (k, v) in from.get_envs() {
            match v {
                Some(v) => c.env(k, v),
                None => c.env_remove(k),
            };
        }
        c.env("AO_SESSION", &tok).env("AO_PLUGIN_DIR", &bin).env("PATH", "/usr/bin:/bin").output().unwrap()
    };
    let ok = |args: &[&str]| {
        let o = run(args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        out(&o)
    };
    let no = |args: &[&str], why: &str| {
        let o = run(args);
        assert!(!o.status.success() && err(&o).contains(why), "{args:?}: {} {}", out(&o), err(&o));
    };
    let asked = || std::fs::read_to_string(bin.join("asked")).unwrap_or_default();
    // an account usrm lists: written, read, reset — asked in the released form
    assert!(ok(&["set", "key", "--key", k, "--value", "30", "--account", "bob"]).contains("(account bob"));
    assert_eq!(asked(), "list local-accounts --output json\n");
    assert!(ok(&["get", "key", "--key", k, "--family", "pkgm", "--account", "bob"]).contains("= 30   [account]"));
    // one it does not list: refused by name, by all three, a dry run too
    let ghost = "--account carl: no such account (`aoex usrm list local-accounts` names the estate's accounts) — nothing is read or written";
    no(&["set", "key", "--key", k, "--value", "31", "--account", "carl"], &format!("{k}: {ghost}"));
    no(&["set", "key", "--key", k, "--value", "31", "--account", "carl", "--dry-run", "true"], ghost);
    no(&["reset", "key", "--key", k, "--account", "carl"], ghost);
    no(&["get", "key", "--key", k, "--family", "pkgm", "--account", "carl"], ghost);
    assert!(!cfgs_lib::stores::load_prefs(&e.data, "carl").contains_key(k));
    // one's own account: the session proves it, usrm is not asked
    let before = asked();
    assert!(ok(&["set", "key", "--key", k, "--value", "32", "--account", "anna"]).contains("(account anna"));
    assert_eq!(asked(), before);
    // usrm refuses the question, answers something else, or is not there: no value for an unchecked name
    std::fs::write(bin.join("refuse"), "\naoex usrm: this needs the admin-users permission\n").unwrap();
    no(&["set", "key", "--key", k, "--value", "33", "--account", "bob"], "--account bob: usrm could not be asked whether the account exists (aoex usrm: this needs the admin-users permission) — nothing is read or written");
    std::fs::remove_file(bin.join("refuse")).unwrap();
    std::fs::write(bin.join("answer"), "no accounts — an open estate").unwrap();
    no(&["reset", "key", "--key", k, "--account", "bob"], "its answer is not the list of accounts");
    std::fs::remove_file(&usrm).unwrap();
    no(&["get", "key", "--key", k, "--account", "bob"], "aoex-usrm is not installed here");
    assert_eq!(cfgs_lib::stores::load_prefs(&e.data, "bob").get(k), Some(&serde_json::json!(30)));
}

/// `list` BY GROUP, in the vocabulary's order; `--group` one of them;
/// `--family F` the family's Configuration.
#[test]
fn the_listing_follows_the_groups() {
    let e = estate();
    let o = e.cfgs(&["list", "keys", "--catalogue-family", "demo"]);
    assert!(o.status.success(), "{}", err(&o));
    let l = out(&o);
    assert!(l.starts_with("the global Configuration (family ao)"), "{l}");
    let pos = |h: &str| l.find(h).unwrap_or_else(|| panic!("{h}: {l}"));
    assert!(pos("ENGINES") < pos("RUNS") && pos("RUNS") < pos("STORAGE") && pos("STORAGE") < pos("SECURITY") && pos("SECURITY") < pos("APPEARANCE") && pos("APPEARANCE") < pos("TABLES"), "{l}");
    let g = out(&e.cfgs(&["list", "keys", "--catalogue-family", "demo", "--group", "tables"]));
    assert!(g.contains("demo.tables.rule") && g.contains("account") && !g.contains("demo.engine.mode"), "{g}");
    assert!(err(&e.cfgs(&["list", "keys", "--group", "colours"])).contains("--group colours: one of engines"));
    e.cfgs(&["set", "key", "--key", "demo.look.firm", "--value", "AKA", "--family", "pkgm"]);
    let f = out(&e.cfgs(&["list", "keys", "--catalogue-family", "demo", "--family", "pkgm", "--group", "appearance"]));
    assert!(f.contains("the Configuration of pkgm") && f.contains("AKA   [own]"), "{f}");
    let f = out(&e.cfgs(&["list", "keys", "--catalogue-family", "demo", "--family", "pkct", "--group", "appearance"]));
    assert!(f.contains("aomation   [default; in a run of pkgm=AKA]"), "{f}");
    let j: serde_json::Value = serde_json::from_slice(&e.cfgs(&["list", "keys", "--catalogue-family", "demo", "--family", "pkgm", "--output", "json"]).stdout).unwrap();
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
        .args(["get", "key", "--key", "demo.engine.account"])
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
    ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]);
    ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]);
    ok(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]);
    ok(&["force", "key", "--key", "demo.storage.archiver"]);
    ok(&["reset", "key", "--key", "demo.storage.archiver", "--family", "pkct"]);
    let h = ok(&["list", "changes"]);
    assert_eq!(h.lines().count(), 5, "{h}");
    assert!(h.contains("set") && h.contains("demo.storage.archiver") && h.contains("family pkct") && h.contains("→ zip"), "{h}");
    assert!(h.contains("host") && h.contains("demo.engine.account"), "{h}");
    assert!(h.contains("force"), "{h}");
    let one = ok(&["list", "changes", "--key", "demo.engine.account"]);
    assert_eq!(one.lines().count(), 1, "{one}");
    let j: serde_json::Value = serde_json::from_str(&ok(&["list", "changes", "--output", "json"])).unwrap();
    assert_eq!(j["chain"], "ok");
    let ch = &j["changes"][4];
    assert_eq!((ch["action"].as_str(), ch["layer"].as_str(), ch["family"].as_str()), (Some("reset"), Some("family"), Some("pkct")));
    assert_eq!(ch["old"], "zip");
    assert_eq!(ch["account"], "anna");
    // an edited line breaks the chain
    let f = e.data.join("state/cfgs/audit.jsonl");
    let t = std::fs::read_to_string(&f).unwrap().replacen("\"tar\"", "\"tar-zstd\"", 1);
    std::fs::write(&f, t).unwrap();
    let o = e.cfgs(&["list", "changes"]);
    assert!(!o.status.success() && err(&o).contains("chain is broken"), "{}", err(&o));
}

/// EACH COMMAND NAMES ITS OBJECT, the key. A released form without the
/// object is refused with its new command (exit 2) and runs nothing; the
/// other order (`key get`) is the command.
#[test]
fn the_released_forms_are_refused_and_the_other_order_is_the_command() {
    let e = estate();
    for (old, new) in [
        (&["get", "demo.engine.account"][..], "get key"),
        (&["get", "pkct", "demo.storage.archiver"], "get key"),
        (&["set", "demo.engine.account", "anna"], "set key"),
        (&["set", "--family", "pkgm", "demo.tables.max-length", "60"], "set key"),
        (&["list", "demo"], "list keys"),
        (&["list"], "list keys"),
        (&["reset", "--group", "tables"], "reset key"),
        (&["force", "tables", "--clear"], "force key"),
        (&["history", "demo.engine.account"], "list changes"),
        (&["history"], "list changes"),
    ] {
        let o = e.cfgs(old);
        assert_eq!(o.status.code(), Some(2), "{old:?}: {}", err(&o));
        assert!(err(&o).contains(&format!("renamed to `{new}` — `aoex cfgs {new} --help`")), "{old:?}: {}", err(&o));
    }
    assert_eq!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap(), "# the roots\nAO_HOME=/appl/ao\n", "a refused call wrote nothing");
    // the other order, and the object in its other number
    let o = e.cfgs(&["key", "get", "--key", "demo.engine.account"]);
    assert!(o.status.success() && out(&o).contains("demo.engine.account = demo") && err(&o).is_empty(), "{}", err(&o));
    let o = e.cfgs(&["keys", "list", "--catalogue-family", "demo"]);
    assert!(o.status.success() && out(&o).contains("demo.engine.account"), "{}", err(&o));
    let o = e.cfgs(&["list", "key", "--catalogue-family", "demo"]);
    assert!(o.status.success() && out(&o).contains("demo.engine.account"), "{}", err(&o));
    assert!(e.cfgs(&["key", "set", "--key", "demo.engine.account", "--value", "anna"]).status.success());
    assert!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("AO_DEMO_ACCOUNT=anna"));
    assert!(e.cfgs(&["keys", "reset", "--key", "demo.engine.account"]).status.success());
    let o = e.cfgs(&["changes", "list", "--output", "json"]);
    assert!(o.status.success() && out(&o).contains("\"chain\""), "{}", err(&o));
    // the help of a verb is no released form
    assert!(e.cfgs(&["get", "--help"]).status.success());
}

/// THE FORMER FORMS (specs/run/cli/former.yaml) still run, each named in a
/// warning that says the new form: the object words `kv` and `kvs`, the
/// key, value, family, catalogue and group as bare words, a boolean without
/// its value. `--json` stays, silent. From the release the table names
/// they are refused (exit 2).
#[test]
fn the_former_forms_run_with_a_warning_until_their_release() {
    let e = estate();
    let old = "is an old form";
    let until = "(the old one is refused from v1.1.71)";
    // a renamed command and its positional objects
    let o = e.cfgs(&["set", "kv", "demo.engine.account", "anna"]);
    assert!(o.status.success(), "{}", err(&o));
    // former-form: keep
    assert!(err(&o).contains(&format!("warning: aoex cfgs set kv {old} — write aoex cfgs set key {until}")), "{}", err(&o));
    // former-form: keep
    assert!(err(&o).contains(&format!("warning: aoex cfgs set key <key> <value> {old} — write aoex cfgs set key --key <key> --value <value> {until}")), "{}", err(&o));
    assert!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("AO_DEMO_ACCOUNT=anna"));
    // in the other order, the object in its other number
    let o = e.cfgs(&["kv", "set", "demo.engine.account", "bob"]);
    // former-form: keep
    assert!(o.status.success() && err(&o).contains("aoex cfgs set kv is an old form"), "{}", err(&o));
    for call in [&["list", "kvs", "demo"][..], &["kvs", "list", "demo"], &["list", "kv", "demo"]] {
        let o = e.cfgs(call);
        assert!(o.status.success() && out(&o).contains("demo.engine.account"), "{call:?}: {}", err(&o));
        assert!(err(&o).contains("write aoex cfgs list keys ") && err(&o).contains("write aoex cfgs list keys --catalogue-family <catalogue-family>"), "{call:?}: {}", err(&o));
    }
    // a positional key; the family before it
    let o = e.cfgs(&["get", "key", "demo.engine.account"]);
    assert!(o.status.success() && out(&o).contains("demo.engine.account = bob"), "{}", err(&o));
    // former-form: keep
    assert_eq!(err(&o).lines().filter(|l| l.contains(old)).collect::<Vec<_>>(), [format!("warning: aoex cfgs get key <key> {old} — write aoex cfgs get key --key <key> {until}")]);
    let o = e.cfgs(&["get", "key", "pkct", "demo.storage.archiver"]);
    assert!(o.status.success() && out(&o).starts_with("pkct: demo.storage.archiver"), "{}", err(&o));
    assert!(err(&o).contains("write aoex cfgs get key --family <family> --key <key>"), "{}", err(&o));
    let o = e.cfgs(&["reset", "key", "demo.engine.account"]);
    assert!(o.status.success() && err(&o).contains("write aoex cfgs reset key --key <key>"), "{}", err(&o));
    let o = e.cfgs(&["list", "changes", "demo.engine.account"]);
    assert!(o.status.success() && err(&o).contains("write aoex cfgs list changes --key <key>"), "{}", err(&o));
    // a boolean without its value; the bare word of force key was a key or a group
    let o = e.cfgs(&["force", "key", "tables", "--dry-run"]);
    assert!(o.status.success() && out(&o).contains("tables: forced false → true"), "{}{}", out(&o), err(&o));
    assert!(err(&o).contains(&format!("warning: --dry-run without a value {old} — write --dry-run true {until}")), "{}", err(&o));
    assert!(e.cfgs(&["force", "key", "--group", "tables"]).status.success());
    let o = e.cfgs(&["force", "key", "tables", "--clear"]);
    assert!(o.status.success() && err(&o).contains(&format!("warning: --clear without a value {old} — write --clear true {until}")), "{}", err(&o));
    // --json in its present form: silent
    let o = e.cfgs(&["get", "key", "--key", "demo.engine.account", "--output", "json"]);
    assert!(o.status.success() && err(&o).is_empty(), "{}", err(&o));
    assert!(serde_json::from_slice::<serde_json::Value>(&o.stdout).is_ok());
    // the new form: silent
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.account", "--value", "carl", "--dry-run", "true"]);
    assert!(o.status.success() && err(&o).is_empty(), "{}", err(&o));
    // AN INTERNAL CALL (the caller sets AO_FORMER_QUIET on the child): the old form runs, no warning
    let o = e.command(&["set", "kv", "demo.engine.account", "erin", "--dry-run"]).env("AO_FORMER_QUIET", "1").output().unwrap();
    assert!(o.status.success() && err(&o).is_empty(), "{}", err(&o));
    let o = e.command(&["set", "kv", "demo.engine.account", "erin"]).env("AO_FORMER_QUIET", "1").env("AO_FORMER_AS_OF", "1.1.71").output().unwrap();
    assert!(o.status.code() == Some(2) && err(&o).contains("refused since v1.1.71"), "the refusal stays loud: {}", err(&o));
    // FROM THE RELEASE THE TABLE NAMES: refused, the message names the new form; nothing runs
    let at = |args: &[&str]| e.command(args).env("AO_FORMER_AS_OF", "1.1.71").output().unwrap();
    let o = at(&["set", "kv", "demo.engine.account", "dora"]);
    assert_eq!(o.status.code(), Some(2), "{}", err(&o));
    // former-form: keep
    assert_eq!(err(&o).trim(), "error: aoex cfgs set kv is an old form, refused since v1.1.71 — write aoex cfgs set key");
    let o = at(&["get", "key", "demo.engine.account"]);
    assert!(o.status.code() == Some(2) && err(&o).contains("refused since v1.1.71 — write aoex cfgs get key --key <key>"), "{}", err(&o));
    let o = at(&["force", "key", "--group", "tables", "--clear"]);
    assert!(o.status.code() == Some(2) && err(&o).contains("--clear without a value is an old form, refused since v1.1.71 — write --clear true"), "{}", err(&o));
    assert!(!std::fs::read_to_string(e.home.join("config/ao.env")).unwrap().contains("dora"), "a refused call wrote nothing");
    let o = at(&["get", "key", "--key", "demo.engine.account", "--json"]);
    assert!(o.status.code() == Some(2) && out(&o).is_empty() && err(&o).contains("--json is an old ") && err(&o).contains("refused since v1.1.71 — write --output json"), "--json is refused too: {}", err(&o));
    let o = e.command(&["get", "key", "--key", "demo.engine.account", "--json"]).env("AO_FORMER_QUIET", "1").env("AO_FORMER_AS_OF", "1.1.71").output().unwrap();
    assert!(o.status.code() == Some(2) && err(&o).contains("write --output json"), "AO_FORMER_QUIET does not turn a refusal back on: {}", err(&o));
    let o = at(&["get", "key", "--key", "demo.engine.account", "--output", "json"]);
    assert!(o.status.success() && out(&o).contains("\"key\": \"demo.engine.account\""), "{}", err(&o));
}

/// Every file under `data` but the facts AO derives from its own cards
/// (`cache/facts`, known by their first line): nobody's data, no change.
fn written(data: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut left = vec![data.to_path_buf()];
    let mut files = Vec::new();
    while let Some(d) = left.pop() {
        for p in std::fs::read_dir(d).unwrap().map(|x| x.unwrap().path()) {
            if p.is_dir() {
                left.push(p);
            } else if !(p.starts_with(data.join("cache/facts")) && std::fs::read(&p).unwrap().starts_with(b"AO-FACTS-1\n")) {
                files.push(p);
            }
        }
    }
    files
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
    let said = ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar", "--dry-run", "true"]);
    assert!(said.starts_with("DRY RUN — would change: demo.storage.archiver (not set) → tar   (global (family ao)"), "{said}");
    assert!(ok(&["set", "key", "--key", "demo.engine.account", "--value", "anna", "--dry-run", "true"]).contains("demo.engine.account (unset) → anna"));
    assert!(ok(&["force", "key", "--key", "demo.storage.archiver", "--dry-run", "true"]).contains("forced false → true"));
    assert!(ok(&["reset", "key", "--group", "tables", "--family", "pkgm", "--dry-run", "true"]).contains("0 key-value(s) would be reset"));
    // a refusal is the real run's
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.mode", "--value", "turbo", "--dry-run", "true"]);
    assert_eq!(o.status.code(), Some(1));
    // nothing written: no data, ao.env unchanged
    assert_eq!(written(&e.data), Vec::<std::path::PathBuf>::new());
    assert_eq!(std::fs::read_to_string(e.home.join("config/ao.env")).unwrap(), "# the roots\nAO_HOME=/appl/ao\n");
    // a real value, then its dry reset: it stays
    ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]);
    let layer = std::fs::read_to_string(e.data.join("ao/cfgs/layer.json")).unwrap();
    assert!(ok(&["reset", "key", "--key", "demo.storage.archiver", "--dry-run", "true"]).contains("demo.storage.archiver tar → (inherited)"));
    assert_eq!(std::fs::read_to_string(e.data.join("ao/cfgs/layer.json")).unwrap(), layer);
    assert!(ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver"]).contains("= tar   [global]"));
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
    let o = e.cfgs(&["migrate", "units", "--check", "true"]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(out(&o).contains("bnch.bench.cephfs.size  16G → 16GiB") && err(&o).contains("2 size value(s) in 2 file(s) carry no unit"), "{}{}", out(&o), err(&o));
    // the dry run writes nothing
    assert!(e.cfgs(&["migrate", "units", "--dry-run", "true"]).status.success());
    assert_eq!(std::fs::read_to_string(e.home.join("config/bnch/bench.env")).unwrap(), "AO_BNCH_BENCH_CEPHFS_SIZE=16G\n");
    // the conversion: the binary unit the value meant, an explicit one left alone, every change audited
    let o = e.cfgs(&["migrate", "units"]);
    assert!(o.status.success(), "{}", err(&o));
    assert_eq!(std::fs::read_to_string(e.home.join("config/bnch/bench.env")).unwrap(), "AO_BNCH_BENCH_CEPHFS_SIZE=16GiB\n");
    assert_eq!(std::fs::read_to_string(e.data.join("prot/policies/backup/backup.yaml")).unwrap(), "full-container-min-size: 2GiB\ncontainer-archiver-frame-size: 8MiB\n");
    let changes = out(&e.cfgs(&["list", "changes"]));
    assert_eq!(changes.matches("migrate-units").count(), 2, "{changes}");
    assert!(e.cfgs(&["migrate", "units", "--check", "true"]).status.success(), "nothing left");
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
    std::fs::create_dir_all(e.data.join("pkgm/policies/pack")).unwrap();
    std::fs::create_dir_all(e.data.join("prot/policies/backup")).unwrap();
    std::fs::write(e.data.join("pkgm/policies/pack/big.yaml"), "container-max-size: 2G\n").unwrap();
    std::fs::write(e.data.join("prot/policies/backup/backup.yaml"), "full-container-min-size: 4G\n").unwrap();
    // no session: refused, nothing written
    let o = e.cfgs(&["migrate", "units"]);
    assert!(!o.status.success() && err(&o).contains("log in (`aoex usrm login`)"), "{}", err(&o));
    assert_eq!(std::fs::read_to_string(e.data.join("pkgm/policies/pack/big.yaml")).unwrap(), "container-max-size: 2G\n");
    // the rewrite of prot's file has no place for its new copy: that file stays, the other is converted
    std::fs::create_dir(e.data.join("prot/policies/backup/backup.yaml.units-tmp")).unwrap();
    let o = e.cfgs(&["migrate", "units", "--installer", "true"]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(out(&o).contains("converted 1 size value(s) in 1 file(s)"), "{}", out(&o));
    assert!(err(&o).contains("1 file(s) not converted") && err(&o).contains("backup.yaml"), "{}", err(&o));
    assert_eq!(std::fs::read_to_string(e.data.join("pkgm/policies/pack/big.yaml")).unwrap(), "container-max-size: 2GiB\n");
    assert_eq!(std::fs::read_to_string(e.data.join("prot/policies/backup/backup.yaml")).unwrap(), "full-container-min-size: 4G\n");
    let rows = cfgs_lib::audit::read(&e.data, None, None);
    assert_eq!(rows.iter().filter(|r| r.action == "migrate-units").count(), 1, "what was converted is audited");
    assert!(rows.iter().all(|r| r.account == "install:anna"), "{rows:?}");
    let o = e.cfgs(&["migrate", "units", "--check", "true"]);
    assert!(o.status.code() == Some(1) && err(&o).contains("1 size value(s) in 1 file(s) carry no unit"), "{}", err(&o));
    // the place free again: the rest converts, a further run converts nothing
    std::fs::remove_dir(e.data.join("prot/policies/backup/backup.yaml.units-tmp")).unwrap();
    assert!(e.cfgs(&["migrate", "units", "--installer", "true"]).status.success());
    assert!(out(&e.cfgs(&["migrate", "units", "--installer", "true"])).contains("nothing to convert"));
    assert_eq!(cfgs_lib::audit::read(&e.data, None, None).iter().filter(|r| r.action == "migrate-units").count(), 2);
    assert!(e.cfgs(&["migrate", "units", "--check", "true"]).status.success());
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
    let before = ok(&["list", "keys", "--output", "json"]);
    assert!(ok(&["get", "key", "--key", "demo.engine.mode"]).contains("= tiny   [default]"));
    ok(&["set", "key", "--key", "demo.engine.mode", "--value", "tiny"]);
    assert!(ok(&["get", "key", "--family", "pkct", "--key", "demo.engine.mode"]).contains("= tiny   [host]"));
    assert!(ok(&["set", "key", "--key", "demo.engine.mode", "--value", "enterprise", "--family", "pkgm", "--dry-run", "true"]).contains("DRY RUN"));
    assert!(!e.data.join("pkgm/cfgs/env.json").exists());
    assert!(ok(&["set", "key", "--key", "demo.engine.mode", "--value", "enterprise", "--family", "pkgm"]).contains("pkgm's own value"));
    assert_eq!(std::fs::read_to_string(e.home.join("config/demo.env")).unwrap(), "AO_DEMO_MODE=tiny\n", "the host's line stays");
    assert!(ok(&["get", "key", "--family", "pkgm", "--key", "demo.engine.mode"]).contains("= enterprise   [own]"));
    assert!(ok(&["get", "key", "--key", "demo.engine.mode"]).contains("= tiny   [host]"));
    assert!(ok(&["get", "key", "--family", "pkct", "--key", "demo.engine.mode"]).contains("candidates  pkgm = enterprise"));
    assert!(ok(&["get", "key", "--family", "pkct", "--key", "demo.engine.mode", "--for", "pkgm"]).contains("= enterprise   [pkgm]"));
    assert!(ok(&["list", "keys", "--family", "pkgm"]).contains("demo.engine.mode"), "pkgm's view holds the value it has");
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.mode", "--value", "turbo", "--family", "pkgm"]);
    assert!(!o.status.success() && err(&o).contains("is not one of its values"), "{}", err(&o));
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.account", "--value", "anna", "--family", "pkgm"]);
    assert!(!o.status.success() && err(&o).contains("a security setting protects the whole host"), "{}", err(&o));
    assert!(ok(&["force", "key", "--key", "demo.engine.mode"]).contains("the global value tiny [global]"));
    assert!(ok(&["get", "key", "--family", "pkgm", "--key", "demo.engine.mode"]).contains("= tiny   [forced]"));
    let o = e.cfgs(&["set", "key", "--key", "demo.engine.mode", "--value", "tiny", "--family", "pkct"]);
    assert!(!o.status.success() && err(&o).contains("forced by global"), "{}", err(&o));
    ok(&["force", "key", "--key", "demo.engine.mode", "--clear", "true"]);
    assert!(ok(&["reset", "key", "--group", "engines", "--family", "pkgm"]).contains("demo.engine.mode"));
    assert!(ok(&["get", "key", "--family", "pkgm", "--key", "demo.engine.mode"]).contains("= tiny   [host]"));
    let log = ok(&["list", "changes", "--key", "demo.engine.mode"]);
    assert!(log.contains("family pkgm"), "{log}");
    ok(&["reset", "key", "--key", "demo.engine.mode"]);
    assert_eq!(ok(&["list", "keys", "--output", "json"]), before, "as before the test");
}

/// A family of the estate's records for the tests that need one: a record
/// key that may differ per node and a plain key.
const REC: &str = r##"
family: rec
settings:
  - { key: rec.rules.<rule>.interval-secs, group: runs, scope: estate, store: estate-records, file: rec/rules.yaml, label: interval, type: int, min: 1, max: 3600, default: 60, nodes: true, help: "How often a rule is evaluated." }
  - { key: rec.ruleset.evaluator, group: runs, scope: estate, store: estate-records, file: rec/rules.yaml, label: evaluator, type: string, default: local, help: "Who evaluates the rules." }
"##;

impl Estate {
    /// The estate with family rec's catalogue too.
    fn with_records(self) -> Estate {
        let d = self.home.join("rec/specs/configs");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("settings.yaml"), REC).unwrap();
        self
    }
    fn ok(&self, args: &[&str]) -> String {
        let o = self.command(args).env_remove("AO_ESTATE_STORE").output().unwrap();
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        out(&o)
    }
    fn fails(&self, args: &[&str]) -> String {
        let o = self.command(args).env_remove("AO_ESTATE_STORE").output().unwrap();
        assert!(!o.status.success(), "{args:?} should fail: {}", out(&o));
        err(&o)
    }
}

/// THE CONFIGURATION AS ONE FILE: `export keys` writes every value stored
/// at a layer (global, a family's own, the host's line, an environment
/// key-value's family value, the estate's records and a node's override)
/// and the forced keys; `import keys` into another estate writes them all
/// (a dry run first writes nothing), marks its audit lines `via import`,
/// and a second import finds nothing to write. A file with a bad entry is
/// refused whole, every bad entry named, nothing written.
#[test]
fn export_and_import_carry_the_configuration_between_estates() {
    let a = estate().with_records();
    a.ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]);
    a.ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]);
    a.ok(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]);
    a.ok(&["set", "key", "--key", "demo.engine.mode", "--value", "enterprise", "--family", "pkgm"]);
    a.ok(&["set", "key", "--key", "rec.ruleset.evaluator", "--value", "ao01"]);
    a.ok(&["set", "key", "--key", "rec.rules.host.interval-secs", "--value", "30"]);
    a.ok(&["set", "key", "--key", "rec.rules.host.interval-secs", "--value", "10", "--node", "ao02"]);
    a.ok(&["force", "key", "--key", "demo.storage.archiver"]);
    let file = a.data.join("export/keys.yaml");
    assert!(a.ok(&["export", "keys", "--file", file.to_str().unwrap()]).contains("exported 7 value(s) and 1 forced key(s)"));
    let doc = std::fs::read_to_string(&file).unwrap();
    for want in ["kind: cfgs-keys", "layer: global", "family: pkct", "layer: host", "family: pkgm", "layer: estate", "node: ao02", "forced:\n- demo.storage.archiver"] {
        assert!(doc.contains(want), "{want} in\n{doc}");
    }
    // one catalogue, one group: the selection
    let only = a.ok(&["export", "keys", "--catalogue-family", "rec"]);
    assert!(only.contains("catalogue_family: rec") && !only.contains("demo.") && only.contains("rec.rules.host.interval-secs"), "{only}");
    assert!(!a.ok(&["export", "keys", "--group", "storage"]).contains("demo.engine"));

    let b = estate().with_records();
    let dry = b.ok(&["import", "keys", "--file", file.to_str().unwrap(), "--dry-run", "true"]);
    assert!(dry.contains("DRY RUN — 7 value(s) and 1 force(s) would be written"), "{dry}");
    assert!(!b.data.join("state/cfgs/audit.jsonl").exists(), "a dry run writes nothing");
    let imp = b.ok(&["import", "keys", "--file", file.to_str().unwrap()]);
    assert!(imp.contains("imported 7 value(s) and 1 force(s)"), "{imp}");
    assert!(b.ok(&["get", "key", "--family", "pkct", "--key", "demo.storage.archiver"]).contains("= tar   [forced]"));
    assert!(b.ok(&["get", "key", "--family", "pkgm", "--key", "demo.engine.mode"]).contains("= enterprise   [own]"));
    assert!(b.ok(&["get", "key", "--key", "demo.engine.account"]).contains("= anna"));
    assert!(b.ok(&["get", "key", "--key", "rec.rules.host.interval-secs", "--node", "ao02"]).contains("= 10"));
    assert!(b.ok(&["list", "changes"]).contains("(via import "));
    // the same file again: nothing to write; the two exports agree
    assert!(b.ok(&["import", "keys", "--file", file.to_str().unwrap()]).contains("imported 0 value(s) and 0 force(s)"));
    let strip = |t: &str| t.lines().filter(|l| !l.starts_with("exported:")).collect::<Vec<_>>().join("\n");
    assert_eq!(strip(&b.ok(&["export", "keys"])), strip(&a.ok(&["export", "keys"])));

    // a bad file is refused whole
    let c = estate().with_records();
    let bad = c.data.join("bad.yaml");
    std::fs::create_dir_all(&c.data).unwrap();
    std::fs::write(&bad, "kind: cfgs-keys\nversion: 1\nvalues:\n- {key: demo.storage.archiver, layer: global, value: tar}\n- {key: demo.engine.mode, layer: host, value: turbo}\n- {key: demo.nope.x, layer: global, value: 1}\n- {key: demo.engine.account, layer: family, family: pkgm, value: anna}\n- {key: rec.ruleset.evaluator, layer: node, node: ao02, value: x}\n").unwrap();
    let e = c.fails(&["import", "keys", "--file", bad.to_str().unwrap()]);
    assert!(e.contains("4 entr(y/ies) cannot be imported — nothing written"), "{e}");
    for want in ["entry 2: demo.engine.mode", "entry 3: unknown key-value `demo.nope.x`", "entry 4: demo.engine.account: it has no `family` layer", "entry 5: rec.ruleset.evaluator: it has no `node` layer"] {
        assert!(e.contains(want), "{want} in {e}");
    }
    assert!(!c.data.join("ao/cfgs/layer.json").exists() && !c.data.join("state/cfgs/audit.jsonl").exists(), "nothing written");
    assert!(c.fails(&["import", "keys", "--file", c.data.join("none.yaml").to_str().unwrap()]).contains("none.yaml"));
}

/// VERSIONS AND ROLLBACK FROM THE AUDIT: `list versions` numbers every
/// change; `rollback change --to N` puts back every key-value and layer
/// changed after N (global, a family's own, the host's line, a force, a
/// record and a node's override), a dry run first writes nothing, each
/// write is in the audit `via rollback to N`; --key limits it to one key;
/// a value today's catalogue refuses stops the whole rollback; a broken
/// chain is refused.
#[test]
fn a_rollback_puts_back_a_version_of_the_audit() {
    let e = estate().with_records();
    e.ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]); // 1
    e.ok(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]); // 2
    e.ok(&["set", "key", "--key", "rec.rules.host.interval-secs", "--value", "30"]); // 3
    let before = e.ok(&["export", "keys"]);
    e.ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip"]); // 4
    e.ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar-zstd", "--family", "pkct"]); // 5
    e.ok(&["set", "key", "--key", "demo.engine.account", "--value", "otto"]); // 6
    e.ok(&["force", "key", "--key", "demo.storage.archiver"]); // 7
    e.ok(&["set", "key", "--key", "rec.rules.host.interval-secs", "--value", "5", "--node", "ao02"]); // 8
    e.ok(&["reset", "key", "--key", "rec.rules.host.interval-secs"]); // 9
    let v = e.ok(&["list", "versions"]);
    assert_eq!(v.lines().filter(|l| l.trim_start().starts_with(char::is_numeric)).count(), 9, "{v}");
    assert!(v.contains("    4  ") && v.contains("rollback change --to"), "{v}");
    let j: serde_json::Value = serde_json::from_str(&e.ok(&["list", "versions", "--key", "demo.engine.account", "--output", "json"])).unwrap();
    assert_eq!(j["versions"].as_array().unwrap().iter().map(|x| x["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 6]);

    // one key alone
    let one = e.ok(&["rollback", "change", "--to", "3", "--key", "demo.engine.account", "--dry-run", "true"]);
    assert!(one.contains("demo.engine.account back to anna") && !one.contains("archiver"), "{one}");
    let dry = e.ok(&["rollback", "change", "--to", "3", "--dry-run", "true"]);
    assert!(dry.contains("DRY RUN — 6 value(s) would be put back to version 3"), "{dry}");
    assert!(dry.contains("demo.storage.archiver back to tar   (global; 1 change(s)"), "{dry}");
    assert_eq!(e.ok(&["list", "versions"]).lines().count(), v.lines().count(), "a dry run writes nothing");
    let done = e.ok(&["rollback", "change", "--to", "3"]);
    assert!(done.contains("put back 6 value(s) to version 3"), "{done}");
    let strip = |t: &str| t.lines().filter(|l| !l.starts_with("exported:")).collect::<Vec<_>>().join("\n");
    assert_eq!(strip(&e.ok(&["export", "keys"])), strip(&before), "the configuration of version 3 again");
    assert!(e.ok(&["list", "changes"]).contains("(via rollback to 3)"));
    // back to nothing at all
    assert!(e.ok(&["rollback", "change", "--to", "0"]).contains("to version 0"));
    assert!(!e.ok(&["export", "keys"]).contains("key: "), "nothing stored at any layer");
    assert!(e.ok(&["rollback", "change", "--to", "0", "--key", "demo.nope.x"]).contains("nothing to put back"));
    assert!(e.fails(&["rollback", "change", "--to", "999"]).contains("the audit holds"));

    // a value today's catalogue no longer takes refuses the whole rollback
    let n = e.ok(&["list", "versions", "--output", "json"]);
    let last = serde_json::from_str::<serde_json::Value>(&n).unwrap()["versions"].as_array().unwrap().len().to_string();
    e.ok(&["set", "key", "--key", "demo.engine.mode", "--value", "enterprise"]);
    e.ok(&["set", "key", "--key", "demo.engine.mode", "--value", "tiny"]);
    let cat = e.home.join("demo/specs/configs/settings.yaml");
    std::fs::write(&cat, std::fs::read_to_string(&cat).unwrap().replace("{value: enterprise, meaning: \"no caps\"}", "{value: huge, meaning: \"no caps\"}")).unwrap();
    let to = (last.parse::<usize>().unwrap() + 1).to_string();
    let err = e.fails(&["rollback", "change", "--to", &to]);
    assert!(err.contains("cannot be put back — nothing written") && err.contains("`enterprise` is not one of its values"), "{err}");
    // a broken chain is refused
    let f = e.data.join("state/cfgs/audit.jsonl");
    std::fs::write(&f, std::fs::read_to_string(&f).unwrap().replacen("\"anna\"", "\"eve\"", 1)).unwrap();
    assert!(e.fails(&["list", "versions"]).contains("versions are read from an unbroken chain only"));
}

/// THE CHANGE SIGNAL: `watch changes` waits for the next change and names
/// it (never the value), a change made meanwhile by another command wakes
/// it; --after answers at once when a newer one is there; nothing within
/// the timeout is exit 1. With cfgs.changes.ntfr-event on, a key-value that
/// applies at once is sent to the notifier as cfgs.key.changed (a stand-in
/// notifier records what it was given); one that needs a restart is not.
#[test]
fn a_change_is_signalled_to_whoever_watches() {
    let e = estate();
    let child = e.command(&["watch", "changes", "--timeout-secs", "30", "--output", "json"]).stdout(std::process::Stdio::piped()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(400));
    e.ok(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]);
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success(), "{}", err(&o));
    let s: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!((s["generation"].as_u64(), s["key"].as_str(), s["layer"].as_str(), s["family"].as_str()), (Some(1), Some("demo.storage.archiver"), Some("family"), Some("pkct")));
    assert!(!String::from_utf8_lossy(&o.stdout).contains("zip"), "never the value");
    assert!(e.ok(&["watch", "changes", "--after", "0", "--timeout-secs", "5"]).starts_with("generation 1 "));
    assert!(e.fails(&["watch", "changes", "--timeout-secs", "1"]).contains("no change after generation 1 within 1 s"));

    // the notifier's event, through a stand-in that records its argv
    let rec = e.data.join("notified.txt");
    let bin = e.data.join("notify-stand-in.sh");
    std::fs::write(&bin, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> {}\necho '{{\"delivered\":[],\"ok\":true}}'\n", rec.display())).unwrap();
    std::fs::set_permissions(&bin, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let run = |args: &[&str]| {
        let o = e.command(args).env("AO_CFGS_CHANGES_NTFR_EVENT", "true").env("AO_NOTIFY_BIN", &bin).output().unwrap();
        assert!(o.status.success(), "{args:?}: {}", err(&o));
    };
    run(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]);
    let got = std::fs::read_to_string(&rec).unwrap();
    assert!(got.contains("cfgs.key.changed") && got.contains("key=demo.storage.archiver") && got.contains("layer=global"), "{got}");
    assert!(!got.lines().any(|l| l == "tar"), "never the value: {got}");
    std::fs::remove_file(&rec).unwrap();
    run(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]);
    assert!(!rec.exists(), "a key-value that needs a restart is not sent");
    // off: nothing sent
    let o = e.command(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip"]).env("AO_NOTIFY_BIN", &bin).output().unwrap();
    assert!(o.status.success() && !rec.exists());
    assert_eq!(cfgs_lib::notify::generation(&e.data), 4);
}

/// A STAGED ROLLOUT: node by node through a health gate (a stand-in that
/// fails for one node), the nodes done put back on a failure and the
/// estate value untouched; all nodes passing makes it the estate value and
/// takes the overrides out; a dry run lists the steps; a key-value that
/// cannot differ per node is refused.
#[test]
fn a_rollout_goes_node_by_node_and_rolls_back_on_a_failed_gate() {
    let e = estate().with_records();
    let key = "rec.rules.host.interval-secs";
    e.ok(&["set", "key", "--key", key, "--value", "60"]);
    e.ok(&["set", "key", "--key", key, "--value", "45", "--node", "ao02"]);
    let gate = e.data.join("gate.sh");
    std::fs::write(&gate, "#!/bin/sh\necho \"checked $1\" >> \"$(dirname \"$0\")/gates.txt\"\n[ \"$1\" = ao03 ] && { echo 'ceph: HEALTH_ERR'; exit 2; }\n[ \"$1\" = ao02 ] && exit 1\nexit 0\n").unwrap();
    std::fs::set_permissions(&gate, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let cmd = format!("{} {{node}}", gate.display());
    let dry = e.ok(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao02,ao03", "--bake-secs", "0", "--health-command", &cmd, "--dry-run", "true"]);
    assert!(dry.contains("step 2: rec.rules.host.interval-secs on node ao02 45 → 30") && dry.contains("for the estate"), "{dry}");
    assert!(!e.data.join("gates.txt").exists(), "a dry run runs no gate");
    // ao03 fails: ao01 and ao02 back to what they had, ao03's set undone, the estate value kept
    let err = e.fails(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao02,ao03", "--bake-secs", "0", "--health-command", &cmd]);
    assert!(err.contains("the gate failed on node ao03 (exit 2: ceph: HEALTH_ERR)") && err.contains("3 node(s) done are back"), "{err}");
    assert_eq!(std::fs::read_to_string(e.data.join("gates.txt")).unwrap(), "checked ao01\nchecked ao02\nchecked ao03\n");
    assert!(e.ok(&["get", "key", "--key", key, "--node", "ao01"]).contains("= 60   [estate"));
    assert!(e.ok(&["get", "key", "--key", key, "--node", "ao02"]).contains("= 45   [node ao02"));
    assert!(e.ok(&["get", "key", "--key", key, "--node", "ao03"]).contains("= 60   [estate"));
    assert!(e.ok(&["list", "changes"]).contains(&format!("(via rollout {key})")));
    // a warn fails the gate when warns are not allowed
    let err = e.fails(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao02", "--bake-secs", "0", "--health-command", &cmd, "--allow-warn", "false"]);
    assert!(err.contains("failed on node ao02 (exit 1"), "{err}");
    // every node passes: the estate value, no overrides left
    let ok = e.ok(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao02", "--bake-secs", "0", "--health-command", &cmd]);
    assert!(ok.contains("rolled out: rec.rules.host.interval-secs = 30 for the estate after 2 node(s)"), "{ok}");
    assert!(e.ok(&["get", "key", "--key", key, "--node", "ao02"]).contains("= 30   [estate"));
    assert!(!std::fs::read_to_string(e.home.join("config/rec/rules.yaml")).unwrap().contains("nodes"));
    // refusals
    assert!(e.fails(&["rollout", "key", "--key", "rec.ruleset.evaluator", "--value", "x", "--nodes", "ao01"]).contains("only a key-value of the estate's records that may differ per node"));
    assert!(e.fails(&["rollout", "key", "--key", "demo.storage.archiver", "--value", "tar", "--nodes", "ao01"]).contains("node by node"));
    assert!(e.fails(&["rollout", "key", "--key", key, "--value", "0", "--nodes", "ao01"]).contains("out of range"));
    assert!(e.fails(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao01"]).contains("named twice"));
}

/// A STEP OF A WORKFLOW THAT IS STARTED AGAIN sets nothing back and writes over
/// nothing: what somebody changed since the first start stays. Counted by what
/// is there afterwards; a call by hand does its work every time.
#[test]
fn a_repeated_start_of_a_step_changes_nothing_again() {
    let e = estate();
    let run = |step: Option<(&str, &str)>, args: &[&str]| {
        let mut c = e.command(args);
        for k in ["AO_RUN_ID", "AO_STEP_PATH", "AO_STEP_ATTEMPT", "AO_STEP_OWN_MARK"] {
            c.env_remove(k);
        }
        if let Some((path, n)) = step {
            c.env("AO_RUN_ID", "r1").env("AO_STEP_PATH", path).env("AO_STEP_ATTEMPT", n).env("AO_STEP_OWN_MARK", "1");
        }
        let o = c.output().unwrap();
        assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    let set = |step, v| run(step, &["set", "key", "--key", "demo.storage.archiver", "--value", v]);
    let is = |v: &str| {
        let said = run(None, &["get", "key", "--key", "demo.storage.archiver"]);
        assert!(said.contains(v), "not {v}: {said}");
    };
    set(Some(("set", "1")), "tar");
    is("tar");
    set(None, "zip");
    let said = set(Some(("set", "2")), "tar");
    assert!(said.contains("already done"), "{said}");
    is("zip");
    set(Some(("another", "1")), "tar");
    is("tar");
    // the file
    let f = e.data.join("keys.yaml");
    let export = |step| run(step, &["export", "keys", "--file", f.to_str().unwrap()]);
    let first = export(Some(("export", "1")));
    std::fs::write(&f, "changed by hand").unwrap();
    let said = export(Some(("export", "2")));
    assert!(said.contains("already done") && said.contains(first.lines().find(|l| l.starts_with("exported")).unwrap()), "the answer is the first one's: {said}");
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "changed by hand");
    export(None);
    assert!(std::fs::read_to_string(&f).unwrap().contains("cfgs-keys"));
}
