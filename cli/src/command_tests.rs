//! Unit tests of every command: typed as on the command line and run
//! in-process against a scratch estate (AO_HOME with the `demo` family's
//! settings catalogue, AO_DATA) passed as the roots — no accounts (an open
//! estate), no daemon. Each change is read back where it lives: the
//! environment file, the layer file, the hash-chained audit.

use super::*;

const CATALOGUE: &str = r#"family: demo
settings:
  - { key: demo.engine.account, group: security, scope: estate, store: ao-env, env: AO_DEMO_ACCOUNT, label: service account, type: string, default: demo, help: "The account scheduled work runs as.", applies: [next-command, "restart:ao-demo.service"] }
  - { key: demo.engine.mode, group: engines, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_MODE, label: mode, type: enum, values: [{value: tiny, meaning: "capped"}, {value: enterprise, meaning: "no caps"}], default: tiny, help: "The engine mode." }
  - { key: demo.storage.archiver, group: storage, scope: instance, store: cfgs, label: archiver, type: enum, values: [{value: tar-zstd}, {value: tar}, {value: zip}], default: tar-zstd, help: "The container archiver." }
"#;

struct Estate {
    _d: tempfile::TempDir,
    env: Env,
}

impl Estate {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("appl");
        std::fs::create_dir_all(home.join("config")).unwrap();
        std::fs::create_dir_all(home.join("demo/specs/configs")).unwrap();
        std::fs::create_dir_all(d.path().join("data")).unwrap();
        std::fs::write(home.join("config/ao.env"), "# the roots\n").unwrap();
        std::fs::write(home.join("demo/specs/configs/settings.yaml"), CATALOGUE).unwrap();
        let env = Env { ao_home: home, ao_data: Some(d.path().join("data")) };
        Estate { _d: d, env }
    }
    fn run(&self, args: &[&str]) -> Result<(), String> {
        let cli = Cli::try_parse_from(std::iter::once("aoex-cfgs").chain(args.iter().copied())).map_err(|e| e.to_string())?;
        run_in(&self.env, cli)
    }
    fn file(&self, rel: &str) -> String {
        std::fs::read_to_string(self.env.ao_home.join(rel)).unwrap_or_default()
    }
    fn data(&self) -> &Path {
        self.env.ao_data.as_deref().unwrap()
    }
    fn setting(&self, key: &str) -> Setting {
        let cats = catalogues(&self.env, None);
        find(&cats, key).unwrap().clone()
    }
}

// tests: set key, get key
#[test]
fn set_writes_a_setting_where_it_lives_and_get_reads_it_back() {
    let e = Estate::new();
    e.run(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]).unwrap();
    assert!(e.file("config/ao.env").contains("AO_DEMO_ACCOUNT=anna"), "{}", e.file("config/ao.env"));
    e.run(&["set", "key", "--key", "demo.engine.mode", "--value", "enterprise"]).unwrap();
    assert!(e.file("config/demo.env").contains("AO_DEMO_MODE=enterprise"));
    // a value outside the catalogue's values is refused, nothing written
    assert!(e.run(&["set", "key", "--key", "demo.engine.mode", "--value", "turbo"]).is_err());
    assert!(!e.file("config/demo.env").contains("turbo"));
    // a dry run checks and writes nothing
    e.run(&["set", "key", "--key", "demo.engine.account", "--value", "bob", "--dry-run", "true"]).unwrap();
    assert!(e.file("config/ao.env").contains("AO_DEMO_ACCOUNT=anna"));
    // layered: global, then a family's override wins for that family only
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]).unwrap();
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "ctnr"]).unwrap();
    let s = e.setting("demo.storage.archiver");
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), "ctnr", &s), Some(Value::String("zip".into())));
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), "pkmg", &s), None, "pkmg inherits");
    for a in [&["get", "key", "--key", "demo.engine.account"][..], &["get", "key", "--family", "ctnr", "--key", "demo.storage.archiver", "--output", "json"], &["get", "key", "--key", "demo.storage.archiver", "--family", "pkmg"]] {
        e.run(a).unwrap();
    }
    assert!(e.run(&["get", "key", "--key", "demo.nope"]).is_err(), "an unknown key is refused");
}

