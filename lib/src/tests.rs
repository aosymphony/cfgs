use super::*;
use serde_json::json;
use std::path::{Path, PathBuf};

/// The fleet's shipped catalogues, read from the sibling checkouts when
/// they are there (a repo built alone has none — those tests then say so
/// and pass).
fn sibling(family: &str) -> Option<Catalogue> {
    let fleet = discover::fleet_root(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let p = discover::checkout_dir(&fleet, family).join(CATALOGUE_REL);
    if !p.is_file() {
        eprintln!("no {} — sibling checkout absent", p.display());
        return None;
    }
    Some(discover::read(&p).unwrap_or_else(|e| panic!("{e}")))
}

const MINI: &str = r##"
family: demo
settings:
  - { key: demo.tables.max-length, group: tables, scope: user, store: user-prefs, label: l, type: int, min: 1, max: 1000, default: 40, help: h, gui: { key: k, field: maxCh, as: json } }
  - { key: demo.tables.rule, group: tables, scope: user, store: user-prefs, label: l, type: enum, values: [{value: average}, {value: maximum}], default: average, help: h, gui: { key: k2 } }
  - { key: demo.tables.sample, group: tables, scope: user, store: user-prefs, label: l, type: count, min: 1, default: 1000, help: h, gui: { key: k3 } }
  - { key: demo.look.accent, group: appearance, scope: instance, store: guip-config, label: l, type: colour, default: "#7cb8ff", help: h }
  - { key: demo.look.firm, group: appearance, scope: instance, store: guip-config, label: l, type: string, default: aomation, help: h }
  - { key: demo.look.auth, group: appearance, scope: instance, store: guip-auth, label: l, type: enum, values: [{value: ignore}, {value: message}, {value: banner}], default: ignore, help: h }
  - { key: demo.engine.spawn, group: engines, scope: instance, store: guip-settings, field: auto_spawn, label: l, type: bool, default: false, help: h }
  - { key: demo.engine.account, group: engines, scope: estate, store: ao-env, env: AO_DEMO_ACCOUNT, label: l, type: string, default: wfen, help: h, applies: [next-command, "restart:ao-demo.service"] }
  - { key: demo.engine.mode, group: engines, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_MODE, label: l, type: enum, values: [{value: tiny}, {value: enterprise}], default: tiny, help: h }
  - { key: demo.storage.archiver, group: storage, scope: instance, store: cfgs, label: l, type: enum, values: [{value: tar-zstd}, {value: tar}, {value: zip}], default: tar-zstd, help: h }
  - { key: demo.engine.url, group: engines, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_URL, label: l, type: url, default: "", help: h }
  - { key: demo.engine.sender, group: engines, scope: estate, store: env-file, file: config/demo.env, env: AO_DEMO_SENDER, label: l, type: text, default: "", help: h }
"##;

fn mini() -> Catalogue {
    let c = parse(MINI).unwrap();
    assert!(check(&c).is_empty(), "{:#?}", check(&c));
    c
}

#[test]
fn the_three_shipped_catalogues_pass_the_check() {
    let mut seen = 0;
    for f in ["guip", "wfen", "pkgm"] {
        if let Some(c) = sibling(f) {
            assert_eq!(c.family, f);
            assert!(!c.settings.is_empty(), "{f}");
            seen += 1;
        }
    }
    eprintln!("{seen} of 3 shipped catalogues checked");
    if let Some(w) = sibling("wfen") {
        let s = w.get("wfen.engine.service-account").expect("the service account is a setting");
        assert_eq!((s.scope.as_str(), s.store.as_str(), s.env.as_deref()), ("estate", "ao-env", Some("AO_WFEN_ENGINE_SERVICE_ACCOUNT")));
        assert_eq!(s.restarts(), vec!["ao-wfen.service".to_string()]);
    }
    if let Some(g) = sibling("guip") {
        assert!(g.settings.len() >= 30, "{}", g.settings.len());
    }
}

#[test]
fn a_former_key_finds_the_renamed_setting_and_is_checked() {
    let c = parse(
        "family: x\nsettings:\n  - {key: x.install.edition, aliases: [x.edition], group: security, scope: estate, store: ao-env, env: AO_EDITION, label: l, type: string, default: d, help: h}\n",
    )
    .unwrap();
    assert!(check(&c).is_empty(), "{:?}", check(&c));
    assert_eq!(c.get("x.edition").map(|s| s.key.as_str()), Some("x.install.edition"));
    assert_eq!(c.get("x.install.edition").map(|s| s.store_field()), Some("edition".to_string()));
    let bad = parse(
        "family: x\nsettings:\n  - {key: x.a.b, aliases: [y.b, x.a.c], group: security, scope: estate, store: ao-env, env: AO_B, label: l, type: string, default: d, help: h}\n  - {key: x.a.c, group: security, scope: estate, store: ao-env, env: AO_C, label: l, type: string, default: d, help: h}\n",
    )
    .unwrap();
    let bad = check(&bad).join("\n");
    assert!(bad.contains("former key `y.b` must start with the family"), "{bad}");
    assert!(bad.contains("former key `x.a.c` names another setting"), "{bad}");
}

#[test]
fn a_key_under_the_familys_former_name_finds_the_setting_of_today() {
    let c = parse(
        "family: x\nformerly: [w]\nsettings:\n  - {key: x.tables.rows, aliases: [w.rows], group: security, scope: estate, store: ao-env, env: AO_X_ROWS, label: l, type: int, default: 1, help: h}\n",
    )
    .unwrap();
    assert!(check(&c).is_empty(), "a former key may start with the former name: {:?}", check(&c));
    assert_eq!(c.get("w.tables.rows").map(|s| s.key.as_str()), Some("x.tables.rows"));
    assert_eq!(c.get("w.rows").map(|s| s.key.as_str()), Some("x.tables.rows"));
    assert_eq!(c.key_of_today("w.tables.rows").as_deref(), Some("x.tables.rows"));
    assert!(c.get("v.tables.rows").is_none() && c.key_of_today("x.tables.rows").is_none());
    let cats = Catalogues { families: vec![(c.clone(), "x.yaml".into())], problems: vec![] };
    assert_eq!(cats.family("w").map(|c| c.family.as_str()), Some("x"), "the catalogue answers to its former name");
    assert_eq!(cats.setting("w.tables.rows").map(|s| s.key.as_str()), Some("x.tables.rows"));
    // before the rename's sweep the former name is the family's own: nothing changes
    let same = parse("family: x\nformerly: [x]\nsettings:\n  - {key: x.a.b, group: security, scope: estate, store: ao-env, env: AO_X_B, label: l, type: string, default: d, help: h}\n").unwrap();
    assert!(check(&same).is_empty(), "{:?}", check(&same));
    assert_eq!(same.get("x.a.b").map(|s| s.key.as_str()), Some("x.a.b"));
    assert!(same.key_of_today("x.a.b").is_none());
    let bad = parse("family: x\nformerly: [W-1]\nsettings: []\n").unwrap();
    assert!(check(&bad).join("\n").contains("`W-1` is no family name"));
}

#[test]
fn a_retired_family_name_is_refused_and_names_the_one_of_today() {
    let c = parse("family: x\nretired: [w]\nsettings:\n  - {key: x.tables.rows, group: security, scope: estate, store: ao-env, env: AO_X_ROWS, label: l, type: int, default: 1, help: h}\n").unwrap();
    assert!(check(&c).is_empty(), "{:?}", check(&c));
    let cats = Catalogues { families: vec![(c, "x.yaml".into())], problems: vec![] };
    assert!(cats.setting("w.tables.rows").is_none() && cats.family("w").is_none(), "a retired name answers to nothing");
    assert_eq!(cats.old_name("w.tables.rows").as_deref(), Some("`w.tables.rows` is an old name: the family w was renamed to x — use `x.tables.rows`"));
    assert_eq!(cats.old_name("w").as_deref(), Some("`w` is an old name: the family w was renamed to x — use `x`"));
    assert!(cats.old_name("x.tables.rows").is_none() && cats.old_name("wx.tables.rows").is_none());
    let bad = parse("family: x\nformerly: [w]\nretired: [w, x, W-1]\nsettings: []\n").unwrap();
    let bad = check(&bad).join("\n");
    assert!(bad.contains("`w` is refused and read") && bad.contains("`x` is refused and read") && bad.contains("`W-1` is no family name"), "{bad}");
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
    assert!(bad.contains("y.a.b: no group"), "{bad}");
    assert!(bad.contains("names its browser copy"), "{bad}");
    assert!(bad.contains("the default is not a valid value"), "{bad}");
    // no `env:` — the variable is derived from the key (AO_X_A_E), never refused
    assert!(!bad.contains("x.a.e: store env-file names its variable"), "{bad}");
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
    // `text`: a text, or empty (`string` refuses empty)
    assert_eq!(validate(&s("demo.engine.sender"), &json!("")).unwrap(), json!(""));
    assert_eq!(validate(&s("demo.engine.sender"), &json!("AO operations")).unwrap(), json!("AO operations"));
    assert!(validate(&s("demo.engine.sender"), &json!("a\nb")).is_err());
}

#[test]
fn a_map_that_lists_its_names_keeps_to_them() {
    // THE GRAPHS' NODE FIELDS (user 2026-11-04): a choice of fields, each on
    // or off — a name not listed is refused, the default is checked too
    let c = parse(
        "family: x\nsettings:\n  - {key: x.graphs.node-fields, group: appearance, scope: user, store: user-prefs, label: l, type: map, values: [{value: state}, {value: duration}], default: {state: true, duration: false}, help: h, gui: {key: k, as: json}}\n",
    )
    .unwrap();
    assert!(check(&c).is_empty(), "{:?}", check(&c));
    let s = c.get("x.graphs.node-fields").unwrap();
    assert_eq!(validate(s, &json!({"duration": "on"})).unwrap(), json!({"duration": true}));
    let e = validate(s, &json!({"colour": true})).unwrap_err();
    assert!(e.contains("`colour` is not one of its names") && e.contains("state | duration → true | false"), "{e}");
    let bad = parse(
        "family: x\nsettings:\n  - {key: x.graphs.node-fields, group: appearance, scope: user, store: user-prefs, label: l, type: map, values: [{value: state}], default: {host: true}, help: h, gui: {key: k, as: json}}\n",
    )
    .unwrap();
    assert!(check(&bad).iter().any(|p| p.contains("the default is not a valid value")), "{:?}", check(&bad));
    // a map without names takes any (the refresh windows)
    let any = parse(
        "family: x\nsettings:\n  - {key: x.general.refresh-windows, group: messages, scope: user, store: user-prefs, label: l, type: map, default: {}, help: h, gui: {key: k, as: json}}\n",
    )
    .unwrap();
    assert_eq!(validate(any.get("x.general.refresh-windows").unwrap(), &json!({"Runs": false})).unwrap(), json!({"Runs": false}));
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
    // the documents gate's bypass: an administrator's, not a configurer's
    let exempt = Setting { key: "user.account-documents.exempt".into(), ..c.get("demo.engine.account").unwrap().clone() };
    assert_eq!(permission_for(&exempt), Some("admin-users"));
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
    let documents: Vec<_> = files.iter().filter(|f| f.extension().is_some_and(|e| e == "json")).collect();
    assert_eq!(documents.len(), 2, "each beside its lock and nothing else: {files:?}");
    assert_eq!(files.len(), 4, "{files:?}");
}

/// A DOCUMENT THAT CANNOT BE UNDERSTOOD IS LEFT AS IT IS: read as empty, the
/// next change wrote its own value over everything that stood there.
#[test]
fn a_change_never_replaces_a_file_it_cannot_read() {
    let x = scratch();
    let c = mini();
    let archiver = c.get("demo.storage.archiver").unwrap();
    let firm = c.get("demo.look.firm").unwrap();
    let prefs = stores::prefs_path(&x.data, "anna").unwrap();
    let layer = layers::layer_path(&x.data, "prot");
    let global = layers::layer_path(&x.data, "ao");
    let gui = stores::guip_state_dir(&x.data, "prot").join("config.json");
    let change = |p: &Path| -> Result<(), String> {
        if p == prefs {
            stores::set_pref(&x.data, "anna", "k", Some(json!(1)))
        } else if p == global {
            layers::set_forced(&x.data, &layers::Item::Key(archiver.key.clone()), true)
        } else if p == layer {
            layers::set_layer_value(&x.data, "prot", archiver, Some(json!("zip")))
        } else {
            layers::set_layer_value(&x.data, "prot", firm, Some(json!("AKA")))
        }
    };
    for p in [&prefs, &layer, &global, &gui] {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        for torn in ["{\"values\":{\"a.b\":1", "[1,2]"] {
            std::fs::write(p, torn).unwrap();
            let e = change(p).unwrap_err();
            assert!(e.contains("nothing was changed"), "{}: {e}", p.display());
            assert_eq!(std::fs::read_to_string(p).unwrap(), torn);
        }
        // nothing in it: nothing to lose
        std::fs::write(p, "").unwrap();
        change(p).unwrap();
        assert!(std::fs::metadata(p).unwrap().len() > 2);
    }
}

/// CHANGES AT THE SAME MOMENT: every one of them is there afterwards.
#[test]
fn changes_at_the_same_moment_are_all_kept() {
    const N: usize = 8;
    let x = scratch();
    let c = mini();
    let home = x.data.join("home");
    std::fs::create_dir_all(home.join("config")).unwrap();
    let env = home.join("config/demo.env");
    let rec = home.join("config/moni/ruleset.yaml");
    let gui = stores::guip_state_dir(&x.data, "prot").join("config.json");
    let s = c.get("demo.storage.archiver").unwrap();
    let start = std::sync::Barrier::new(N);
    std::thread::scope(|t| {
        for i in 0..N {
            let (x, start, env, rec, gui) = (&x, &start, &env, &rec, &gui);
            t.spawn(move || {
                let mut own = s.clone();
                own.key = format!("demo.storage.archiver-{i}");
                start.wait();
                for n in 0..5 {
                    let k = format!("k{i}-{n}");
                    stores::set_pref(&x.data, "anna", &k, Some(json!(n))).unwrap();
                    stores::set_json_field(gui, &k, Some(json!(n)), json!({})).unwrap();
                    stores::set_env_value(env, &format!("K{i}_{n}"), Some("1")).unwrap();
                    records::set(rec, &["rules".into(), k.clone()], Some(&json!(n)), "# head\n").unwrap();
                }
                layers::set_layer_value(&x.data, "ao", &own, Some(json!("zip"))).unwrap();
                layers::set_forced(&x.data, &layers::Item::Key(own.key.clone()), true).unwrap();
            });
        }
    });
    assert_eq!(stores::load_prefs(&x.data, "anna").len(), N * 5);
    assert_eq!(serde_json::from_slice::<serde_json::Map<String, Value>>(&std::fs::read(&gui).unwrap()).unwrap().len(), N * 5);
    assert_eq!(std::fs::read_to_string(&env).unwrap().lines().count(), N * 5);
    let rules = records::get(&rec, &["rules".into()]).unwrap().unwrap();
    assert_eq!(rules.as_object().unwrap().len(), N * 5);
    let g = layers::load_layer(&x.data, "ao");
    assert_eq!((g.values.len(), g.forced.len()), (N, N));
}

/// A file an administrator closed stays closed.
#[test]
fn an_environment_file_keeps_its_mode() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(t.path().join("config")).unwrap();
    let f = t.path().join("config/demo.env");
    std::fs::write(&f, "A=1\n").unwrap();
    for mode in [0o640, 0o600, 0o664] {
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(mode)).unwrap();
        stores::set_env_value(&f, "B", Some("2")).unwrap();
        assert_eq!(std::fs::metadata(&f).unwrap().permissions().mode() & 0o777, mode);
    }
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
    let a = t.path().join("guip-auth.toml");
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
    stores::set_env_value(&f, "AO_DEMO_ACCOUNT", Some("spawn")).unwrap();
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
    let d = fleet_root.join("demo/specs/configs");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("settings.yaml"), MINI).unwrap();
    assert_eq!(fleet(&fleet_root).families.len(), 1);
}

