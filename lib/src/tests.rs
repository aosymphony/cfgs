use super::*;
use serde_json::json;
use std::path::{Path, PathBuf};

/// The fleet's shipped catalogues, read from the sibling checkouts when
/// they are there (a repo built alone has none — those tests then say so
/// and pass).
fn sibling(family: &str) -> Option<Catalogue> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(format!("ao-{family}")).join(CATALOGUE_REL);
    if !p.is_file() {
        eprintln!("no {} — sibling checkout absent", p.display());
        return None;
    }
    Some(discover::read(&p).unwrap_or_else(|e| panic!("{e}")))
}

const MINI: &str = r##"
family: demo
sections:
  - { id: tables, title: tables, help: h }
  - { id: engine, title: engine, help: h }
  - { id: look, title: look, help: h }
settings:
  - { key: demo.tables.max-length, section: tables, scope: user, store: user-prefs, label: l, type: int, min: 1, max: 1000, default: 40, help: h, gui: { key: k, field: maxCh, as: json } }
  - { key: demo.tables.rule, section: tables, scope: user, store: user-prefs, label: l, type: enum, values: [{value: average}, {value: maximum}], default: average, help: h, gui: { key: k2 } }
  - { key: demo.tables.sample, section: tables, scope: user, store: user-prefs, label: l, type: count, min: 1, default: 1000, help: h, gui: { key: k3 } }
  - { key: demo.look.accent, section: look, scope: instance, store: fgui-config, label: l, type: colour, default: "#7cb8ff", help: h }
  - { key: demo.look.firm, section: look, scope: instance, store: fgui-config, label: l, type: string, default: aomation, help: h }
  - { key: demo.look.auth, section: look, scope: instance, store: fgui-auth, label: l, type: enum, values: [{value: ignore}, {value: message}, {value: banner}], default: ignore, help: h }
  - { key: demo.engine.spawn, section: engine, scope: instance, store: fgui-settings, field: auto_spawn, label: l, type: bool, default: false, help: h }
  - { key: demo.engine.account, section: engine, scope: estate, store: ao-env, env: AO_DEMO_ACCOUNT, label: l, type: string, default: wfen, help: h, applies: [next-command, "restart:ao-demo.service"] }
  - { key: demo.engine.mode, section: engine, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_MODE, label: l, type: enum, values: [{value: tiny}, {value: enterprise}], default: tiny, help: h }
  - { key: demo.engine.url, section: engine, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_URL, label: l, type: url, default: "", help: h }
"##;

fn mini() -> Catalogue {
    let c = parse(MINI).unwrap();
    assert!(check(&c).is_empty(), "{:#?}", check(&c));
    c
}

#[test]
fn the_three_shipped_catalogues_pass_the_check() {
    let mut seen = 0;
    for f in ["fgui", "wfen", "pacm"] {
        if let Some(c) = sibling(f) {
            assert_eq!(c.family, f);
            assert!(!c.settings.is_empty(), "{f}");
            seen += 1;
        }
    }
    eprintln!("{seen} of 3 shipped catalogues checked");
    if let Some(w) = sibling("wfen") {
        let s = w.get("wfen.engine.service-account").expect("the service account is a setting");
        assert_eq!((s.scope.as_str(), s.store.as_str(), s.env.as_deref()), ("estate", "ao-env", Some("AO_WFEN_SERVICE_ACCOUNT")));
        assert_eq!(s.restarts(), vec!["ao-wfen.service".to_string()]);
    }
    if let Some(g) = sibling("fgui") {
        assert!(g.settings.len() >= 30, "{}", g.settings.len());
    }
}

#[test]
fn a_broken_catalogue_is_named() {
    let c = parse(
        "family: x\nsections: [{id: a, title: a}]\nsettings:\n  - {key: y.a.b, section: b, scope: user, store: user-prefs, label: l, type: int, min: 5, default: 1, help: h}\n  - {key: x.a.e, section: a, scope: estate, store: env-file, label: l, type: string, default: d, help: h, applies: [later]}\n  - {key: x.a.f, section: a, scope: instance, store: ao-env, env: AO_F, label: l, type: string, default: d, help: h}\n",
    )
    .unwrap();
    let bad = check(&c).join("\n");
    assert!(bad.contains("must start with the family"), "{bad}");
    assert!(bad.contains("section `b` is not declared"), "{bad}");
    assert!(bad.contains("names its browser copy"), "{bad}");
    assert!(bad.contains("the default is not a valid value"), "{bad}");
    assert!(bad.contains("x.a.e: store env-file names its variable"), "{bad}");
    assert!(bad.contains("x.a.e: store env-file names its file"), "{bad}");
    assert!(bad.contains("applies `later`"), "{bad}");
    assert!(bad.contains("x.a.f: an estate setting lives in an environment file"), "{bad}");
}