// tests: reset key, list changes
#[test]
fn reset_returns_to_the_inherited_value_and_the_audit_lists_every_change() {
    let e = Estate::new();
    e.run(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]).unwrap();
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]).unwrap();
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "ctnr"]).unwrap();
    e.run(&["reset", "key", "--key", "demo.storage.archiver", "--family", "ctnr"]).unwrap();
    let s = e.setting("demo.storage.archiver");
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), "ctnr", &s), None, "the override is gone");
    e.run(&["reset", "key", "--key", "demo.engine.account"]).unwrap();
    assert!(!e.file("config/ao.env").contains("AO_DEMO_ACCOUNT"));
    let rows = cfgs_lib::audit::read(e.data(), None, None);
    let got: Vec<(&str, &str, &str)> = rows.iter().map(|c| (c.action.as_str(), c.key.as_str(), c.layer.as_str())).collect();
    assert_eq!(
        got,
        [("set", "demo.engine.account", "host"), ("set", "demo.storage.archiver", "global"), ("set", "demo.storage.archiver", "family"), ("reset", "demo.storage.archiver", "family"), ("reset", "demo.engine.account", "host")]
    );
    assert!(cfgs_lib::audit::verify(e.data()).is_ok(), "the chain holds");
    for a in [&["list", "changes"][..], &["list", "changes", "--output", "json"], &["list", "changes", "--key", "demo.storage.archiver"], &["list", "changes", "--since", "2099-01-01"]] {
        e.run(a).unwrap();
    }
    assert_eq!(cfgs_lib::audit::read(e.data(), Some("demo.storage.archiver"), None).len(), 3);
    assert!(cfgs_lib::audit::read(e.data(), None, Some("2099-01-01")).is_empty());
    // an edited line breaks the chain: the listing fails, naming it
    let p = cfgs_lib::audit::path(e.data());
    let t = std::fs::read_to_string(&p).unwrap().replacen("anna", "eve", 1);
    std::fs::write(&p, t).unwrap();
    assert!(e.run(&["list", "changes"]).unwrap_err().contains("the chain is broken"));
}

// tests: list keys
#[test]
fn list_shows_the_catalogue_by_family_group_and_scope() {
    let e = Estate::new();
    for a in [
        &["list", "keys"][..],
        &["list", "keys", "--output", "json"],
        &["list", "keys", "--catalogue-family", "demo", "--group", "storage"],
        &["list", "keys", "--scope", "estate"],
        &["list", "keys", "--family", "ctnr"],
    ] {
        e.run(a).unwrap_or_else(|m| panic!("{a:?}: {m}"));
    }
    let cats = catalogues(&e.env, None);
    assert!(find(&cats, "demo.engine.mode").is_ok());
    assert!(find(&cats, "demo.nope").is_err());
}

// tests: migrate units
#[test]
fn migrate_units_lists_checks_and_converts_with_the_audit() {
    let e = Estate::new();
    std::fs::create_dir_all(e.env.ao_home.join("config/vvft")).unwrap();
    std::fs::write(e.env.ao_home.join("config/vvft/vvft.env"), "AO_VVFT_CLASS_LAB_CAPS=cpus=8,memory=32G\n").unwrap();
    std::fs::create_dir_all(e.data().join("wfen/workflows")).unwrap();
    std::fs::write(e.data().join("wfen/workflows/w.yaml"), "variables:\n  MEMORY_LIMIT: 4GB\n").unwrap();
    assert!(e.run(&["migrate", "units", "--check", "true"]).unwrap_err().contains("2 size value(s)"));
    e.run(&["migrate", "units", "--dry-run", "true"]).unwrap();
    assert!(e.file("config/vvft/vvft.env").contains("memory=32G\n"), "a dry run writes nothing");
    e.run(&["migrate", "units"]).unwrap();
    assert_eq!(e.file("config/vvft/vvft.env"), "AO_VVFT_CLASS_LAB_CAPS=cpus=8,memory=32GiB\n");
    assert_eq!(std::fs::read_to_string(e.data().join("wfen/workflows/w.yaml")).unwrap(), "variables:\n  MEMORY_LIMIT: 4GiB\n", "4GB was read as binary");
    let rows = cfgs_lib::audit::read(e.data(), None, None);
    assert_eq!(rows.iter().filter(|r| r.action == "migrate-units").count(), 2);
    e.run(&["migrate", "units", "--check", "true"]).unwrap();
}