/// A FAMILY'S OWN DIRECTORY under config/ is made when the installation is
/// there (2026-10-21, `<family>.runs.wl-launch` in config/<family>/runs.env);
/// no installation is still refused.
#[test]
fn an_env_file_in_a_new_family_directory_is_written() {
    let t = tempfile::tempdir().unwrap();
    let no_install = t.path().join("config/pkgm/runs.env");
    assert!(stores::set_env_value(&no_install, "AO_PKGM_RUNS_WL_LAUNCH", Some("spawn")).unwrap_err().contains("is the installation there"));
    std::fs::create_dir_all(t.path().join("config")).unwrap();
    stores::set_env_value(&no_install, "AO_PKGM_RUNS_WL_LAUNCH", Some("spawn")).unwrap();
    assert_eq!(stores::env_value(&no_install, "AO_PKGM_RUNS_WL_LAUNCH").as_deref(), Some("spawn"));
}

// ── the groups ──────────────────────────────────────────────────────

#[test]
fn the_group_vocabulary_is_the_sixteen_in_order() {
    assert_eq!(
        groups::ids(),
        vec!["engines", "runs", "resources", "storage", "ceph", "connections", "security", "ai", "documents", "integration", "appearance", "tables", "messages", "gates", "bench", "sales"]
    );
    assert!(groups::all().iter().all(|g| !g.help.is_empty()));
    assert_eq!(groups::rank("storage"), 3);
    assert!(groups::parse("groups: [{id: a, title: a}, {id: a, title: b}]").unwrap_err().contains("twice"));
    assert!(groups::parse("groups: [{id: A b, title: a}]").unwrap_err().contains("not a group id"));
    assert!(groups::parse("groups: [{id: a, title: ''}]").unwrap_err().contains("no title"));
}

