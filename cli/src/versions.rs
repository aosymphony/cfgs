//! `aoex cfgs list versions` and `aoex cfgs rollback change` — VERSIONS AND
//! ROLLBACK FROM THE AUDIT CHAIN. Every change cfgs made is a numbered line
//! of the hash-chained audit (`$AO_DATA/state/cfgs/audit.jsonl`) with the
//! value before and after; version N is the configuration right after line
//! N (version 0: before the first change). `rollback change --to N` puts
//! back, for every key-value and layer changed after line N, the value it
//! had before its first change after N — each one checked and written as
//! `set key` / `reset key` / `force key` write it (the permission, an audit
//! line marked `via rollback to N`). What cannot be put back is named and
//! left: a GUI daemon's switch (its value before is not recorded) and the
//! conversions of `migrate units | envs`.

use std::collections::BTreeMap;

use cfgs_lib::audit::Change;
use cfgs_lib::layers::GLOBAL;
use cfgs_lib::{shown, validate};
use serde_json::{json, Value};

use super::{change, change_account, change_at, dry_said, find, force, with_via, Ctx};

/// Why a change cannot be put back, or None.
fn not_reversible(c: &Change) -> Option<&'static str> {
    match (c.action.as_str(), c.layer.as_str()) {
        ("migrate-units" | "migrate-envs", _) => Some("a conversion of `migrate` — run it again instead"),
        (_, "daemon") => Some("a GUI daemon's switch: its value before is not recorded"),
        ("set" | "reset", "global" | "family" | "account" | "host" | "estate" | "node") => None,
        ("force" | "unforce", "global") => None,
        _ => Some("not a change cfgs can write back"),
    }
}

/// The audit, numbered from 1, its chain checked.
fn numbered(ctx: &Ctx) -> Result<Vec<(usize, Change)>, String> {
    let data = ctx.env.data()?;
    cfgs_lib::audit::verify(data).map_err(|e| format!("the audit {}: {e} — versions are read from an unbroken chain only", cfgs_lib::audit::path(data).display()))?;
    Ok(cfgs_lib::audit::read(data, None, None).into_iter().enumerate().map(|(i, c)| (i + 1, c)).collect())
}

