//! `aoex cfgs export keys` and `aoex cfgs import keys` — THE CONFIGURATION
//! AS ONE FILE: every value stored at a layer (global, a family's own, the
//! host's environment line, the estate's records and a node's override)
//! and every forced key, of the whole estate, one family's catalogue or one
//! group, written as one YAML document; read back by `import keys`, which
//! checks EVERY entry (the key known, the value valid, the layer one the key
//! has, the family known) before it writes any. The accounts' own values and
//! a GUI daemon's running switches are no part of it: they belong to the
//! accounts and to the daemons.

use std::collections::BTreeSet;
use std::path::Path;

use cfgs_lib::catalogue::{env_store, records_store};
use cfgs_lib::envlayers::{env_layered, EnvAt, EnvLayers};
use cfgs_lib::layers::{self, GLOBAL};
use cfgs_lib::{exchange, shown, validate, Setting};
use serde_json::Value;

use super::{change, change_at, dry_said, find, force, known_family, layered, record_value, selected, with_via, Ctx};

/// The values stored at a layer, of the keys selected.
fn collect(ctx: &Ctx, catalogue: Option<&str>, group: Option<&str>) -> Result<exchange::Document, String> {
    let data = ctx.env.data()?;
    let rows = selected(ctx.cats, catalogue, None, group, GLOBAL)?;
    // every family a layer may belong to: the closure's, the catalogues' and
    // every family a layer file is stored for (a value set for a family
    // the closure does not name is still part of the configuration)
    let stored = std::fs::read_dir(data).into_iter().flatten().flatten().filter(|d| layers::layer_path(data, &d.file_name().to_string_lossy()).is_file()).map(|d| d.file_name().to_string_lossy().into_owned());
    let families: BTreeSet<String> = std::iter::once(GLOBAL.to_string()).chain(ctx.deps.families().map(str::to_string)).chain(ctx.cats.families.iter().map(|(c, _)| c.family.clone())).chain(stored).collect();
    let envs = EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps };
    let mut doc = exchange::Document::new(catalogue, group);
    for (_, s) in rows {
        if layered(s) {
            for f in &families {
                if let Some(v) = layers::layer_value(data, f, s) {
                    doc.values.push(exchange::Entry::at(&s.key, if f == GLOBAL { "global" } else { "family" }, (f != GLOBAL).then_some(f.as_str()), None, v));
                }
            }
            if layers::forced(data, s) {
                doc.forced.push(s.key.clone());
            }
        } else if env_store(&s.store) {
            if let Some((v, _)) = cfgs_lib::stores::setting_env_value(&ctx.env.ao_home, s) {
                doc.values.push(exchange::Entry::at(&s.key, "host", None, None, Value::String(v)));
            }
            if env_layered(s) {
                for f in families.iter().filter(|f| *f != GLOBAL) {
                    if let Some(v) = envs.held(&EnvAt::Family(f.clone()), s) {
                        doc.values.push(exchange::Entry::at(&s.key, "family", Some(f), None, v));
                    }
                }
                if envs.forced(s) {
                    doc.forced.push(s.key.clone());
                }
            }
        } else if records_store(&s.store) {
            records(ctx, s, &mut doc);
        }
    }
    Ok(doc)
}

/// A key of the estate's records: the estate-wide value and every node's
/// override, of every record of a record key.
fn records(ctx: &Ctx, s: &Setting, doc: &mut exchange::Document) {
    let Some(file) = cfgs_lib::records::file_of(&ctx.env.ao_home, ctx.env.ao_data.as_deref(), s) else { return };
    let keys: Vec<String> = match s.placeholder() {
        None => vec![s.key.clone()],
        Some((at, _)) => {
            let prefix: Vec<String> = s.key.split('.').skip(1).take(at - 1).map(str::to_string).collect();
            match cfgs_lib::records::get(&file, &prefix) {
                Ok(Some(Value::Object(m))) => m.keys().map(|r| s.key.split('.').enumerate().map(|(i, p)| if i == at { r.as_str() } else { p }).collect::<Vec<_>>().join(".")).collect(),
                _ => Vec::new(),
            }
        }
    };
    for k in keys {
        if let Some(c) = record_value(ctx.env, s, &k, None).filter(|c| c.source.starts_with("estate")) {
            doc.values.push(exchange::Entry::at(&k, "estate", None, None, c.value));
        }
        if !s.nodes {
            continue;
        }
        let Ok(mut p) = cfgs_lib::records::path_of(s, &k, None) else { continue };
        p.pop();
        p.push("nodes".into());
        if let Ok(Some(Value::Object(nodes))) = cfgs_lib::records::get(&file, &p) {
            for n in nodes.keys() {
                if let Ok(Some(v)) = cfgs_lib::records::path_of(s, &k, Some(n)).and_then(|q| cfgs_lib::records::get(&file, &q)) {
                    doc.values.push(exchange::Entry::at(&k, "node", None, Some(n), v));
                }
            }
        }
    }
}