#[test]
fn an_unknown_group_or_none_is_a_catalogue_error() {
    let c = parse("family: x\nsettings:\n  - {key: x.a.b, group: colours, scope: estate, store: ao-env, env: AO_B, label: l, type: string, default: d, help: h}\n  - {key: x.a.c, scope: estate, store: ao-env, env: AO_C, label: l, type: string, default: d, help: h}\n  - {key: x.c, group: runs, scope: estate, store: ao-env, env: AO_D, label: l, type: string, default: d, help: h}\n").unwrap();
    let bad = check(&c).join("\n");
    assert!(bad.contains("x.a.b: group `colours` is not one of engines | runs"), "{bad}");
    assert!(bad.contains("x.a.c: no group"), "{bad}");
    assert!(bad.contains("x.c: the key must be <family>.<part>.<name>"), "{bad}");
}

/// THE GATE OF THE FLEET: every shipped catalogue the sibling checkouts
/// hold passes the check — so none has a setting without a group.
#[test]
fn every_sibling_catalogue_names_a_group_for_every_setting() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cats = fleet(&root);
    for p in &cats.problems {
        eprintln!("{p}");
    }
    if cats.is_empty() && cats.problems.is_empty() {
        eprintln!("no sibling checkouts — nothing to check");
        return;
    }
    assert!(cats.problems.is_empty(), "{:#?}", cats.problems);
    for (_, s) in cats.all() {
        assert!(groups::get(&s.group).is_some(), "{}", s.key);
    }
}

// ── the layers ──────────────────────────────────────────────────────

const DEPS: &str = r#"
families:
- { family: ao, class: control, require-all: [ao, guip, wfen, wlen] }
- { family: pkct, class: substrate, require-all: [ao, pkct, guip, wfen|x, wlen] }
- { family: pkgm, class: substrate, require-all: [ao, pkct, guip, pkgm, wfen, wlen] }
- { family: prot, class: product, require-all: [ao, pkct, guip, pkgm, prot, wfen, wlen] }
- { family: ictm, class: product, require-all: [ao, ictm] }
"#;

struct Scratch {
    _t: tempfile::TempDir,
    data: PathBuf,
    deps: Deps,
}

fn scratch() -> Scratch {
    let t = tempfile::tempdir().unwrap();
    let data = t.path().join("aodata");
    std::fs::create_dir_all(&data).unwrap();
    Scratch { _t: t, data, deps: Deps::parse(DEPS).unwrap() }
}

impl Scratch {
    fn layers(&self) -> Layers<'_> {
        Layers::new(&self.data, &self.deps)
    }
}

fn at(f: &str) -> At {
    At::Layer(f.into())
}

#[test]
fn the_closure_says_who_runs_whom() {
    let d = Deps::parse(DEPS).unwrap();
    assert!(d.runs("pkgm", "pkct") && d.runs("prot", "pkct") && d.runs("prot", "pkgm"));
    assert!(!d.runs("pkct", "pkct") && !d.runs("ictm", "pkct") && !d.runs("ao", "pkct") && !d.runs("pkct", "pkgm"));
    assert_eq!(d.callers_of("pkct"), vec!["pkgm".to_string(), "prot".to_string()]);
    assert_eq!(d.class("prot"), Some("product"));
}