// tests: migrate envs
#[test]
fn migrate_envs_renames_former_variables_and_set_reads_both() {
    let e = Estate::new();
    // a family whose setting was renamed: the variable is derived
    // (AO_REN_ENGINE_LISTEN), the former REN_LISTEN read until v1.1.37
    std::fs::create_dir_all(e.env.ao_home.join("ren/specs/configs")).unwrap();
    std::fs::write(
        e.env.ao_home.join("ren/specs/configs/settings.yaml"),
        "family: ren\nsettings:\n  - { key: ren.engine.listen, group: engines, scope: estate, store: env-file, file: config/ren.env, env_legacy: {name: REN_LISTEN, until: v1.1.37}, parameter: listen, label: listen, type: string, default: '127.0.0.1:1', help: \"Where it listens.\" }\n",
    )
    .unwrap();
    let s = e.setting("ren.engine.listen");
    assert_eq!(s.env_name().as_deref(), Some("AO_REN_ENGINE_LISTEN"));
    std::fs::write(e.env.ao_home.join("config/ren.env"), "# ren\nexport REN_LISTEN='0.0.0.0:9' # all\n").unwrap();
    // the former name is read while it lasts
    assert_eq!(stores::setting_env_value(&e.env.ao_home, &s), Some(("0.0.0.0:9".into(), "REN_LISTEN".into())));
    assert!(e.run(&["migrate", "envs", "--check", "true"]).unwrap_err().contains("1 former variable(s)"));
    e.run(&["migrate", "envs", "--dry-run", "true"]).unwrap();
    assert!(e.file("config/ren.env").contains("REN_LISTEN"), "a dry run writes nothing");
    e.run(&["migrate", "envs"]).unwrap();
    assert_eq!(e.file("config/ren.env"), "# ren\nexport AO_REN_ENGINE_LISTEN='0.0.0.0:9' # all\n");
    let rows = cfgs_lib::audit::read(e.data(), None, None);
    assert_eq!(rows.iter().filter(|r| r.action == "migrate-envs").count(), 1);
    e.run(&["migrate", "envs", "--check", "true"]).unwrap();
    // set writes the derived name and takes a former line out
    std::fs::write(e.env.ao_home.join("config/ren.env"), "REN_LISTEN=old\n").unwrap();
    e.run(&["set", "key", "--key", "ren.engine.listen", "--value", "10.0.0.1:2"]).unwrap();
    assert_eq!(e.file("config/ren.env"), "AO_REN_ENGINE_LISTEN=10.0.0.1:2\n");
    // help names the variable, the former one and the parameter
    let text = setting_text(&s, None);
    assert!(text.contains("AO_REN_ENGINE_LISTEN=… in $AO_HOME/config/ren.env (the former name REN_LISTEN is read until v1.1.37)"), "{text}");
    assert!(text.contains("parameter --listen (card variable LISTEN)"), "{text}");
}

// tests: migrate envs, get
#[test]
fn a_retired_former_variable_is_refused_and_migrate_envs_renames_it() {
    let e = Estate::new();
    // a renamed setting whose release is over: the former REN_LISTEN refused
    std::fs::create_dir_all(e.env.ao_home.join("ren/specs/configs")).unwrap();
    std::fs::write(
        e.env.ao_home.join("ren/specs/configs/settings.yaml"),
        "family: ren\nsettings:\n  - { key: ren.engine.listen, group: engines, scope: estate, store: env-file, file: config/ren.env, env_retired: {name: REN_LISTEN, until: v1.1.37}, parameter: listen, label: listen, type: string, default: '127.0.0.1:1', help: \"Where it listens.\" }\n",
    )
    .unwrap();
    let s = e.setting("ren.engine.listen");
    std::fs::write(e.env.ao_home.join("config/ren.env"), "REN_LISTEN=0.0.0.0:9\n").unwrap();
    // no reader takes it; get refuses, naming the variable and the release
    assert_eq!(stores::setting_env_value(&e.env.ao_home, &s), None);
    let err = e.run(&["get", "key", "--key", "ren.engine.listen"]).unwrap_err();
    assert!(err.contains("REN_LISTEN, an old name refused since v1.1.37 — the setting is AO_REN_ENGINE_LISTEN now; `aoex cfgs migrate envs` renames it"), "{err}");
    let err = e.run(&["migrate", "envs", "--check", "true"]).unwrap_err();
    assert!(err.contains("1 former variable(s)") && err.contains("1 of them refused already"), "{err}");
    // the conversion is still automatic
    e.run(&["migrate", "envs"]).unwrap();
    assert_eq!(e.file("config/ren.env"), "AO_REN_ENGINE_LISTEN=0.0.0.0:9\n");
    e.run(&["migrate", "envs", "--check", "true"]).unwrap();
    e.run(&["get", "key", "--key", "ren.engine.listen"]).unwrap();
    // set takes a retired line out too
    std::fs::write(e.env.ao_home.join("config/ren.env"), "REN_LISTEN=old\n").unwrap();
    e.run(&["set", "key", "--key", "ren.engine.listen", "--value", "10.0.0.1:2"]).unwrap();
    assert_eq!(e.file("config/ren.env"), "AO_REN_ENGINE_LISTEN=10.0.0.1:2\n");
    let text = setting_text(&s, None);
    assert!(text.contains("(the former name REN_LISTEN is refused since v1.1.37 — aoex cfgs migrate envs renames it)"), "{text}");
}

/// usrm's answer to `list local-accounts --output json`: the names of the
/// accounts, or not that list (text, an object, a row without a name).
#[test]
fn the_account_names_are_read_from_usrms_list() {
    assert_eq!(USRM_ACCOUNTS, ["list", "local-accounts", "--output", "json"]);
    assert_eq!(account_names(br#"[{"name": "anna", "roles": ["admin"]}, {"name": "bob"}]"#), Some(vec!["anna".to_string(), "bob".to_string()]));
    assert_eq!(account_names(b"[]"), Some(Vec::new()));
    for bad in [&b"no accounts"[..], br#"{"name": "anna"}"#, br#"[{"user": "anna"}]"#, b""] {
        assert_eq!(account_names(bad), None, "{}", String::from_utf8_lossy(bad));
    }
}