/// `list versions`: every change with its number, the newest last; with
/// --key only that key's.
pub(crate) fn list(ctx: &Ctx, key: Option<&str>, as_json: bool) -> Result<(), String> {
    let rows: Vec<(usize, Change)> = numbered(ctx)?.into_iter().filter(|(_, c)| key.is_none_or(|k| c.key == k)).collect();
    if as_json {
        let v: Vec<Value> = rows.iter().map(|(n, c)| json!({ "version": n, "change": c, "reversible": not_reversible(c).is_none(), "why_not": not_reversible(c) })).collect();
        println!("{}", serde_json::to_string_pretty(&json!({ "versions": v })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if rows.is_empty() {
        println!("no change recorded{} — version 0 is all there is", key.map(|k| format!(" of {k}")).unwrap_or_default());
        return Ok(());
    }
    for (n, c) in &rows {
        let at = if c.family.is_empty() { c.layer.clone() } else { format!("{} {}", c.layer, c.family) };
        let back = not_reversible(c).map(|w| format!("   [not reversible: {w}]")).unwrap_or_default();
        println!("{n:>5}  {}  {:<12} {:<8} {:<36} {:<14} {} → {}{back}", c.ts, c.account, c.action, c.key, at, shown(&c.old), shown(&c.new));
    }
    println!("`aoex cfgs rollback change --to <n>` puts back what changed after version n");
    Ok(())
}

/// One value to put back: the change it undoes, the value to write (None: reset).
struct Restore {
    first: Change,
    value: Option<Value>,
    changes: usize,
}

/// `rollback change --to N [--key K]`.
pub(crate) fn rollback(ctx: &Ctx, to: usize, key: Option<&str>) -> Result<(), String> {
    let rows = numbered(ctx)?;
    if to > rows.len() {
        return Err(format!("--to {to}: the audit holds {} change(s) — `aoex cfgs list versions` numbers them", rows.len()));
    }
    let after: Vec<&Change> = rows.iter().filter(|(n, c)| *n > to && key.is_none_or(|k| c.key == k)).map(|(_, c)| c).collect();
    if after.is_empty() {
        println!("nothing changed after version {to}{} — nothing to put back", key.map(|k| format!(" for {k}")).unwrap_or_default());
        return Ok(());
    }
    // the FIRST change after N of each key-value at its layer holds the value to put back
    let mut order: Vec<(String, String, String)> = Vec::new();
    let mut by: BTreeMap<(String, String, String), Restore> = BTreeMap::new();
    let mut skipped = Vec::new();
    for c in &after {
        if let Some(why) = not_reversible(c) {
            skipped.push(format!("{} ({} {}): {why}", c.key, c.action, c.layer));
            continue;
        }
        // a force and a value at the global layer are two things to put back
        let what = if matches!(c.action.as_str(), "force" | "unforce") { "force" } else { c.layer.as_str() };
        let id = (c.key.clone(), what.to_string(), c.family.clone());
        match by.get_mut(&id) {
            Some(r) => r.changes += 1,
            None => {
                order.push(id.clone());
                let value = if c.old.is_null() { None } else { Some(c.old.clone()) };
                by.insert(id, Restore { first: (*c).clone(), value, changes: 1 });
            }
        }
    }
    // THE ORDER OF THE WRITES: a force to lift first (a value below it would
    // be refused), the values, a force to set again last
    order.sort_by_key(|id| {
        let r = &by[id];
        match (id.1.as_str(), r.value.as_ref().and_then(Value::as_bool)) {
            ("force", Some(true)) => 2,
            ("force", _) => 0,
            _ => 1,
        }
    });
    // EVERY VALUE CHECKED FIRST: a key no longer known, a value its catalogue
    // no longer takes — nothing is written
    let mut bad = Vec::new();
    for id in &order {
        let r = &by[id];
        if matches!(r.first.action.as_str(), "force" | "unforce") {
            continue;
        }
        match find(ctx.cats, &r.first.key) {
            Ok(s) => {
                if let Some(v) = &r.value {
                    if let Err(e) = validate(s, v) {
                        bad.push(e);
                    }
                }
            }
            Err(e) => bad.push(e),
        }
    }
    if !bad.is_empty() {
        return Err(format!("version {to} cannot be put back — nothing written:\n  {}", bad.join("\n  ")));
    }
    if ctx.dry {
        for id in &order {
            let r = &by[id];
            let at = if r.first.family.is_empty() { r.first.layer.clone() } else { format!("{} {}", r.first.layer, r.first.family) };
            dry_said(&format!("{} back to {}   ({at}; {} change(s) after version {to})", r.first.key, r.value.as_ref().map(shown).unwrap_or_else(|| "(not set)".into()), r.changes));
        }
        for s in &skipped {
            println!("  not put back: {s}");
        }
        println!("DRY RUN — {} value(s) would be put back to version {to}", order.len());
        return Ok(());
    }
    let via = format!("rollback to {to}");
    with_via(&via, || {
        for id in &order {
            let r = &by[id];
            let c = &r.first;
            let fam = (!c.family.is_empty()).then_some(c.family.as_str());
            match (c.action.as_str(), c.layer.as_str()) {
                ("force" | "unforce", _) => force(ctx, &c.key, r.value.as_ref().and_then(Value::as_bool).unwrap_or(false))?,
                (_, "global" | "host") => change(ctx, &c.key, r.value.clone(), Some(GLOBAL))?,
                (_, "family") => change(ctx, &c.key, r.value.clone(), fam)?,
                (_, "account") => change_account(ctx, &c.key, r.value.clone(), &c.family, None, None)?,
                (_, "estate") => change_at(ctx, &c.key, r.value.clone(), None, None)?,
                (_, "node") => change_at(ctx, &c.key, r.value.clone(), None, fam)?,
                _ => unreachable!("reversible"),
            }
        }
        Ok::<(), String>(())
    })?;
    for s in &skipped {
        println!("  not put back: {s}");
    }
    println!("put back {} value(s) to version {to}; each in the audit (via rollback to {to})", order.len());
    Ok(())
}