/// THE CHAIN, weakest to strongest: default → global → the running
/// product → the family's own → (the account); each step says its source.
#[test]
fn the_precedence_chain_global_caller_own() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let s = c.get("demo.storage.archiver").unwrap();
    let r = l.resolve(s, "pkct", None, None);
    assert_eq!((r.value.clone(), r.source.as_str()), (json!("tar-zstd"), "default"));
    l.write(s, &at("ao"), Some(&json!("tar"))).unwrap();
    let r = l.resolve(s, "pkct", None, None);
    assert_eq!((r.value.clone(), r.source.as_str()), (json!("tar"), "global"));
    // a PRODUCT's value is the default it gives the substrates it runs
    l.write(s, &at("prot"), Some(&json!("zip"))).unwrap();
    let r = l.resolve(s, "pkct", Some("prot"), None);
    assert_eq!((r.value.clone(), r.source.as_str()), (json!("zip"), "prot"));
    // outside a run: the product's value is a CANDIDATE, none is used
    let r = l.resolve(s, "pkct", None, None);
    assert_eq!((r.value.clone(), r.source.as_str()), (json!("tar"), "global"));
    assert_eq!(r.candidates, vec![layers::Candidate { family: "prot".into(), value: json!("zip") }]);
    // a family that does not run pkct is no caller
    let r = l.resolve(s, "pkct", Some("ictm"), None);
    assert_eq!(r.source, "global");
    // THE SUBSTRATE'S OWN VALUE BEATS THE PRODUCT'S
    l.write(s, &at("pkct"), Some(&json!("tar-zstd"))).unwrap();
    let r = l.resolve(s, "pkct", Some("prot"), None);
    assert_eq!((r.value.clone(), r.source.as_str()), (json!("tar-zstd"), "own"));
    assert_eq!((r.inherited.clone(), r.inherited_from.as_str()), (json!("zip"), "prot"));
    // reset to inherited: the product's again
    l.write(s, &at("pkct"), None).unwrap();
    assert_eq!(l.resolve(s, "pkct", Some("prot"), None).source, "prot");
    // the global view: ao's value, its own layer is the global one
    let r = l.resolve(s, "ao", None, None);
    assert_eq!((r.value.clone(), r.source.as_str()), (json!("tar"), "global"));
    assert!(r.candidates.is_empty());
}

const SUITES: &str = "[repo.ictm]\noffering = \"suite\"\n[repo.prot]\noffering = \"product\"\nsuite = \"ictm\"\n";

/// THE SUITE, between global and the product: its defaults for everything that runs under it, the
/// install closure not asked; nothing without a suite.
#[test]
fn the_suite_is_a_layer_between_global_and_the_product() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let s = c.get("demo.storage.archiver").unwrap();
    let run = |suite: Option<&'static str>, caller: Option<&'static str>| layers::Run { suite, caller };
    let is = |t: &str, r: layers::Run, v: &str, from: &str| {
        let r = l.resolve(s, t, r, None);
        assert_eq!((r.value, r.source.as_str()), (json!(v), from), "{t}");
    };
    l.write(s, &at("ao"), Some(&json!("tar"))).unwrap();
    l.write(s, &at("ictm"), Some(&json!("zip"))).unwrap();
    is("pkct", run(Some("ictm"), None), "zip", "suite ictm");
    is("prot", run(Some("ictm"), None), "zip", "suite ictm");
    is("pkct", run(Some("ictm"), Some("prot")), "zip", "suite ictm");
    is("pkct", run(Some("ictm"), Some("ictm")), "zip", "suite ictm");
    for r in [run(None, None), run(None, Some("prot"))] {
        is("pkct", r, "tar", "global");
    }
    is("ictm", run(Some("ictm"), None), "zip", "own");
    is("ao", run(Some("ictm"), None), "tar", "global");
    l.write(s, &at("prot"), Some(&json!("tar-zstd"))).unwrap();
    is("pkct", run(Some("ictm"), Some("prot")), "tar-zstd", "prot");
    l.write(s, &at("pkct"), Some(&json!("tar"))).unwrap();
    is("pkct", run(Some("ictm"), Some("prot")), "tar", "own");
    layers::set_forced(&x.data, &layers::Item::Key(s.key.clone()), true).unwrap();
    is("pkct", run(Some("ictm"), None), "tar", "forced");
}

/// THE MARK IS A CHOICE OF DEFAULTS, NOT A RIGHT: a setting that guards something takes no suite's value;
/// a name that is no suite, or none installed here, is left out and said.
#[test]
fn a_suite_mark_changes_nothing_that_guards() {
    let h = Host::new();
    let run = layers::Run { suite: Some("ictm"), caller: Some("ictm") };
    let mut s = h.cat.get("demo.period.start").unwrap().clone();
    h.set("ictm", "demo.period.start", json!("05:00"));
    assert_eq!(h.l().resolve(&s, "pkct", run, None).source, "suite ictm");
    for g in ["security", "gates"] {
        let was = std::mem::replace(&mut s.group, g.into());
        assert!(layers::guards(&s).is_some(), "{g}");
        s.group = was;
    }
    let mut layered = mini().get("demo.storage.archiver").unwrap().clone();
    for (k, guarded) in [("demo.api.token", true), ("demo.api.max-tokens", false), ("demo.sign.key-ref", true), ("demo.quarantine.four-eyes", true), ("demo.release.approvals.steps", true), ("demo.audit.enabled", true), ("demo.pack.encryption", true), ("demo.runs.keep-days", false), ("login.runs.keep-days", false)] {
        layered.key = k.into();
        assert_eq!(layers::guards(&layered).is_some(), guarded, "{k}");
        layers::set_layer_value(&h.s.data, "ictm", &layered, Some(json!("zip"))).unwrap();
        assert_eq!(h.s.layers().resolve(&layered, "pkct", run, None).source == "suite ictm", !guarded, "{k}");
    }
    std::fs::write(h.home.join("ao/REPOS.toml"), SUITES).unwrap();
    let deps = Deps::installed(&h.home);
    let named = |n: &str| layers::suite_named(Some(n.into()), &h.home, &deps);
    assert!(named("ictm").unwrap_err().contains("not installed here"));
    std::fs::create_dir(h.home.join("ictm")).unwrap();
    assert_eq!(named("ictm"), Ok(Some("ictm".into())));
    assert!(named("prot").unwrap_err().contains("not a suite") && named("../x").unwrap_err().contains("not a suite"));
    assert_eq!(layers::suite_named(None, &h.home, &deps), Ok(None));
}

/// A SUBSTRATE RUN BY TWO PRODUCTS takes the value of the one whose
/// command is running.
#[test]
fn two_products_each_give_their_own_value_in_their_run() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let s = c.get("demo.storage.archiver").unwrap();
    l.write(s, &at("pkgm"), Some(&json!("tar"))).unwrap();
    l.write(s, &at("prot"), Some(&json!("zip"))).unwrap();
    assert_eq!(l.resolve(s, "pkct", Some("pkgm"), None).value, json!("tar"));
    assert_eq!(l.resolve(s, "pkct", Some("prot"), None).value, json!("zip"));
    let r = l.resolve(s, "pkct", None, None);
    assert_eq!((r.value, r.candidates.len()), (json!("tar-zstd"), 2));
}

/// THE ACCOUNT ON TOP of the family layers for a per-account setting, and
/// the family's value is what a reset of the account gives.
#[test]
fn the_account_sits_on_top_of_the_family_layers() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let s = c.get("demo.tables.max-length").unwrap();
    l.write(s, &at("ao"), Some(&json!(50))).unwrap();
    l.write(s, &at("pkgm"), Some(&json!(60))).unwrap();
    assert_eq!(l.resolve(s, "pkgm", None, Some("anna")).source, "own");
    assert_eq!(l.resolve(s, "pkct", None, Some("anna")).source, "global");
    l.write(s, &At::Account("anna".into()), Some(&json!("30"))).unwrap();
    let r = l.resolve(s, "pkgm", None, Some("anna"));
    assert_eq!((r.value.clone(), r.source.as_str()), (json!(30), "account"));
    assert_eq!((r.family_value.clone(), r.family_from.as_str()), (json!(60), "own"));
    // another account: the family's value
    assert_eq!(l.resolve(s, "pkgm", None, Some("bob")).value, json!(60));
    // the account's value lives in its preferences file, as before
    assert_eq!(stores::load_prefs(&x.data, "anna").get("demo.tables.max-length"), Some(&json!(30)));
    l.write(s, &At::Account("anna".into()), None).unwrap();
    assert_eq!(l.resolve(s, "pkgm", None, Some("anna")).value, json!(60));
}