#[test]
fn values_are_typed_from_json_or_a_command_line() {
    let c = mini();
    let s = |k: &str| c.get(k).unwrap().clone();
    assert_eq!(validate(&s("demo.tables.max-length"), &json!("30")).unwrap(), json!(30));
    assert_eq!(validate(&s("demo.tables.max-length"), &json!(30)).unwrap(), json!(30));
    assert_eq!(validate(&s("demo.tables.sample"), &json!("ALL")).unwrap(), json!("all"));
    assert_eq!(validate(&s("demo.engine.spawn"), &json!("on")).unwrap(), json!(true));
    assert_eq!(validate(&s("demo.look.accent"), &json!("#F5A3A3")).unwrap(), json!("#f5a3a3"));
    assert_eq!(validate(&s("demo.engine.url"), &json!("")).unwrap(), json!(""));
    assert_eq!(validate(&s("demo.engine.url"), &json!("http://m:5000/api/v1/lineage")).unwrap(), json!("http://m:5000/api/v1/lineage"));
}

#[test]
fn a_bad_value_is_refused_with_what_it_may_be() {
    let c = mini();
    let s = |k: &str| c.get(k).unwrap().clone();
    let e = validate(&s("demo.tables.rule"), &json!("widest")).unwrap_err();
    assert!(e.contains("demo.tables.rule") && e.contains("average | maximum"), "{e}");
    let e = validate(&s("demo.tables.max-length"), &json!(0)).unwrap_err();
    assert!(e.contains("out of range") && e.contains("1…1000"), "{e}");
    assert!(validate(&s("demo.look.accent"), &json!("blue")).unwrap_err().contains("#rrggbb"));
    assert!(validate(&s("demo.look.firm"), &json!("")).is_err());
    assert!(validate(&s("demo.engine.url"), &json!("ftp://x")).unwrap_err().contains("http(s)"));
}

#[test]
fn the_permission_follows_the_scope() {
    let c = mini();
    let p = |k: &str| permission_for(c.get(k).unwrap());
    assert_eq!(p("demo.tables.rule"), None);
    assert_eq!(p("demo.look.firm"), Some("configure"));
    assert_eq!(p("demo.engine.spawn"), Some("configure"));
    assert_eq!(p("demo.engine.account"), Some("configure"));
    assert_eq!(p("demo.look.auth"), Some("admin-users"));
}

#[test]
fn when_a_change_counts_is_said() {
    let c = mini();
    assert_eq!(c.get("demo.engine.account").unwrap().applies_text(), "from the next command started; after a restart of ao-demo.service");
    assert_eq!(c.get("demo.tables.rule").unwrap().applies_text(), "at once");
}

fn walk(d: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(d).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

#[test]
fn preferences_are_one_private_file_per_account_and_stay_in_ao_data() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    let data = t.path().join("aodata");
    stores::set_pref(&data, "anna", "demo.tables.max-length", Some(json!(30))).unwrap();
    stores::set_pref(&data, "anna", "demo.tables.rule", Some(json!("maximum"))).unwrap();
    stores::set_pref(&data, "bob", "demo.tables.rule", Some(json!("average"))).unwrap();
    assert_eq!(stores::load_prefs(&data, "anna").get("demo.tables.max-length"), Some(&json!(30)));
    assert_eq!(stores::load_prefs(&data, "bob").len(), 1);
    stores::set_pref(&data, "anna", "demo.tables.max-length", None).unwrap();
    assert!(stores::load_prefs(&data, "anna").get("demo.tables.max-length").is_none());
    let p = stores::prefs_path(&data, "anna").unwrap();
    assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::metadata(stores::prefs_dir(&data)).unwrap().permissions().mode() & 0o777, 0o700);
    let files = walk(t.path());
    assert!(files.iter().all(|f| f.starts_with(&data)), "{files:?}");
    assert_eq!(files.len(), 2, "{files:?}");
}

#[test]
fn an_account_name_cannot_leave_the_directory() {
    assert_eq!(stores::user_file_name("anna").unwrap(), "anna.json");
    assert!(stores::user_file_name("../etc/passwd").unwrap_err().contains("cannot name"));
    assert_eq!(stores::user_file_name("a/b").unwrap(), "a_b.json");
    assert!(stores::user_file_name("").is_err());
}

#[test]
fn instance_files_keep_their_other_fields() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("config.json");
    std::fs::write(&p, r##"{"firm":"AKA","accent":"#f5a3a3","mode":"slate"}"##).unwrap();
    stores::set_json_field(&p, "border", Some(json!("strong")), json!({})).unwrap();
    assert_eq!(stores::json_field(&p, "firm"), Some(json!("AKA")));
    assert_eq!(stores::json_field(&p, "border"), Some(json!("strong")));
    stores::set_json_field(&p, "mode", None, json!({})).unwrap();
    assert_eq!(stores::json_field(&p, "mode"), None);
    let a = t.path().join("fgui-auth.toml");
    stores::write_auth_mode(&a, "banner").unwrap();
    assert_eq!(stores::auth_mode(&a).as_deref(), Some("banner"));
    assert!(stores::write_auth_mode(&a, "open").is_err());
}