/// The answer of the start that did the work.
pub(crate) fn say_once(done: fndn_prim::once::Once<String>) {
    use fndn_prim::once::{Once, ALREADY};
    match done {
        Once::Done(said) => println!("{said}"),
        Once::Already(said) => {
            eprintln!("{ALREADY}");
            println!("{said}");
        }
    }
}

/// `export keys`: the document on stdout or into `--file`.
pub(crate) fn export(ctx: &Ctx, catalogue: Option<&str>, group: Option<&str>, file: Option<&Path>) -> Result<(), String> {
    let doc = collect(ctx, catalogue, group)?;
    let text = doc.to_yaml()?;
    match file.filter(|f| f.as_os_str() != "-") {
        None => print!("{text}"),
        Some(f) => {
            let said = format!("exported {} value(s) and {} forced key(s) to {}", doc.values.len(), doc.forced.len(), f.display());
            // a repeated start of a workflow step does not write over what became of the file since
            match fndn_prim::once::Work::here("cfgs export keys") {
                None => {
                    exchange::write_file(f, &text)?;
                    println!("{said}");
                }
                Some(w) => {
                    if let Some(d) = f.parent() {
                        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
                    }
                    let done = w.file(f, |new| exchange::write_file(new, &text).map(|()| said).map_err(std::io::Error::other));
                    say_once(done.map_err(|e| format!("{}: {e}", f.display()))?);
                }
            }
        }
    }
    Ok(())
}

/// `set key` ONCE for a step of a workflow run: a repeated start of the step
/// does not set back what somebody has set since. The mark is beside the
/// settings, in $AO_DATA/cfgs/once.
pub(crate) fn set_once(ctx: &Ctx, key: &str, value: &str, family: Option<&str>, set: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    let Some(w) = fndn_prim::once::Work::here(&format!("cfgs set key {key}")).filter(|_| !ctx.dry) else { return set() };
    let marks = ctx.env.data()?.join("cfgs").join("once");
    let is = || {
        let s = find(ctx.cats, key)?;
        let e = exchange::Entry::at(key, if family.is_some_and(|f| f != GLOBAL) { "family" } else { "global" }, family, None, Value::String(value.into()));
        let so = layered(s) && held(ctx, s, &e)? == Some(validate(s, &e.value)?);
        Ok::<_, String>(so.then(|| format!("{key} is {value} already")))
    };
    let done = w.state(&marks, || is().map_err(std::io::Error::other), || set().map(|()| format!("{key} = {value}")).map_err(std::io::Error::other)).map_err(|e| e.to_string())?;
    if matches!(done, fndn_prim::once::Once::Already(_)) {
        say_once(done);
    }
    Ok(())
}

/// The value stored at an entry's layer now (None: nothing stored there).
fn held(ctx: &Ctx, s: &Setting, e: &exchange::Entry) -> Result<Option<Value>, String> {
    let data = ctx.env.data()?;
    Ok(match e.layer.as_str() {
        "global" if layered(s) => layers::layer_value(data, GLOBAL, s),
        "global" | "host" => cfgs_lib::stores::setting_env_value(&ctx.env.ao_home, s).map(|(v, _)| Value::String(v)),
        "family" if layered(s) => layers::layer_value(data, e.family.as_deref().unwrap_or_default(), s),
        "family" => EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps }.held(&EnvAt::Family(e.family.clone().unwrap_or_default()), s),
        "estate" | "node" => {
            let file = cfgs_lib::records::file_of(&ctx.env.ao_home, Some(data), s);
            match (file, cfgs_lib::records::path_of(s, &e.key, e.node.as_deref())) {
                (Some(f), Ok(p)) => cfgs_lib::records::get(&f, &p)?,
                _ => None,
            }
        }
        _ => None,
    })
}

