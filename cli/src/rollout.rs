//! `aoex cfgs rollout key` — A STAGED ROLLOUT, NODE BY NODE, WITH A HEALTH
//! GATE AND AUTOMATIC ROLLBACK. For a key-value of the estate's records that
//! may differ per node (`nodes: true`): the new value is set as one node's
//! override, the rollout waits the bake time, asks the health gate about
//! that node (by default `aoex hlth status --scope ao --node true --url
//! http://<node>:7899`: exit 0 pass, 1 warn, 2 fail), and goes on to the
//! next node. A node the gate fails puts every node done so far back to
//! what it had (its override before, else none), in reverse order, and the
//! rollout ends with exit 1 naming the node and the gate's answer. When
//! every node passed, the value becomes the estate-wide value and the
//! overrides the rollout set are taken out — one value for the estate.
//! Every write is `set key` / `reset key`'s (the permission, the audit,
//! marked `via rollout <key>`).

use std::time::Duration;

use cfgs_lib::catalogue::records_store;
use cfgs_lib::{shown, validate};
use serde_json::Value;

use super::{change_at, dry_said, find, with_via, Ctx};

/// The gate when neither --health-command nor cfgs.rollout.health-command
/// names one: hlth's verdict of the node's own agent.
pub(crate) const DEFAULT_GATE: &str = "aoex hlth status --scope ao --node true --url http://{node}:7899";

/// What one call of the gate answered.
struct Verdict {
    code: i32,
    tail: String,
}

/// THE GATE for one node: the command with `{node}` filled, run by the
/// shell; its exit code and the end of what it said.
fn gate(command: &str, node: &str, limit: Duration) -> Verdict {
    use fndn_prim::call::{Call, Outcome};
    let line = command.replace("{node}", node);
    match Call::program("sh").arg("-c").arg(&line).env("AO_ROLLOUT_NODE", node).as_caller().timeout(limit).run() {
        Outcome::Exited(o) => {
            let text = format!("{}{}", o.stdout_text(), o.stderr_text());
            let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
            Verdict { code: o.code().unwrap_or(-1), tail: tail[tail.len().saturating_sub(3)..].join(" | ") }
        }
        Outcome::TimedOut { after, .. } => Verdict { code: -1, tail: format!("{line}: no answer within {} s", after.as_secs()) },
        Outcome::Absent(e) | Outcome::Failed(e) => Verdict { code: -1, tail: format!("{line}: {e}") },
    }
}

/// The gate's command: the flag, else the setting (environment, then ao.env), else hlth's.
fn gate_command(ctx: &Ctx, flag: Option<&str>) -> String {
    flag.map(str::to_string)
        .or_else(|| std::env::var("AO_CFGS_ROLLOUT_HEALTH_COMMAND").ok())
        .or_else(|| cfgs_lib::stores::env_value(&ctx.env.ao_home.join("config").join("ao.env"), "AO_CFGS_ROLLOUT_HEALTH_COMMAND"))
        .map(|v| v.trim().trim_matches('"').to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| DEFAULT_GATE.to_string())
}

/// The longest a gate may take: one that hangs is a gate that did not pass, and the rollout stops there.
const GATE_LIMIT: Duration = Duration::from_secs(300);

