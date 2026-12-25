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
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]).unwrap();
    let s = e.setting("demo.storage.archiver");
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), "pkct", &s), Some(Value::String("zip".into())));
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), "pkgm", &s), None, "pkgm inherits");
    for a in [&["get", "key", "--key", "demo.engine.account"][..], &["get", "key", "--family", "pkct", "--key", "demo.storage.archiver", "--output", "json"], &["get", "key", "--key", "demo.storage.archiver", "--family", "pkgm"]] {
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
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]).unwrap();
    e.run(&["reset", "key", "--key", "demo.storage.archiver", "--family", "pkct"]).unwrap();
    let s = e.setting("demo.storage.archiver");
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), "pkct", &s), None, "the override is gone");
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
        &["list", "keys", "--family", "pkct"],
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

const REC: &str = r##"family: rec
settings:
  - { key: rec.rules.<rule>.interval-secs, group: runs, scope: estate, store: estate-records, file: rec/rules.yaml, label: interval, type: int, min: 1, max: 3600, default: 60, nodes: true, help: "How often a rule is evaluated." }
  - { key: rec.ruleset.evaluator, group: runs, scope: estate, store: estate-records, file: rec/rules.yaml, label: evaluator, type: string, default: local, help: "Who evaluates the rules." }
"##;

impl Estate {
    /// The estate with family rec's catalogue (records that may differ per node) too.
    fn with_records(self) -> Self {
        let d = self.env.ao_home.join("rec/specs/configs");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("settings.yaml"), REC).unwrap();
        self
    }
}

// tests: import keys
#[test]
fn import_keys_writes_what_export_keys_wrote_and_refuses_a_bad_file_whole() {
    let a = Estate::new();
    a.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]).unwrap();
    a.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]).unwrap();
    a.run(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]).unwrap();
    let file = a.data().join("keys.yaml");
    a.run(&["export", "keys", "--file", file.to_str().unwrap()]).unwrap();
    let b = Estate::new();
    b.run(&["import", "keys", "--file", file.to_str().unwrap(), "--dry-run", "true"]).unwrap();
    assert!(cfgs_lib::audit::read(b.data(), None, None).is_empty(), "a dry run writes nothing");
    b.run(&["import", "keys", "--file", file.to_str().unwrap()]).unwrap();
    let s = b.setting("demo.storage.archiver");
    assert_eq!(cfgs_lib::layers::layer_value(b.data(), "pkct", &s), Some(Value::String("zip".into())));
    assert!(b.file("config/ao.env").contains("AO_DEMO_ACCOUNT=anna"));
    let n = cfgs_lib::audit::read(b.data(), None, None).len();
    assert_eq!(n, 3, "every value imported once");
    b.run(&["import", "keys", "--file", file.to_str().unwrap()]).unwrap();
    assert_eq!(cfgs_lib::audit::read(b.data(), None, None).len(), n, "the same file again writes nothing");
    // a bad entry refuses the whole file
    let c = Estate::new();
    let bad = c.data().join("bad.yaml");
    std::fs::write(&bad, "kind: cfgs-keys\nversion: 1\nvalues:\n- {key: demo.storage.archiver, layer: global, value: tar}\n- {key: demo.engine.mode, layer: host, value: turbo}\n").unwrap();
    assert!(c.run(&["import", "keys", "--file", bad.to_str().unwrap()]).unwrap_err().contains("nothing written"));
    assert!(cfgs_lib::audit::read(c.data(), None, None).is_empty());
    assert!(c.run(&["import", "keys", "--file", c.data().join("none.yaml").to_str().unwrap()]).is_err());
}

// tests: list versions, rollback change
#[test]
fn list_versions_numbers_the_audit_and_rollback_change_puts_a_version_back() {
    let e = Estate::new();
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "tar"]).unwrap(); // 1
    e.run(&["set", "key", "--key", "demo.engine.account", "--value", "anna"]).unwrap(); // 2
    e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip"]).unwrap(); // 3
    e.run(&["set", "key", "--key", "demo.engine.account", "--value", "otto"]).unwrap(); // 4
    for a in [&["list", "versions"][..], &["list", "versions", "--output", "json"], &["list", "versions", "--key", "demo.engine.account"]] {
        e.run(a).unwrap();
    }
    let s = e.setting("demo.storage.archiver");
    // a dry run writes nothing
    e.run(&["rollback", "change", "--to", "2", "--dry-run", "true"]).unwrap();
    assert_eq!(cfgs_lib::audit::read(e.data(), None, None).len(), 4);
    // one key alone
    e.run(&["rollback", "change", "--to", "2", "--key", "demo.engine.account"]).unwrap();
    assert!(e.file("config/ao.env").contains("AO_DEMO_ACCOUNT=anna"));
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), cfgs_lib::layers::GLOBAL, &s), Some(Value::String("zip".into())), "the other key untouched");
    // every key
    e.run(&["rollback", "change", "--to", "2"]).unwrap();
    assert_eq!(cfgs_lib::layers::layer_value(e.data(), cfgs_lib::layers::GLOBAL, &s), Some(Value::String("tar".into())));
    assert!(cfgs_lib::audit::read(e.data(), None, None).iter().any(|c| c.via.contains("rollback to 2")));
    assert!(e.run(&["rollback", "change", "--to", "999"]).unwrap_err().contains("the audit holds"));
    // a broken chain: versions are refused
    let p = cfgs_lib::audit::path(e.data());
    std::fs::write(&p, std::fs::read_to_string(&p).unwrap().replacen("\"anna\"", "\"eve\"", 1)).unwrap();
    assert!(e.run(&["list", "versions"]).is_err());
}