/// WHY AN ENTRY CANNOT BE WRITTEN, or its typed value: the key known, the
/// value valid, the layer one this key has, the family known.
fn check(ctx: &Ctx, e: &exchange::Entry) -> Result<Value, String> {
    let s = find(ctx.cats, &e.key)?;
    let v = validate(s, &e.value)?;
    let ok = match e.layer.as_str() {
        "global" => layered(s) || env_store(&s.store),
        "host" => env_store(&s.store),
        "family" => layered(s) || env_layered(s),
        "estate" => records_store(&s.store),
        "node" => records_store(&s.store) && s.nodes,
        other => return Err(format!("{}: layer `{other}` is none of {}", e.key, exchange::LAYERS.join(" | "))),
    };
    if !ok {
        return Err(format!("{}: it has no `{}` layer (store {})", e.key, e.layer, s.store));
    }
    match (e.layer.as_str(), e.family.as_deref(), e.node.as_deref()) {
        ("family", None | Some(""), _) => return Err(format!("{}: a family layer names its family", e.key)),
        ("family", Some(f), _) => known_family(ctx, f).map_err(|x| format!("{}: {x}", e.key))?,
        ("node", _, None | Some("")) => return Err(format!("{}: a node's override names its node", e.key)),
        ("node", _, Some(n)) => {
            cfgs_lib::records::path_of(s, &e.key, Some(n))?;
        }
        _ => {}
    }
    if records_store(&s.store) {
        cfgs_lib::records::path_of(s, &e.key, None)?;
    }
    Ok(v)
}

/// `import keys`: every entry checked first; a refusal names every entry
/// that cannot be written and nothing is written. Then each value not
/// already stored is written by the command that writes it by hand (its
/// permission, its audit line — `via import`), and the forced keys are
/// forced.
pub(crate) fn import(ctx: &Ctx, file: &Path) -> Result<(), String> {
    let text = if file.as_os_str() == "-" {
        std::io::read_to_string(std::io::stdin()).map_err(|e| format!("stdin: {e}"))?
    } else {
        std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?
    };
    let doc = exchange::Document::parse(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut bad = Vec::new();
    let mut todo = Vec::new();
    for (i, e) in doc.values.iter().enumerate() {
        match check(ctx, e) {
            Ok(v) => todo.push((e, v)),
            Err(why) => bad.push(format!("entry {}: {why}", i + 1)),
        }
    }
    for k in &doc.forced {
        match find(ctx.cats, k) {
            Ok(s) if layered(s) || env_layered(s) => {}
            Ok(s) => bad.push(format!("forced {k}: not layered (store {}) — nothing to force", s.store)),
            Err(why) => bad.push(format!("forced {k}: {why}")),
        }
    }
    if !bad.is_empty() {
        return Err(format!("{}: {} entr(y/ies) cannot be imported — nothing written:\n  {}", file.display(), bad.len(), bad.join("\n  ")));
    }
    let mut same = 0;
    let mut changes = Vec::new();
    for (e, v) in todo {
        let s = find(ctx.cats, &e.key)?;
        if held(ctx, s, e)?.is_some_and(|h| shown(&h) == shown(&v)) {
            same += 1;
            continue;
        }
        changes.push((e, v));
    }
    let data = ctx.env.data()?;
    let to_force: Vec<&String> = doc
        .forced
        .iter()
        .filter(|k| find(ctx.cats, k).map(|s| !(layers::forced(data, s) || EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps }.forced(s))).unwrap_or(false))
        .collect();
    if ctx.dry {
        for (e, v) in &changes {
            dry_said(&format!("{} = {}   ({})", e.key, shown(v), e.place()));
        }
        for k in &to_force {
            dry_said(&format!("{k}: forced (global)"));
        }
        println!("DRY RUN — {} value(s) and {} force(s) would be written, {same} already as in the file", changes.len(), to_force.len());
        return Ok(());
    }
    let via = format!("import {}", file.display());
    with_via(&via, || {
        for (e, v) in &changes {
            let fam = e.family.as_deref();
            match e.layer.as_str() {
                "global" | "host" => change(ctx, &e.key, Some(v.clone()), Some(GLOBAL))?,
                "family" => change(ctx, &e.key, Some(v.clone()), fam)?,
                "estate" => change_at(ctx, &e.key, Some(v.clone()), None, None)?,
                "node" => change_at(ctx, &e.key, Some(v.clone()), None, e.node.as_deref())?,
                _ => unreachable!("checked"),
            }
        }
        for k in &to_force {
            force(ctx, k, true)?;
        }
        Ok::<(), String>(())
    })?;
    println!("imported {} value(s) and {} force(s) from {}; {same} already as in the file", changes.len(), to_force.len(), file.display());
    Ok(())
}