/// FOR WHOM A VALUE HOLDS (the Configuration table's `families` and
/// `accounts`): the global value for all families, a family's own for that
/// family, each family of a list its own; a family value for all accounts,
/// an account's own for that account alone, in every family. Who holds a
/// value of its own is named: the families, the accounts.
#[test]
fn families_and_accounts_a_value_holds_for() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let s = c.get("demo.tables.max-length").unwrap();
    let fams = ["ao", "pkct", "pkgm", "prot"];
    // nothing set: no family and no account holds one
    assert!(l.keep_own(s, fams).is_empty() && l.accounts_own(s).is_empty());
    // ALL families: the global value
    l.write(s, &at("ao"), Some(&json!(50))).unwrap();
    for f in ["pkct", "pkgm", "prot"] {
        assert_eq!((l.resolve(s, f, None, Some("anna")).value, l.resolve(s, f, None, Some("anna")).source), (json!(50), "global".to_string()));
    }
    // A LIST of families: one value per family's layer
    for f in ["pkct", "pkgm"] {
        l.write(s, &at(f), Some(&json!(60))).unwrap();
    }
    assert_eq!(json!(l.keep_own(s, fams)), json!([{"family": "pkct", "value": 60}, {"family": "pkgm", "value": 60}]));
    assert_eq!(l.resolve(s, "prot", None, None).value, json!(50));
    // A LIST of accounts: one value per account — any account is named, not
    // only the caller's; it holds in every family
    for a in ["anna", "bob"] {
        l.write(s, &At::Account(a.into()), Some(&json!(30))).unwrap();
    }
    assert_eq!(json!(l.accounts_own(s)), json!([{"account": "anna", "value": 30}, {"account": "bob", "value": 30}]));
    assert_eq!(stores::pref_accounts(&x.data), ["anna", "bob"]);
    for f in fams {
        assert_eq!(l.resolve(s, f, None, Some("bob")).source, "account", "{f}");
    }
    // ALL other accounts: the family's value
    assert_eq!((l.resolve(s, "pkgm", None, Some("carl")).value, l.resolve(s, "prot", None, Some("carl")).value), (json!(60), json!(50)));
    // a value that is no longer valid is not one the account holds
    stores::set_pref(&x.data, "dora", &s.key, Some(json!("many"))).unwrap();
    assert_eq!(l.accounts_own(s).len(), 2);
    // back to all accounts: the account's value removed
    l.write(s, &At::Account("bob".into()), None).unwrap();
    assert_eq!(json!(l.accounts_own(s)), json!([{"account": "anna", "value": 30}]));
    // a forced global holds for every account: none counts
    layers::set_forced(&x.data, &layers::Item::Key(s.key.clone()), true).unwrap();
    assert!(l.accounts_own(s).is_empty());
    layers::set_forced(&x.data, &layers::Item::Key(s.key.clone()), false).unwrap();
    // a setting that is not per account: no account holds one, and none is written
    let a = c.get("demo.storage.archiver").unwrap();
    assert!(l.accounts_own(a).is_empty());
    assert!(l.write(a, &At::Account("anna".into()), Some(&json!("zip"))).unwrap_err().contains("not a per-account setting"));
}

/// A FORCED GLOBAL beats every layer — the substrate's own, the product's,
/// the account's — and a set below it is refused, naming the forcing layer.
#[test]
fn a_forced_global_beats_substrate_product_and_account() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let a = c.get("demo.storage.archiver").unwrap();
    l.write(a, &at("ao"), Some(&json!("tar"))).unwrap();
    l.write(a, &at("prot"), Some(&json!("zip"))).unwrap();
    l.write(a, &at("pkct"), Some(&json!("tar-zstd"))).unwrap();
    layers::set_forced(&x.data, &layers::Item::Key(a.key.clone()), true).unwrap();
    let r = l.resolve(a, "pkct", Some("prot"), None);
    assert_eq!((r.value.clone(), r.source.as_str(), r.forced), (json!("tar"), "forced", true));
    // the lower values are still there, shown, not counted
    assert_eq!(r.own, Some(json!("tar-zstd")));
    let e = l.write(a, &at("pkct"), Some(&json!("zip"))).unwrap_err();
    assert!(e.contains("forced by global (family ao, the item)") && e.contains("configure` on ao"), "{e}");
    // the global layer itself may still change the forced value
    l.write(a, &at("ao"), Some(&json!("zip"))).unwrap();
    assert_eq!(l.resolve(a, "pkct", None, None).value, json!("zip"));
    // over an account
    let m = c.get("demo.tables.max-length").unwrap();
    l.write(m, &At::Account("anna".into()), Some(&json!(30))).unwrap();
    l.write(m, &at("ao"), Some(&json!(70))).unwrap();
    layers::set_forced(&x.data, &layers::Item::Key(m.key.clone()), true).unwrap();
    let r = l.resolve(m, "pkgm", None, Some("anna"));
    assert_eq!((r.value.clone(), r.source.as_str()), (json!(70), "forced"));
    assert!(l.write(m, &At::Account("anna".into()), Some(&json!(31))).unwrap_err().contains("forced by global"));
    // freed: the account's value again
    layers::set_forced(&x.data, &layers::Item::Key(m.key.clone()), false).unwrap();
    assert_eq!(l.resolve(m, "pkgm", None, Some("anna")).source, "account");
    // a setting that is not layered is never forced
    assert!(!layers::forced(&x.data, c.get("demo.engine.mode").unwrap()));
}

/// ONE REQUEST READS EACH FILE ONCE: a cached view resolves from what it
/// read first — a change beside it is not seen until a new view, a write
/// through it is.
#[test]
fn a_cached_view_reads_each_file_once() {
    let x = scratch();
    let c = mini();
    let m = c.get("demo.tables.max-length").unwrap();
    x.layers().write(m, &at("ao"), Some(&json!(70))).unwrap();
    let view = Layers::cached(&x.data, &x.deps);
    assert_eq!(view.resolve(m, "pkgm", None, None).value, json!(70));
    x.layers().write(m, &at("ao"), Some(&json!(71))).unwrap();
    assert_eq!(view.resolve(m, "pkgm", None, None).value, json!(70), "read once");
    assert_eq!(x.layers().resolve(m, "pkgm", None, None).value, json!(71), "a plain view reads the file");
    view.write(m, &at("ao"), Some(&json!(72))).unwrap();
    assert_eq!(view.resolve(m, "pkgm", None, None).value, json!(72), "its own write drops what it read");
}