/// The value a node's override holds now (None: none).
fn node_value(ctx: &Ctx, s: &cfgs_lib::Setting, key: &str, node: &str) -> Result<Option<Value>, String> {
    let file = cfgs_lib::records::file_of(&ctx.env.ao_home, ctx.env.ao_data.as_deref(), s).ok_or_else(|| format!("{}: no records file", s.key))?;
    cfgs_lib::records::get(&file, &cfgs_lib::records::path_of(s, key, Some(node))?)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rollout(ctx: &Ctx, key: &str, value: &str, nodes: &[String], bake_secs: u64, health: Option<&str>, allow_warn: bool) -> Result<(), String> {
    let s = find(ctx.cats, key)?;
    if !records_store(&s.store) || !s.nodes {
        return Err(format!("{}: a rollout goes node by node — only a key-value of the estate's records that may differ per node (`aoex cfgs help {}` says \"a node may override it\"); change it with `set key`", s.key, s.key));
    }
    if s.placeholder().is_some() && s.record_of(key).is_none() {
        let (_, n) = s.placeholder().unwrap_or_default();
        return Err(format!("{}: name the {n} — `{}`", s.key, s.key.replace(&format!("<{n}>"), &format!("<{n} id>"))));
    }
    let typed = validate(s, &Value::String(value.to_string()))?;
    let nodes: Vec<String> = nodes.iter().flat_map(|n| n.split(',')).map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
    if nodes.is_empty() {
        return Err("--nodes: name the nodes, in the order of the rollout (ao01,ao02,ao03)".into());
    }
    for n in &nodes {
        cfgs_lib::records::path_of(s, key, Some(n))?;
    }
    if let Some(d) = nodes.iter().enumerate().find_map(|(i, n)| nodes[..i].contains(n).then_some(n)) {
        return Err(format!("--nodes: {d} is named twice"));
    }
    let command = gate_command(ctx, health);
    let before: Vec<(String, Option<Value>)> = nodes.iter().map(|n| Ok((n.clone(), node_value(ctx, s, key, n)?))).collect::<Result<_, String>>()?;
    if ctx.dry {
        for (i, (n, old)) in before.iter().enumerate() {
            dry_said(&format!("step {}: {key} on node {n} {} → {}, then {bake_secs} s, then the gate `{}` (pass{})", i + 1, old.as_ref().map(shown).unwrap_or_else(|| "(estate value)".into()), shown(&typed), command.replace("{node}", n), if allow_warn { " or warn" } else { "" }));
        }
        dry_said(&format!("last: {key} = {} for the estate, the {} node override(s) taken out; a failed gate puts the nodes done back", shown(&typed), nodes.len()));
        return Ok(());
    }
    let via = format!("rollout {key}");
    with_via(&via, || {
        let mut done: Vec<&(String, Option<Value>)> = Vec::new();
        for (i, b) in before.iter().enumerate() {
            let n = &b.0;
            println!("step {}/{}: node {n}", i + 1, nodes.len());
            change_at(ctx, key, Some(typed.clone()), None, Some(n))?;
            done.push(b);
            if bake_secs > 0 {
                std::thread::sleep(Duration::from_secs(bake_secs));
            }
            let v = gate(&command, n, GATE_LIMIT);
            let pass = v.code == 0 || (allow_warn && v.code == 1);
            println!("  gate on {n}: exit {} — {}", v.code, if pass { "passed" } else { "FAILED" });
            if pass {
                continue;
            }
            // AUTOMATIC ROLLBACK: every node done, back to what it had
            for (m, old) in done.iter().rev() {
                change_at(ctx, key, old.clone(), None, Some(m))?;
            }
            return Err(format!(
                "{key}: the gate failed on node {n} (exit {}: {}) — the {} node(s) done are back to what they had; the estate value is unchanged",
                v.code,
                if v.tail.is_empty() { "no output".to_string() } else { v.tail },
                done.len()
            ));
        }
        // every node passed: one value for the estate
        change_at(ctx, key, Some(typed.clone()), None, None)?;
        for (n, _) in &before {
            change_at(ctx, key, None, None, Some(n))?;
        }
        println!("rolled out: {key} = {} for the estate after {} node(s) passed the gate", shown(&typed), nodes.len());
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gate_that_hangs_is_a_gate_that_did_not_pass() {
        let start = std::time::Instant::now();
        let v = gate("echo {node}; sleep 30", "n1", Duration::from_secs(1));
        assert!(start.elapsed() < Duration::from_secs(20), "{:?}", start.elapsed());
        assert_ne!(v.code, 0);
        assert!(v.tail.contains("no answer within 1 s"), "{}", v.tail);
        let v = gate("echo {node} $AO_ROLLOUT_NODE; exit 3", "n1", Duration::from_secs(20));
        assert_eq!((v.code, v.tail.as_str()), (3, "n1 n1"));
    }
}