#[test]
fn an_environment_file_keeps_every_other_line_and_comment() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    let home = t.path();
    std::fs::create_dir_all(home.join("config")).unwrap();
    let f = home.join("config").join("ao.env");
    let before = "# the installation's roots\nAO_HOME=/appl/ao\nAO_DATA=/dat/ao\n# AO_DEMO_ACCOUNT=commented\nexport AO_OTHER=\"a b\"\n";
    std::fs::write(&f, before).unwrap();
    let c = mini();
    let s = c.get("demo.engine.account").unwrap();
    assert_eq!(stores::env_file_path(home, s).unwrap(), f);
    // a new variable is appended, everything else stays
    stores::set_env_value(&f, "AO_DEMO_ACCOUNT", Some(&stores::env_text(&json!("bs29")).unwrap())).unwrap();
    let after = std::fs::read_to_string(&f).unwrap();
    assert_eq!(after, format!("{before}AO_DEMO_ACCOUNT=bs29\n"));
    assert_eq!(stores::env_value(&f, "AO_DEMO_ACCOUNT").as_deref(), Some("bs29"));
    // the commented line is not the value
    assert_eq!(stores::env_value(&f, "AO_OTHER").as_deref(), Some("a b"));
    // replaced in place; a later duplicate goes
    std::fs::write(&f, format!("{after}AO_DEMO_ACCOUNT=old\n")).unwrap();
    stores::set_env_value(&f, "AO_DEMO_ACCOUNT", Some("wfen")).unwrap();
    let t2 = std::fs::read_to_string(&f).unwrap();
    assert_eq!(t2.lines().filter(|l| l.starts_with("AO_DEMO_ACCOUNT=")).count(), 1, "{t2}");
    assert!(t2.contains("# AO_DEMO_ACCOUNT=commented") && t2.contains("AO_DATA=/dat/ao") && t2.contains("export AO_OTHER=\"a b\""), "{t2}");
    // reset removes the line; the comment stays
    stores::set_env_value(&f, "AO_DEMO_ACCOUNT", None).unwrap();
    assert_eq!(std::fs::read_to_string(&f).unwrap(), before);
    assert_eq!(std::fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o644);
    // an env-file setting names its own file under AO_HOME
    assert_eq!(stores::env_file_path(home, c.get("demo.engine.mode").unwrap()).unwrap(), home.join("config/demo.env"));
    // values every reader takes alike
    assert_eq!(stores::env_text(&json!("a b")).unwrap(), "\"a b\"");
    assert_eq!(stores::env_text(&json!(true)).unwrap(), "true");
    assert_eq!(stores::env_text(&json!("")).unwrap(), "\"\"");
    assert!(stores::env_text(&json!("fs:${WORK}/x")).is_err());
    assert!(stores::env_text(&json!("a\"b")).is_err());
    // no directory, no file made
    assert!(stores::set_env_value(&home.join("nodir/x.env"), "A", Some("1")).is_err());
}

#[test]
fn installed_and_fleet_catalogues_are_found_and_a_bad_one_is_named() {
    let t = tempfile::tempdir().unwrap();
    let home = t.path().join("home");
    for (fam, body) in [("demo", MINI.to_string()), ("bad", "family: bad\nsettings: [ {key: nope} ]\n".to_string())] {
        let d = home.join(fam).join("specs/configs");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("settings.yaml"), body).unwrap();
    }
    std::fs::create_dir_all(home.join("bin")).unwrap();
    let cs = installed(&home);
    assert_eq!(cs.families.len(), 1);
    assert!(cs.setting("demo.tables.rule").is_some());
    assert!(cs.problems.iter().any(|p| p.contains("bad/specs/configs/settings.yaml")), "{:?}", cs.problems);
    let fleet_root = t.path().join("fleet");
    let d = fleet_root.join("ao-demo/specs/configs");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("settings.yaml"), MINI).unwrap();
    assert_eq!(fleet(&fleet_root).families.len(), 1);
}

/// A FAMILY'S OWN DIRECTORY under config/ is made when the installation is
/// there (2026-10-21, `<family>.runs.control` in config/<family>/runs.env);
/// no installation is still refused.
#[test]
fn an_env_file_in_a_new_family_directory_is_written() {
    let t = tempfile::tempdir().unwrap();
    let no_install = t.path().join("config/pacm/runs.env");
    assert!(stores::set_env_value(&no_install, "AO_PACM_RUNS_CONTROL", Some("wfen")).unwrap_err().contains("is the installation there"));
    std::fs::create_dir_all(t.path().join("config")).unwrap();
    stores::set_env_value(&no_install, "AO_PACM_RUNS_CONTROL", Some("wfen")).unwrap();
    assert_eq!(stores::env_value(&no_install, "AO_PACM_RUNS_CONTROL").as_deref(), Some("wfen"));
}