/// FORCE AND RESET PER GROUP: forcing a group forces each layered item of
/// it; resetting a group removes a layer's values of it at once.
#[test]
fn a_whole_group_is_forced_and_reset() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let (mx, rule, firm) = (c.get("demo.tables.max-length").unwrap(), c.get("demo.tables.rule").unwrap(), c.get("demo.look.firm").unwrap());
    l.write(mx, &at("pkgm"), Some(&json!(60))).unwrap();
    l.write(rule, &at("pkgm"), Some(&json!("maximum"))).unwrap();
    l.write(firm, &at("pkgm"), Some(&json!("AKA"))).unwrap();
    layers::set_forced(&x.data, &layers::Item::Group("tables".into()), true).unwrap();
    assert_eq!(l.resolve(mx, "pkgm", None, None).source, "forced");
    assert_eq!(l.resolve(rule, "pkgm", None, None).value, json!("average"));
    assert_eq!(l.resolve(firm, "pkgm", None, None).source, "own");
    let e = l.write(rule, &at("pkgm"), Some(&json!("maximum"))).unwrap_err();
    assert!(e.contains("its group tables") && e.contains("force key --group tables --clear true"), "{e}");
    assert!(layers::set_forced(&x.data, &layers::Item::Group("colours".into()), true).is_err());
    layers::set_forced(&x.data, &layers::Item::Group("tables".into()), false).unwrap();
    assert_eq!(l.resolve(mx, "pkgm", None, None).value, json!(60));
    let done = l.reset_group(&c.settings, "tables", &at("pkgm")).unwrap();
    assert_eq!(done, vec!["demo.tables.max-length".to_string(), "demo.tables.rule".to_string()]);
    assert_eq!(l.resolve(mx, "pkgm", None, None).source, "default");
    assert_eq!(l.resolve(firm, "pkgm", None, None).source, "own", "another group is untouched");
}

/// guip-config's layer is the family's GUI file: a field absent = inherited,
/// a missing file starts empty (never filled with defaults).
#[test]
fn the_gui_file_is_the_layer_of_the_instance_look() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let firm = c.get("demo.look.firm").unwrap();
    l.write(firm, &at("ao"), Some(&json!("AKA"))).unwrap();
    let p = x.data.join("ao/guip/config.json");
    assert_eq!(stores::json_field(&p, "firm"), Some(json!("AKA")));
    assert_eq!(stores::json_field(&p, "accent"), None);
    assert_eq!(l.resolve(c.get("demo.look.accent").unwrap(), "pkgm", None, None).source, "default");
    assert_eq!(l.resolve(firm, "pkgm", None, None).source, "global");
    // not layered: refused
    assert!(layers::set_layer_value(&x.data, "pkgm", c.get("demo.engine.mode").unwrap(), Some(json!("tiny"))).unwrap_err().contains("not layered"));
}

#[test]
fn every_setting_has_a_scope_tag() {
    let c = mini();
    let tag = |k: &str| layers::scope_tag(c.get(k).unwrap());
    assert_eq!(
        [tag("demo.tables.rule"), tag("demo.look.firm"), tag("demo.storage.archiver"), tag("demo.engine.spawn"), tag("demo.look.auth"), tag("demo.engine.mode")],
        ["account", "family", "family", "instance", "estate", "host"]
    );
}

#[test]
fn a_setting_is_common_or_the_familys() {
    use layers::{view_item, ViewItem};
    let c = mini();
    for s in &c.settings {
        assert_eq!(view_item(s, GLOBAL) == ViewItem::Common, layered(s), "{}: in ao every layered one", s.key);
        assert_eq!(view_item(s, "pkct") == ViewItem::Common, layered(s), "{}: in a family the others' layered ones", s.key);
        assert_eq!(view_item(s, s.family()), ViewItem::Family, "{}: its own catalogue", s.key);
    }
    assert_eq!((ViewItem::parse("common"), ViewItem::parse("x")), (Some(ViewItem::Common), None));
}

#[test]
fn who_keeps_an_own_value_is_named_unless_the_global_one_is_forced() {
    let x = scratch();
    let l = x.layers();
    let c = mini();
    let s = c.get("demo.storage.archiver").unwrap();
    let keep = |s: &Setting| l.keep_own(s, ["ao", "pkct", "pkgm", "prot"]);
    l.write(s, &at("ao"), Some(&json!("tar"))).unwrap();
    assert!(keep(s).is_empty(), "the global value itself is no family's own");
    l.write(s, &at("pkct"), Some(&json!("zip"))).unwrap();
    assert_eq!(keep(s), vec![layers::Candidate { family: "pkct".into(), value: json!("zip") }]);
    assert!(keep(c.get("demo.engine.account").unwrap()).is_empty(), "not layered: one value");
    layers::set_forced(&x.data, &layers::Item::Key(s.key.clone()), true).unwrap();
    assert!(keep(s).is_empty(), "the forced value reaches every family");
}

#[test]
fn a_family_view_holds_its_own_the_layered_and_its_daemon_switches() {
    let c = mini();
    let v = |k: &str, f: &str| layers::in_view(c.get(k).unwrap(), f);
    assert!(v("demo.engine.mode", "ao") && v("demo.engine.mode", "demo") && !v("demo.engine.mode", "pkgm"));
    assert!(v("demo.tables.rule", "pkgm") && v("demo.look.firm", "pkgm") && v("demo.engine.spawn", "pkgm"));
    assert!(!v("demo.look.auth", "pkgm"), "the estate's policy is the global view's");
}

/// A setting's variable is derived from its key where the catalogue leaves
/// it out; a former name must differ and carry a release; a parameter is a
/// registry id.
#[test]
fn the_variable_is_derived_and_a_former_name_checked() {
    let ok = "family: ren\nsettings:\n  - { key: ren.http.max-body, group: engines, scope: estate, store: env-file, file: config/ren.env, env_legacy: {name: REN_MAX_BODY, until: v1.1.37}, parameter: max-body, label: l, type: int, default: 1, help: h }\n";
    let c = catalogue::parse(ok).unwrap();
    assert!(catalogue::check(&c).is_empty(), "{:?}", catalogue::check(&c));
    assert_eq!(c.settings[0].env_name().as_deref(), Some("AO_REN_HTTP_MAX_BODY"));
    assert_eq!(c.settings[0].legacy_env(), Some("REN_MAX_BODY"));
    let bad = "family: ren\nsettings:\n  - { key: ren.http.max-body, group: engines, scope: estate, store: env-file, file: config/ren.env, env_legacy: {name: AO_REN_HTTP_MAX_BODY, until: soon}, parameter: --Max, label: l, type: int, default: 1, help: h }\n";
    let errs = catalogue::check(&catalogue::parse(bad).unwrap()).join("\n");
    assert!(errs.contains("must be another shell name") && errs.contains("is not a release") && errs.contains("is a registry id"), "{errs}");
}

// ── the layers of an environment setting ────────────────────────────

use envlayers::{env_layered, host_bound, inherited, project, EnvAt, EnvLayers, MARK};
use std::collections::{BTreeMap, HashMap};

/// An installation: the catalogue of `demo` and the closure, as installed.
struct Host {
    s: Scratch,
    home: PathBuf,
    cat: Catalogue,
}

const ENV_MINI: &str = r##"
family: demo
settings:
  - { key: demo.period.start, group: runs, scope: estate, store: env-file, file: config/demo.env, label: l, type: string, default: "00:00", help: h, applies: [next-command] }
  - { key: demo.period.jobs, group: resources, scope: estate, store: ao-env, label: l, type: int, min: 1, max: 99, default: 4, help: h }
  - { key: demo.period.model, group: ai, scope: estate, store: env-file, file: config/demo.env, accounts: true, label: l, type: text, default: "", help: h }
  - { key: demo.period.account, group: security, scope: estate, store: env-file, file: config/demo.env, label: l, type: string, default: wfen, help: h }
  - { key: demo.period.listen, group: connections, scope: estate, store: env-file, file: config/demo.env, label: l, type: string, default: "127.0.0.1:1", help: h, applies: ["restart:ao-demo.service"] }
  - { key: demo.period.root, group: storage, scope: estate, store: env-file, file: config/demo.env, host_only: true, label: l, type: text, default: "", help: h }