// tests: rollout key
#[test]
fn rollout_key_goes_node_by_node_through_the_gate_and_backs_out_on_a_failure() {
    let e = Estate::new().with_records();
    let key = "rec.rules.host.interval-secs";
    e.run(&["set", "key", "--key", key, "--value", "60"]).unwrap();
    let gate = e.data().join("gate.sh");
    std::fs::write(&gate, "#!/bin/sh\necho \"$1\" >> \"$(dirname \"$0\")/gates.txt\"\n[ \"$1\" = ao03 ] && exit 2\nexit 0\n").unwrap();
    std::fs::set_permissions(&gate, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let cmd = format!("{} {{node}}", gate.display());
    let rules = || std::fs::read_to_string(e.env.ao_home.join("config/rec/rules.yaml")).unwrap_or_default();
    e.run(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao02,ao03", "--bake-secs", "0", "--health-command", &cmd, "--dry-run", "true"]).unwrap();
    assert!(!e.data().join("gates.txt").exists(), "a dry run runs no gate");
    // ao03 fails: everything back, the estate value kept
    assert!(e.run(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao02,ao03", "--bake-secs", "0", "--health-command", &cmd]).unwrap_err().contains("ao03"));
    assert_eq!(std::fs::read_to_string(e.data().join("gates.txt")).unwrap(), "ao01\nao02\nao03\n");
    assert!(!rules().contains("30"), "{}", rules());
    // every node passes: the estate value
    e.run(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao02", "--bake-secs", "0", "--health-command", &cmd]).unwrap();
    assert!(rules().contains("30") && !rules().contains("nodes"), "{}", rules());
    // refusals
    assert!(e.run(&["rollout", "key", "--key", "demo.storage.archiver", "--value", "tar", "--nodes", "ao01"]).is_err());
    assert!(e.run(&["rollout", "key", "--key", key, "--value", "0", "--nodes", "ao01"]).is_err());
    assert!(e.run(&["rollout", "key", "--key", key, "--value", "30", "--nodes", "ao01,ao01"]).is_err());
}

// tests: watch changes
#[test]
fn watch_changes_wakes_on_the_next_change_and_times_out_without_one() {
    let e = Estate::new();
    std::thread::scope(|s| {
        let w = s.spawn(|| e.run(&["watch", "changes", "--timeout-secs", "20", "--output", "json"]));
        std::thread::sleep(std::time::Duration::from_millis(300));
        e.run(&["set", "key", "--key", "demo.storage.archiver", "--value", "zip", "--family", "pkct"]).unwrap();
        w.join().unwrap().unwrap();
    });
    assert_eq!(cfgs_lib::notify::generation(e.data()), 1);
    e.run(&["watch", "changes", "--after", "0", "--timeout-secs", "5"]).unwrap();
    assert!(e.run(&["watch", "changes", "--timeout-secs", "1"]).unwrap_err().contains("no change after generation 1 within 1 s"));
}

// tests: watch changes
#[test]
fn watch_changes_concurrent_watchers_and_writers_stress() {
    // eight watchers each wait for every generation in turn while four writers signal 40 changes at once
    let e = Estate::new();
    let data = e.data().to_path_buf();
    let change = |k: String| cfgs_lib::audit::Change { ts: "2026-12-25T10:00:00Z".into(), account: "anna".into(), action: "set".into(), key: k, layer: "global".into(), ..Default::default() };
    std::thread::scope(|s| {
        let watchers: Vec<_> = (0..8)
            .map(|_| {
                s.spawn(|| {
                    for g in 0..40u64 {
                        e.run(&["watch", "changes", "--after", &g.to_string(), "--timeout-secs", "30", "--output", "json"]).unwrap_or_else(|x| panic!("after {g}: {x}"));
                    }
                })
            })
            .collect();
        let writers: Vec<_> = (0..4)
            .map(|w| {
                let (data, change) = (&data, &change);
                s.spawn(move || {
                    for i in 0..10 {
                        cfgs_lib::notify::signal(data, &change(format!("demo.k{w}.n{i}"))).unwrap();
                    }
                })
            })
            .collect();
        writers.into_iter().for_each(|h| h.join().unwrap());
        watchers.into_iter().for_each(|h| h.join().unwrap());
    });
    assert_eq!(cfgs_lib::notify::generation(&data), 40, "every generation handed out once");
    assert!(e.run(&["watch", "changes", "--after", "40", "--timeout-secs", "1"]).is_err());
}