"##;

impl Host {
    fn new() -> Host {
        let s = scratch();
        let home = s._t.path().join("home");
        for (p, t) in [(format!("demo/{CATALOGUE_REL}"), ENV_MINI), (format!("ao/{}", layers::DEPS_REL), DEPS), ("config/demo.env".into(), "AO_DEMO_PERIOD_START=01:00 # the host\n"), ("config/ao.env".into(), "AO_DEMO_PERIOD_JOBS=8\n")] {
            let p = home.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, t).unwrap();
        }
        let cat = parse(ENV_MINI).unwrap();
        assert!(check(&cat).is_empty(), "{:#?}", check(&cat));
        Host { s, home, cat }
    }
    fn l(&self) -> EnvLayers<'_> {
        EnvLayers { ao_home: &self.home, ao_data: &self.s.data, deps: &self.s.deps }
    }
    fn set(&self, f: &str, key: &str, v: Value) {
        self.l().write(self.cat.get(key).unwrap(), &EnvAt::Family(f.into()), Some(&v)).unwrap();
    }
    fn project(&self, target: &str, caller: Option<&str>, env: &[(&str, &str)]) -> BTreeMap<String, String> {
        let m: HashMap<String, String> = env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        project(&self.home, &self.s.data, target, caller, &|| Some("bs29".into()), &|k| m.get(k).cloned())
    }
}
use serde_json::Value;

/// EVERY SHIPPED SETTING RESOLVES AS BEFORE while no family and no account
/// holds a value: for every family as the target, alone and in a run of each
/// of its callers, the value is the file's line (else the default) and the
/// dispatcher sets no variable. Then with a value of ONE setting at one
/// family, every other setting still does.
#[test]
fn every_shipped_environment_setting_resolves_as_before_without_a_layer() {
    let root = discover::fleet_root(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let cats = fleet(&root);
    assert!(cats.problems.is_empty(), "{:#?}", cats.problems);
    let t = tempfile::tempdir().unwrap();
    let (home, data) = (t.path().join("home"), t.path().join("data"));
    std::fs::create_dir_all(home.join("config")).unwrap();
    std::fs::create_dir_all(&data).unwrap();
    let deps = Deps::fleet(&root);
    let envs: Vec<&Setting> = cats.all().map(|(_, s)| s).filter(|s| catalogue::env_store(&s.store)).collect();
    // every second setting has a line of its own in its file: an example's
    // value, else its default
    for (i, s) in envs.iter().enumerate().filter(|(i, _)| i % 2 == 0) {
        let v = s.examples.iter().filter_map(|e| validate(s, &Value::String(e.value.clone())).ok()).find(|v| stores::env_text(v).is_ok()).unwrap_or_else(|| s.default.clone());
        let Ok(t) = stores::env_text(&v) else { continue };
        stores::set_setting_env(&home, s, Some(&t)).unwrap_or_else(|e| panic!("{i} {e}"));
    }
    // the reading before there were layers
    let before = |s: &Setting| stores::setting_env_value(&home, s).and_then(|(v, _)| validate(s, &Value::String(v)).ok()).unwrap_or_else(|| s.default.clone());
    let l = EnvLayers { ao_home: &home, ao_data: &data, deps: &deps };
    let mut families: Vec<String> = deps.families().map(str::to_string).chain(cats.families.iter().map(|(c, _)| c.family.clone())).collect();
    families.sort();
    families.dedup();
    let none = |_: &str| None;
    for s in &envs {
        let was = before(s);
        for f in &families {
            let r = l.resolve(s, f, None, Some("bs29"));
            assert_eq!((&r.value, r.forced, r.candidates.len()), (&was, false, 0), "{} for {f}", s.key);
            assert!(r.source == "global" || r.source == "default", "{}: {}", s.key, r.source);
            assert_eq!(l.value(s, f, Some("prot"), None, &none), was, "{} for {f} in a run of prot", s.key);
        }
    }
    for f in &families {
        assert!(project(&home, &data, f, Some("prot"), &|| panic!("no account is asked for"), &none).is_empty(), "{f}");
    }
    // one value of one setting at one family changes that one alone
    let one = cats.all().map(|(_, s)| s).find(|s| s.key == "pkgm.runs.chain-lock-wait");
    if let Some(one) = one {
        l.write(one, &EnvAt::Family("prot".into()), Some(&json!(7))).unwrap();
        for s in envs.iter().filter(|s| s.key != one.key) {
            assert_eq!(l.resolve(s, "prot", None, None).value, before(s), "{}", s.key);
        }
        assert_eq!(l.resolve(one, "prot", None, None).value, json!(7));
        assert_eq!(l.resolve(one, "pkgm", None, None).value, before(one));
        assert_eq!(l.resolve(one, "pkgm", Some("prot"), None).value, json!(7), "a run of prot gives pkgm its value");
    }
    let n = envs.iter().filter(|s| env_layered(s)).count();
    eprintln!("{} environment settings of {} families: {n} layered, {} with one value for the host", envs.len(), families.len(), envs.len() - n);
}

#[test]
fn an_environment_setting_has_the_layers_of_every_other() {
    let h = Host::new();
    let s = h.cat.get("demo.period.start").unwrap();
    let r = |t: &str, c: Option<&str>| {
        let r = h.l().resolve(s, t, c, None);
        (shown(&r.value), r.source)
    };
    let is = |v: &str, f: &str| (v.to_string(), f.to_string());
    assert_eq!(r("pkct", Some("prot")), is("01:00", "global"), "the host's line is the global value");
    h.set("prot", "demo.period.start", json!("03:00"));
    h.set("pkgm", "demo.period.start", json!("02:00"));
    assert_eq!(r("pkct", Some("prot")), is("03:00", "prot"));
    assert_eq!(r("pkct", Some("pkgm")), is("02:00", "pkgm"));
    assert_eq!(r("pkct", None), is("01:00", "global"), "outside a run no caller's value");
    assert_eq!(h.l().resolve(s, "pkct", None, None).candidates.len(), 2);
    assert_eq!(r("pkct", Some("ictm")), is("01:00", "global"), "ictm does not run pkct");
    h.set("pkct", "demo.period.start", json!("04:00"));
    assert_eq!(r("pkct", Some("prot")), is("04:00", "own"));
    // forced: the host's value over them all; a set below is refused, a reset not
    layers::set_forced(&h.s.data, &layers::Item::Key(s.key.clone()), true).unwrap();
    assert_eq!(r("pkct", Some("prot")), is("01:00", "forced"));
    assert!(h.project("pkct", Some("prot"), &[]).is_empty(), "a forced setting is the host's line: nothing to set");
    let e = h.l().write(s, &EnvAt::Family("pkct".into()), Some(&json!("05:00"))).unwrap_err();
    assert!(e.contains("forced by global"), "{e}");
    h.l().write(s, &EnvAt::Family("pkct".into()), None).unwrap();
    layers::set_forced(&h.s.data, &layers::Item::Key(s.key.clone()), false).unwrap();
    assert_eq!(r("pkct", Some("prot")), is("03:00", "prot"), "the reset gave the running product's value back");
    layers::set_forced(&h.s.data, &layers::Item::Group("runs".into()), true).unwrap();
    assert_eq!(r("pkct", Some("prot")), is("01:00", "forced"), "its group is forced");
}

#[test]
fn an_account_has_its_own_value_only_where_the_setting_allows_it() {
    use std::os::unix::fs::PermissionsExt;
    let h = Host::new();
    let m = h.cat.get("demo.period.model").unwrap();
    let me = EnvAt::Account("bs29".into());
    h.l().write(m, &me, Some(&json!("small"))).unwrap();
    h.set("pkct", "demo.period.model", json!("large"));
    assert_eq!(h.l().resolve(m, "pkct", None, Some("bs29")).value, json!("small"));
    assert_eq!(h.l().resolve(m, "pkct", None, Some("horst")).value, json!("large"));
    assert_eq!(h.project("pkct", None, &[]).get("AO_DEMO_PERIOD_MODEL").map(String::as_str), Some("small"));
    let p = h.s.data.join("ao/cfgs/env-accounts/bs29.json");
    assert_eq!(std::fs::metadata(p).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(h.l().write(h.cat.get("demo.period.start").unwrap(), &me, Some(&json!("1"))).unwrap_err().contains("not a per-account setting"));
}

/// The accounts that hold their own value of an environment setting.
#[test]
fn the_accounts_with_an_environment_value_of_their_own_are_named() {
    let h = Host::new();
    let m = h.cat.get("demo.period.model").unwrap();
    assert!(h.l().accounts_own(m).is_empty());
    for a in ["horst", "bs29"] {
        h.l().write(m, &EnvAt::Account(a.into()), Some(&json!("small"))).unwrap();
    }
    assert_eq!(json!(h.l().accounts_own(m)), json!([{"account": "bs29", "value": "small"}, {"account": "horst", "value": "small"}]));
    assert!(h.l().accounts_own(h.cat.get("demo.period.start").unwrap()).is_empty());
}

#[test]
fn what_has_one_value_for_the_host_is_refused_a_layer() {
    let h = Host::new();
    for k in ["demo.period.account", "demo.period.listen", "demo.period.root"] {
        let s = h.cat.get(k).unwrap();
        assert!(host_bound(s).is_some(), "{k}");
        assert!(h.l().write(s, &EnvAt::Family("prot".into()), Some(&json!("x"))).unwrap_err().contains("one value for the host"), "{k}");
    }
    // written past the library, it still does not count
    let p = envlayers::env_layer_path(&h.s.data, "prot");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, r#"{"values":{"demo.period.account":"root","demo.period.jobs":500,"../x.y.z":"1"}}"#).unwrap();
    assert!(h.project("prot", None, &[]).is_empty(), "a host-bound key, a value out of range and a key of no family");
    // a file that cannot be read is an error for a writer, not an empty layer
    std::fs::write(&p, "{").unwrap();
    assert!(h.l().write(h.cat.get("demo.period.start").unwrap(), &EnvAt::Family("prot".into()), Some(&json!("1"))).is_err());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "{");
}

#[test]
fn the_dispatcher_sets_only_what_a_layer_gives() {
    let h = Host::new();
    h.set("prot", "demo.period.start", json!("03:00"));
    h.set("pkct", "demo.period.jobs", json!(2));
    let want = |v: &[(&str, &str)]| v.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
    assert_eq!(h.project("prot", None, &[]), want(&[("AO_DEMO_PERIOD_START", "03:00")]));
    assert_eq!(h.project("pkct", Some("prot"), &[]), want(&[("AO_DEMO_PERIOD_JOBS", "2"), ("AO_DEMO_PERIOD_START", "03:00")]));
    assert!(h.project("pkgm", None, &[]).is_empty());
    // a variable given to the call wins; one that repeats the host's line does not
    assert_eq!(h.project("pkct", None, &[("AO_DEMO_PERIOD_JOBS", "5")]), want(&[]));
    assert_eq!(h.project("pkct", None, &[("AO_DEMO_PERIOD_JOBS", "8")]), want(&[("AO_DEMO_PERIOD_JOBS", "2")]));
    // what a dispatcher above set for prot is not taken for the caller's
    let mark = r#"{"AO_DEMO_PERIOD_START":"03:00"}"#;
    let above = [("AO_DEMO_PERIOD_START", "03:00"), (MARK, mark)];
    let m: HashMap<&str, &str> = above.into_iter().collect();
    assert_eq!(inherited(&|k| m.get(k).map(|v| v.to_string())), ["AO_DEMO_PERIOD_START"]);
    let s = h.cat.get("demo.period.start").unwrap();
    assert_eq!(h.l().value(s, "pkgm", None, None, &|k| m.get(k).map(|v| v.to_string())), json!("01:00"), "pkgm's is the host's");
    let m: HashMap<&str, &str> = [("AO_DEMO_PERIOD_START", "09:00"), (MARK, mark)].into_iter().collect();
    assert!(inherited(&|k| m.get(k).map(|v| v.to_string())).is_empty(), "changed since: the caller's own");
    assert_eq!(h.l().value(s, "pkgm", None, None, &|k| m.get(k).map(|v| v.to_string())), json!("09:00"));
}

/// A SECRET BY REFERENCE (type `secret-ref`): every scheme of the fleet's
/// reference grammar is taken as written, empty means none, a value that is
/// the secret itself is refused — and the refusal never repeats it.
#[test]
fn a_secret_ref_takes_a_reference_and_refuses_the_secret() {
    let c = parse(r##"
family: demo
settings:
  - { key: demo.alerts.credential, group: security, scope: estate, store: ao-env, env: AO_DEMO_ALERTS_CREDENTIAL, label: l, type: secret-ref, default: "", help: h, examples: [{value: "safe://bao/kv/ao/demo#token"}] }
"##).unwrap();
    assert!(check(&c).is_empty(), "{:#?}", check(&c));
    let s = c.get("demo.alerts.credential").unwrap();
    for r in ["", "env:AM_TOKEN", "file:/etc/ao/am.token", "vault:bao/kv/ao/am#token", "credential:am", "safe://bao/kv/ao/demo#token", "  env:AM_TOKEN  "] {
        assert_eq!(validate(s, &json!(r)).unwrap(), json!(r.trim()), "{r}");
    }
    assert_eq!(validate(s, &Value::Null).unwrap(), json!(""));
    let e = validate(s, &json!("hunter2-plain-secret")).unwrap_err();
    assert!(e.contains("by reference, never as its value") && !e.contains("hunter2"), "{e}");
    let e = validate(s, &json!("ldap:cn=admin,secret=hunter2")).unwrap_err();
    assert!(e.contains("`ldap:` is no reference scheme") && !e.contains("hunter2"), "{e}");
    assert!(validate(s, &json!("file:relative/path")).unwrap_err().contains("absolute"));
    assert!(validate(s, &json!("env:not a name")).unwrap_err().contains("not an environment variable name"));
    assert!(validate(s, &json!(42)).unwrap_err().contains("not a reference"));
    assert!(allowed(s).contains("safe://<backend>/<path>#<field>") && allowed(s).contains("or empty"));
    // a default that is a plain secret fails the catalogue's check
    let bad = parse("family: demo\nsettings:\n  - { key: demo.alerts.token, group: security, scope: estate, store: ao-env, env: AO_DEMO_T, label: l, type: secret-ref, default: \"s3cr3t\", help: h }\n").unwrap();
    assert!(check(&bad).iter().any(|p| p.contains("the default is not a valid value")), "{:#?}", check(&bad));
}
