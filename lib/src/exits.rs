//! THE ATTACHMENTS OF USER EXITS (ao-ao/docs/md/user-exits.md §4.2, the
//! basic model).
//!
//! An attachment says: at this exit point, under these conditions, run
//! this activity with these parameters. Exactly one of
//!
//! - `run:` — one `aoex <family> <activity> …` line, no shell;
//! - `policy:` — a stored command, `<family> <name>` (runs as `aoex
//!   <family> <name>`);
//! - `card:` — a card, `<family> <card>`, with `params:` as its flags.
//!
//! THE LAYERS (store `cfgs`, the Configuration precedence): global
//! `$AO_HOME/config/ao/exits.yaml` < product `$AO_HOME/config/<product>/
//! exits.yaml` (the family whose run reached a substrate's point) < family
//! `$AO_HOME/config/<family>/exits.yaml`. A higher layer's attachment of
//! the same `name` REPLACES the lower one; `off: true` with a `name`
//! switches it off; a global `forced: true` cannot be replaced or switched
//! off. Unlike a notifier route, ALL MATCHING ATTACHMENTS FIRE, in the
//! order global → product → family, then by name. A point pattern
//! (`*.restore.before`) is allowed in the global layer only.
//!
//! The point catalogue is prvd's (`prvd_manifest::exits`); this module
//! knows a point only by its id, so it depends on no family.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::layers::{Deps, GLOBAL};

/// The deepest an exit may nest: an exit's own run reaching a point fires
/// that point's exits one level deeper; past this depth nothing fires.
pub const MAX_DEPTH: u32 = 3;

/// What a layer's file holds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExitsFile {
    /// the global layer's switch of the expert option: `off` — no script exit runs in the estate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scripts: Option<String>,
    pub attachments: Vec<Attachment>,
}

/// The conditions: a conjunction of the fields given; a field not given
/// matches anything. Globs (`*`, `?`) over the call.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct When {
    /// the call's parameter policy (`--policy P`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub policies: Vec<String>,
    /// the call's command (`prot restore*`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
    /// global layer: the families whose points it takes
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub families: Vec<String>,
    /// at after / failed: ok · failed · vetoed
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outcome: Vec<String>,
    /// context fields (`target: "/srv/*"`), exact or glob
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
    /// the account that made the call (globs)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<String>,
    /// a role the calling account holds (globs)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
    /// WHEN in time: `always` · `in-hours` · `out-of-hours` — inside or
    /// outside the hours of `calendar`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// the workflow engine's timeframe (its windows are the hours) or
    /// calendar (its days are) that `window` is judged on
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar: Option<String>,
}

/// The values of `when.window`.
pub const WINDOWS: &[&str] = &["always", "in-hours", "out-of-hours"];

impl When {
    pub fn is_empty(&self) -> bool {
        *self == When::default()
    }

    /// THE TIME CONDITION: the calendar whose hours decide and whether the
    /// moment must be inside them (`in-hours`) or outside (`out-of-hours`);
    /// None = no time condition (`always`, or none given).
    pub fn hours(&self) -> Option<(&str, bool)> {
        match (self.window.as_deref(), self.calendar.as_deref()) {
            (Some("in-hours"), Some(c)) => Some((c, true)),
            (Some("out-of-hours"), Some(c)) => Some((c, false)),
            _ => None,
        }
    }
}

/// A `before` exit that cannot run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnError {
    /// treat it as a veto (the default at a veto point: fail closed)
    Block,
    /// go on with a warning
    Continue,
}

/// One attachment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Attachment {
    pub name: String,
    /// the point id, or (global layer) a glob over ids
    #[serde(skip_serializing_if = "String::is_empty")]
    pub point: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    /// the card's parameters (`card:` only): NAME → value, `${AO_EXIT_…}` resolved
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "When::is_empty")]
    pub when: When,
    /// sync (async is not built yet)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_error: Option<OnError>,
    /// the account it runs as (recorded; enforced with the engine's firing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// switches the lower layer's attachment of this name off
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// global only: no lower layer replaces it or switches it off
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub forced: bool,
    /// THE ATTACHMENT'S OWN VETO: at a `before` point the family did not
    /// declare a veto point, a non-zero exit of this attachment refuses the
    /// call all the same (always four eyes: it can stop work)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub veto: bool,
    /// THE EXPERT OPTION: a shell or Python program instead of an activity
    /// (always four eyes; it runs only under the limits and in the sandbox)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<Script>,
    /// a script exit's resource caps
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
    /// a script exit's sandbox
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox: Option<Sandbox>,
    /// how long one attempt may take (`90s`, `15m` the default, `1h` at most)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
    /// further attempts after one that failed or could not run (default 0, at most 5)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retries: Option<u32>,
    /// FOUR EYES: a second account must approve it before it fires (set
    /// when it is attached: a veto or destructive point, a forced one)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub four_eyes: bool,
    /// the account that attached it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker: Option<String>,
    /// the account that approved it (never the maker), when, and the
    /// fingerprint of what was approved: a record changed since is pending again
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approved_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approved_of: Option<String>,
}

/// A SCRIPT EXIT'S PROGRAM: `file` (a path; `$AO_HOME` resolved) or an
/// inline `body`, and the SHA-256 of the content that was approved — a
/// content that differs does not run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Script {
    /// sh | python | powershell
    pub lang: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 64 hex digits
    pub sha256: String,
}

/// The languages of a script exit.
pub const SCRIPT_LANGS: &[&str] = &["sh", "python", "powershell"];

/// A SCRIPT EXIT'S CAPS (the defaults: 1 CPU, 256MiB, 32 tasks, 1MiB of
/// output); `timeout` here is the attachment's `timeout` under its design name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
    /// CPUs (0.1 to 16)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<f64>,
    /// `256MiB`, `1GiB` (16MiB to 16GiB)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
    /// processes and threads (1 to 4096)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks: Option<u32>,
    /// the most output read from it (`1MiB`; at most 64MiB)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}

/// A SCRIPT EXIT'S SANDBOX: `network: none` is the only one built (the
/// script sees a loopback of its own and nothing else).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sandbox {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    /// what it may write: `scratch` (its scratch directory) and nothing else
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub write: Vec<String>,
    /// what it is handed to read: `context` (the context file)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub read: Vec<String>,
}

/// `256MiB` · `1GiB` · `4096B` → bytes: the fleet's one size form, always with a unit.
fn limit_bytes(s: &str) -> Option<u64> {
    fndn_prim::value::Bytes::parse(s).ok().map(|b| b.get())
}

/// The caps a script exit runs under, resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct Caps {
    pub timeout_secs: u64,
    /// percent of one CPU
    pub cpu_percent: u32,
    pub memory_bytes: u64,
    pub tasks: u32,
    pub output_bytes: u64,
}

/// The longest one attempt of an exit may take.
pub const MAX_TIMEOUT_SECS: u64 = 3600;
/// The default of `timeout`.
pub const DEFAULT_TIMEOUT_SECS: u64 = 15 * 60;
/// The most `retries` an attachment may ask for.
pub const MAX_RETRIES: u32 = 5;

/// `90s` · `15m` · `1h` · `600` (seconds) → seconds.
pub fn duration_secs(s: &str) -> Option<u64> {
    let s = s.trim();
    let (n, mul) = match s.chars().last()? {
        's' => (&s[..s.len() - 1], 1),
        'm' => (&s[..s.len() - 1], 60),
        'h' => (&s[..s.len() - 1], 3600),
        _ => (s, 1),
    };
    n.trim().parse::<u64>().ok().and_then(|n| n.checked_mul(mul))
}

/// Where an attachment stands with its second pair of eyes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Approval {
    /// it needs none
    NotNeeded,
    /// approved by this account, unchanged since
    Approved(String),
    /// waiting for a second account — why (never approved; changed since)
    Pending(String),
}

/// A lowercase kebab name.
fn kebab(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b[0].is_ascii_lowercase() && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-') && !s.ends_with('-')
}

/// A glob over a string (`*` any run, `?` one character).
pub fn glob(pattern: &str, s: &str) -> bool {
    fn m(p: &[char], s: &[char]) -> bool {
        match (p.first(), s.first()) {
            (None, None) => true,
            (Some('*'), _) => m(&p[1..], s) || (!s.is_empty() && m(p, &s[1..])),
            (Some('?'), Some(_)) => m(&p[1..], &s[1..]),
            (Some(a), Some(b)) if a == b => m(&p[1..], &s[1..]),
            _ => false,
        }
    }
    m(&pattern.chars().collect::<Vec<_>>(), &s.chars().collect::<Vec<_>>())
}

/// The characters a `run:` line may not hold: it is one call, never a shell line.
const SHELL: &[&str] = &["|", ";", "&", ">", "<", "`", "$(", "\n"];

impl Attachment {
    /// What is attached, for a person: `run aoex …` · `policy F N` · `card F C`.
    pub fn what(&self) -> String {
        match (&self.run, &self.policy, &self.card) {
            _ if self.script.is_some() => {
                let s = self.script.as_ref().unwrap();
                format!("script {} {}", s.lang, s.file.as_deref().unwrap_or("(inline)"))
            }
            (Some(r), _, _) => format!("run {r}"),
            (_, Some(p), _) => format!("policy {p}"),
            (_, _, Some(c)) => format!("card {c}"),
            _ if self.off => "off".into(),
            _ => "nothing".into(),
        }
    }

    /// The fingerprint of WHAT IT DOES (FNV-1a over the record without its
    /// maker and approval): an approval holds for exactly this content. It
    /// notices a change, it is no signature — whoever may write the file
    /// may write an approval; the file's rights and the access check of
    /// `exits attach | approve` are what guard it.
    pub fn fingerprint(&self) -> String {
        let mut bare = self.clone();
        (bare.maker, bare.approved_by, bare.approved_at, bare.approved_of) = (None, None, None, None);
        let text = serde_json::to_string(&bare).unwrap_or_default();
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in text.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{h:016x}")
    }

    /// Its second pair of eyes.
    pub fn approval(&self) -> Approval {
        if self.off || (!self.four_eyes && !self.veto && self.script.is_none()) {
            return Approval::NotNeeded;
        }
        match (&self.approved_by, &self.approved_of) {
            (Some(by), _) if Some(by) == self.maker.as_ref() => Approval::Pending(format!("approved by its maker {by} — a second account approves")),
            (Some(by), Some(of)) if *of == self.fingerprint() => Approval::Approved(by.clone()),
            (Some(_), _) => Approval::Pending("changed since it was approved".into()),
            _ => Approval::Pending(format!("attached by {} — a second account approves it (exits approve)", self.maker.as_deref().unwrap_or("?"))),
        }
    }

    /// The timeout of one attempt (`timeout`, else a script's `limits.timeout`).
    pub fn timeout_secs(&self) -> u64 {
        let own = self.timeout.as_deref().or(self.limits.as_ref().and_then(|l| l.timeout.as_deref()));
        own.and_then(duration_secs).unwrap_or(DEFAULT_TIMEOUT_SECS).min(MAX_TIMEOUT_SECS)
    }

    /// The caps of a script exit.
    pub fn caps(&self) -> Caps {
        let l = self.limits.clone().unwrap_or_default();
        Caps {
            timeout_secs: self.timeout_secs(),
            cpu_percent: (l.cpu.unwrap_or(1.0) * 100.0).round() as u32,
            memory_bytes: l.memory.as_deref().and_then(limit_bytes).unwrap_or(256 << 20),
            tasks: l.tasks.unwrap_or(32),
            output_bytes: l.output.as_deref().and_then(limit_bytes).unwrap_or(1 << 20),
        }
    }

    /// THE RULES OF ONE ATTACHMENT in the layer `layer` (`ao` = global):
    /// every problem, empty = valid.
    pub fn validate(&self, layer: &str) -> Vec<String> {
        let mut e = Vec::new();
        let n = &self.name;
        if !kebab(n) {
            e.push(format!("attachment `{n}`: a name is lowercase kebab (scan-before-restore)"));
        }
        if self.forced && layer != GLOBAL {
            e.push(format!("attachment `{n}`: forced is the global layer's (config/ao/exits.yaml)"));
        }
        if self.off {
            return e;
        }
        if self.point.is_empty() {
            e.push(format!("attachment `{n}`: `point` is required"));
        } else if self.point.contains(['*', '?']) {
            if layer != GLOBAL {
                e.push(format!("attachment `{n}`: a point pattern ({}) is the global layer's only", self.point));
            }
        } else {
            let w: Vec<&str> = self.point.split('.').collect();
            if w.len() < 3 || w.iter().any(|x| !kebab(x)) {
                e.push(format!("attachment `{n}`: point `{}` is not <family>.<activity>.<moment>", self.point));
            }
        }
        if self.veto && !self.off && !self.point.ends_with("before") {
            e.push(format!("attachment `{n}`: veto is for a `before` point ({} is none): only what has not happened yet can be refused", self.point));
        }
        let count = [self.run.is_some(), self.policy.is_some(), self.card.is_some(), self.script.is_some()].iter().filter(|x| **x).count();
        if count != 1 {
            e.push(format!("attachment `{n}`: exactly one of run, policy, card, script ({count} given)"));
        }
        if let Some(sc) = &self.script {
            if !SCRIPT_LANGS.contains(&sc.lang.as_str()) {
                e.push(format!("attachment `{n}`: script.lang `{}` is sh | python | powershell", sc.lang));
            }
            if sc.file.is_some() == sc.body.is_some() {
                e.push(format!("attachment `{n}`: a script is `file` or an inline `body`, one of them"));
            }
            if sc.sha256.len() != 64 || !sc.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
                e.push(format!("attachment `{n}`: script.sha256 is the SHA-256 of the approved content (64 lowercase hex digits)"));
            }
            if !self.four_eyes {
                e.push(format!("attachment `{n}`: a script exit needs four eyes (four_eyes: true — attach it with `exits attach`)"));
            }
            if self.timeout.is_none() && self.limits.as_ref().and_then(|l| l.timeout.as_ref()).is_none() {
                e.push(format!("attachment `{n}`: a script exit names its timeout (at most 1h)"));
            }
            if self.timeout.is_some() && self.limits.as_ref().is_some_and(|l| l.timeout.is_some()) {
                e.push(format!("attachment `{n}`: timeout and limits.timeout are one thing — give one"));
            }
            if let Some(net) = self.sandbox.as_ref().and_then(|x| x.network.as_deref()) {
                if net != "none" {
                    e.push(format!("attachment `{n}`: sandbox.network `{net}` — only none is built"));
                }
            }
            if let Some(sb) = &self.sandbox {
                if sb.write.iter().any(|w| w != "scratch") {
                    e.push(format!("attachment `{n}`: sandbox.write is [scratch] — a script writes nowhere else"));
                }
                if sb.read.iter().any(|w| w != "context") {
                    e.push(format!("attachment `{n}`: sandbox.read is [context]"));
                }
            }
        } else if self.limits.is_some() || self.sandbox.is_some() {
            e.push(format!("attachment `{n}`: limits and sandbox are a script exit's"));
        }
        if let Some(l) = &self.limits {
            if let Some(t) = &l.timeout {
                if !duration_secs(t).is_some_and(|x| (1..=MAX_TIMEOUT_SECS).contains(&x)) {
                    e.push(format!("attachment `{n}`: limits.timeout `{t}` is a duration of at most 1h (90s, 15m, 1h)"));
                }
            }
            if l.cpu.is_some_and(|c| !(0.1..=16.0).contains(&c)) {
                e.push(format!("attachment `{n}`: limits.cpu is 0.1 to 16"));
            }
            if let Some(m) = &l.memory {
                if !limit_bytes(m).is_some_and(|b| ((16 << 20)..=(16u64 << 30)).contains(&b)) {
                    e.push(format!("attachment `{n}`: limits.memory `{m}` is 16MiB to 16GiB (256MiB)"));
                }
            }
            if l.tasks.is_some_and(|t| !(1..=4096).contains(&t)) {
                e.push(format!("attachment `{n}`: limits.tasks is 1 to 4096"));
            }
            if let Some(o) = &l.output {
                if !limit_bytes(o).is_some_and(|b| (1..=(64u64 << 20)).contains(&b)) {
                    e.push(format!("attachment `{n}`: limits.output `{o}` is at most 64MiB (1MiB)"));
                }
            }
        }
        if let Some(r) = &self.run {
            if let Some(c) = SHELL.iter().find(|c| r.contains(**c)) {
                e.push(format!("attachment `{n}`: run is one `aoex <family> <activity> …` call, no shell — `{}` refused", c.escape_debug()));
            }
            match split_words(r) {
                Ok(w) if w.len() >= 3 && w[0] == "aoex" && kebab(&w[1]) => {}
                Ok(_) => e.push(format!("attachment `{n}`: run is `aoex <family> <activity> …` (got `{r}`)")),
                Err(x) => e.push(format!("attachment `{n}`: run: {x}")),
            }
        }
        for (k, v) in [("policy", &self.policy), ("card", &self.card)] {
            if let Some(v) = v {
                let w: Vec<&str> = v.split_whitespace().collect();
                if w.len() != 2 || !kebab(w[0]) {
                    e.push(format!("attachment `{n}`: {k} is `<family> <name>` (got `{v}`)"));
                }
            }
        }
        if !self.params.is_empty() && self.card.is_none() {
            e.push(format!("attachment `{n}`: params are a card's (`card:`); a run line carries its own flags"));
        }
        if let Some(m) = &self.mode {
            if m != "sync" {
                e.push(format!("attachment `{n}`: mode `{m}` — only sync is built (async exits come with the engine's firing)"));
            }
        }
        for o in &self.when.outcome {
            if !matches!(o.as_str(), "ok" | "failed" | "vetoed") {
                e.push(format!("attachment `{n}`: when.outcome `{o}` is ok | failed | vetoed"));
            }
        }
        if let Some(t) = &self.timeout {
            match duration_secs(t) {
                Some(n) if (1..=MAX_TIMEOUT_SECS).contains(&n) => {}
                _ => e.push(format!("attachment `{n}`: timeout `{t}` is a duration of at most 1h (90s, 15m, 1h)")),
            }
        }
        if self.retries.is_some_and(|r| r > MAX_RETRIES) {
            e.push(format!("attachment `{n}`: retries is at most {MAX_RETRIES}"));
        }
        if !self.when.families.is_empty() && layer != GLOBAL {
            e.push(format!("attachment `{n}`: when.families is the global layer's"));
        }
        match (self.when.window.as_deref(), self.when.calendar.as_deref().map(str::trim)) {
            (Some(w), _) if !WINDOWS.contains(&w) => e.push(format!("attachment `{n}`: when.window `{w}` is always | in-hours | out-of-hours")),
            (Some("in-hours" | "out-of-hours"), None | Some("")) => {
                e.push(format!("attachment `{n}`: when.window {} needs when.calendar — the workflow engine's timeframe or calendar whose hours decide", self.when.window.as_deref().unwrap_or_default()))
            }
            (None | Some("always"), Some(c)) if !c.is_empty() => e.push(format!("attachment `{n}`: when.calendar `{c}` needs when.window in-hours | out-of-hours")),
            (_, Some(c)) if !c.is_empty() && !c.chars().all(|x| x.is_ascii_alphanumeric() || matches!(x, '-' | '_' | '.' | ':')) => {
                e.push(format!("attachment `{n}`: when.calendar `{c}` is a timeframe's or a calendar's name"))
            }
            _ => {}
        }
        e
    }

    /// Does the attachment take the point `point` (an id or a glob)?
    pub fn takes(&self, point: &str) -> bool {
        !self.off && self.names(point)
    }

    /// Does its `point` name this point (whether or not it is in force)?
    pub fn names(&self, point: &str) -> bool {
        self.point == point || (self.point.contains(['*', '?']) && glob(&self.point, point))
    }

    /// WHY IT DOES NOT FIRE for this context, None = it fires.
    pub fn refuses(&self, c: &Context) -> Option<String> {
        if !self.takes(&c.point) {
            return Some(format!("point {} is not {}", self.point, c.point));
        }
        let w = &self.when;
        let any = |pats: &[String], v: &str| pats.is_empty() || pats.iter().any(|p| glob(p, v));
        if !w.families.is_empty() && !w.families.iter().any(|f| glob(f, &c.family)) {
            return Some(format!("family {} not in when.families", c.family));
        }
        if !any(&w.commands, &c.command) {
            return Some(format!("command `{}` not in when.commands", c.command));
        }
        if !w.policies.is_empty() {
            match &c.policy {
                Some(p) if any(&w.policies, p) => {}
                Some(p) => return Some(format!("policy {p} not in when.policies")),
                None => return Some("the call names no policy (when.policies)".into()),
            }
        }
        if !w.outcome.is_empty() {
            match &c.outcome {
                Some(o) if w.outcome.contains(o) => {}
                Some(o) => return Some(format!("outcome {o} not in when.outcome")),
                None => return Some("no outcome yet (when.outcome is for after / failed)".into()),
            }
        }
        if !w.accounts.is_empty() {
            match &c.account {
                Some(a) if any(&w.accounts, a) => {}
                Some(a) => return Some(format!("account {a} not in when.accounts")),
                None => return Some("the call's account is not known (when.accounts)".into()),
            }
        }
        if !w.roles.is_empty() && !c.roles.iter().any(|r| any(&w.roles, r)) {
            return Some(if c.roles.is_empty() { "the calling account holds no role that is known (when.roles)".to_string() } else { format!("no role of the account ({}) in when.roles", c.roles.join(", ")) });
        }
        if let Some((cal, inside)) = w.hours() {
            match (c.hours.get(cal), c.hours_unknown.get(cal)) {
                (Some(now_inside), _) if *now_inside == inside => {}
                (Some(true), _) => return Some(format!("inside the hours of {cal} (when.window out-of-hours)")),
                (Some(false), _) => return Some(format!("outside the hours of {cal} (when.window in-hours)")),
                (None, Some(why)) => return Some(format!("the hours of {cal} are not known: {why} (when.window)")),
                (None, None) => return Some(format!("the hours of {cal} were not asked (when.window)")),
            }
        }
        for (k, pat) in &w.fields {
            match c.fields.get(k) {
                Some(v) if glob(pat, v) => {}
                Some(v) => return Some(format!("field {k}={v} does not match {pat}")),
                None => return Some(format!("field {k} is not in the context")),
            }
        }
        None
    }

    /// THE CALL IT RUNS: `aoex <family> …` as argv, every `${AO_EXIT_…}`
    /// resolved from `env` (an unknown one refused — never left as text).
    pub fn argv(&self, env: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
        let words = match (&self.run, &self.policy, &self.card) {
            (Some(r), _, _) => split_words(r)?,
            (_, Some(p), _) => std::iter::once("aoex".to_string()).chain(p.split_whitespace().map(str::to_string)).collect(),
            (_, _, Some(c)) => {
                let mut w: Vec<String> = std::iter::once("aoex".to_string()).chain(c.split_whitespace().map(str::to_string)).collect();
                for (k, v) in &self.params {
                    w.push(format!("--{}", k.to_ascii_lowercase().replace('_', "-")));
                    w.push(v.clone());
                }
                w
            }
            _ if self.script.is_some() => return Err(format!("attachment `{}` is a script exit — it is no aoex call", self.name)),
            _ => return Err(format!("attachment `{}` attaches nothing", self.name)),
        };
        words.iter().map(|w| substitute(w, env)).collect()
    }

    /// The family whose activity is attached.
    pub fn target_family(&self) -> Option<String> {
        match (&self.run, &self.policy, &self.card) {
            (Some(r), _, _) => split_words(r).ok().and_then(|w| w.get(1).cloned()),
            (_, Some(x), _) | (_, _, Some(x)) => x.split_whitespace().next().map(str::to_string),
            _ => None,
        }
    }
}

/// `${NAME}` (and `$NAME`) of the context resolved in one word.
pub fn substitute(word: &str, env: &BTreeMap<String, String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = word;
    while let Some(i) = rest.find('$') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let (name, len) = if let Some(b) = after.strip_prefix('{') {
            let end = b.find('}').ok_or_else(|| format!("`{word}`: ${{ without }}"))?;
            (&b[..end], end + 2)
        } else {
            let end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(after.len());
            (&after[..end], end)
        };
        if name.is_empty() {
            out.push('$');
            rest = after;
            continue;
        }
        match env.get(name) {
            Some(v) => out.push_str(v),
            None => return Err(format!("`${{{name}}}` is not in the exit's context (AO_EXIT_POINT, AO_EXIT_<FIELD> …)")),
        }
        rest = &after[len..];
    }
    out.push_str(rest);
    Ok(out)
}

/// One line into words: whitespace splits, '…' and "…" quote, no other shell.
pub fn split_words(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                in_word = true;
            }
            None if c.is_whitespace() => {
                if in_word {
                    out.push(std::mem::take(&mut cur));
                    in_word = false;
                }
            }
            None => {
                cur.push(c);
                in_word = true;
            }
        }
    }
    if quote.is_some() {
        return Err(format!("unbalanced quote in `{line}`"));
    }
    if in_word {
        out.push(cur);
    }
    Ok(out)
}

/// The moment a point was reached: what the conditions are judged on.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Context {
    pub point: String,
    /// the family whose point it is
    pub family: String,
    /// the call's command (`prot restore`)
    pub command: String,
    pub policy: Option<String>,
    pub outcome: Option<String>,
    /// the context fields (the call's parameters, by name)
    pub fields: BTreeMap<String, String>,
    /// per calendar a `when.window` names: is the moment inside its hours
    /// (the workflow engine's answer; this library evaluates no calendar)
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub hours: BTreeMap<String, bool>,
    /// per calendar whose hours could not be asked: why
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub hours_unknown: BTreeMap<String, String>,
    /// the account that made the call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// the roles that account holds (asked only when an attachment names one)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
}

/// THE CALENDARS whose hours the conditions of `placed` need for a point —
/// what the caller asks the workflow engine before it judges them, each once.
pub fn calendars_needed(placed: &[Placed], point: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in placed.iter().filter(|p| p.active() && p.attachment.takes(point)) {
        if let Some((c, _)) = p.attachment.when.hours() {
            if !out.iter().any(|x| x == c) {
                out.push(c.to_string());
            }
        }
    }
    out
}

// ── the layers ──────────────────────────────────────────────────────

/// `$AO_HOME/config/<layer>/exits.yaml`.
pub fn exits_path(ao_home: &Path, layer: &str) -> PathBuf {
    ao_home.join("config").join(layer).join("exits.yaml")
}

/// A layer's file: none = empty; one that does not read is an error.
pub fn load(ao_home: &Path, layer: &str) -> Result<ExitsFile, String> {
    let p = exits_path(ao_home, layer);
    match std::fs::read_to_string(&p) {
        Ok(t) if t.trim().is_empty() => Ok(ExitsFile::default()),
        Ok(t) => serde_yaml::from_str(&t).map_err(|e| format!("{}: {e}", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(ExitsFile::default()),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// CHANGE A LAYER'S FILE under its lock, from what is there; `change` answers
/// whether anything is to be written.
fn change(ao_home: &Path, layer: &str, change: impl FnOnce(&mut ExitsFile) -> Result<bool, String>) -> Result<Option<PathBuf>, String> {
    let p = exits_path(ao_home, layer);
    crate::doc::locked(&p, || {
        let mut f = load(ao_home, layer)?;
        if !change(&mut f)? {
            return Ok(None);
        }
        write(ao_home, layer, &f).map(Some)
    })
}

/// Write a layer's file (atomically).
pub fn save(ao_home: &Path, layer: &str, f: &ExitsFile) -> Result<PathBuf, String> {
    crate::doc::locked(&exits_path(ao_home, layer), || write(ao_home, layer, f))
}

fn write(ao_home: &Path, layer: &str, f: &ExitsFile) -> Result<PathBuf, String> {
    let p = exits_path(ao_home, layer);
    let head = "# USER EXITS of this layer — attachments (ao-ao/docs/md/user-exits.md §4.2).\n# Written by `aoex <family> exits attach | detach`; may be edited by hand.\n";
    let body = format!("{head}{}", serde_yaml::to_string(f).map_err(|e| e.to_string())?);
    crate::doc::replace(&p, body.as_bytes(), 0o644, false)?;
    Ok(p)
}

/// ATTACH: add or replace (by name) one attachment in a layer, checked.
pub fn attach(ao_home: &Path, layer: &str, a: Attachment) -> Result<PathBuf, String> {
    let errs = a.validate(layer);
    if !errs.is_empty() {
        return Err(errs.join("\n"));
    }
    change(ao_home, layer, |f| {
        f.attachments.retain(|x| x.name != a.name);
        f.attachments.push(a);
        f.attachments.sort_by(|x, y| x.name.cmp(&y.name));
        Ok(true)
    })?;
    Ok(exits_path(ao_home, layer))
}

/// APPROVE: the account `by` approves the attachment `name` of a layer as
/// it stands (`at`: RFC 3339). Refused for its maker, for one that needs
/// no approval and for one that is approved and unchanged.
pub fn approve(ao_home: &Path, layer: &str, name: &str, by: &str, at: &str) -> Result<PathBuf, String> {
    change(ao_home, layer, |f| {
        let a = f.attachments.iter_mut().find(|x| x.name == name).ok_or_else(|| format!("no attachment {name} in {}", exits_path(ao_home, layer).display()))?;
        match a.approval() {
            Approval::NotNeeded => return Err(format!("attachment {name} needs no approval")),
            Approval::Approved(who) => return Err(format!("attachment {name} is approved by {who} and unchanged")),
            Approval::Pending(_) => {}
        }
        if by.trim().is_empty() {
            return Err("the approving account is not known".into());
        }
        if a.maker.as_deref() == Some(by) {
            return Err(format!("attachment {name} was attached by {by} — four eyes: another account approves it"));
        }
        a.approved_by = Some(by.to_string());
        a.approved_at = Some(at.to_string());
        a.approved_of = Some(a.fingerprint());
        Ok(true)
    })?;
    Ok(exits_path(ao_home, layer))
}

/// DETACH: remove the attachment `name` from a layer; false when it has none.
pub fn detach(ao_home: &Path, layer: &str, name: &str) -> Result<bool, String> {
    if load(ao_home, layer)?.attachments.iter().all(|x| x.name != name) {
        return Ok(false);
    }
    let done = change(ao_home, layer, |f| {
        let before = f.attachments.len();
        f.attachments.retain(|x| x.name != name);
        Ok(f.attachments.len() != before)
    })?;
    Ok(done.is_some())
}

/// Where an attachment in force comes from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Placed {
    pub attachment: Attachment,
    /// `global` · the product's family · `own`
    pub layer: String,
    /// the layer's family (`ao`, the product, the family)
    pub from: String,
    /// active · replaced by <layer> · off in <layer> · invalid: …
    pub status: String,
}

impl Placed {
    pub fn active(&self) -> bool {
        self.status == "active"
    }
}

/// THE ATTACHMENTS OF A FAMILY, every layer resolved: the ones in force
/// first (global → product → family, by name), then the ones that are not
/// with the reason. `caller` is the family whose run reached the point
/// (`AO_RUN_FAMILY`); it is a layer only when its install closure holds
/// `family` (an empty closure table: whenever it differs).
pub fn effective(ao_home: &Path, deps: &Deps, family: &str, caller: Option<&str>) -> Result<Vec<Placed>, String> {
    let mut layers: Vec<(String, String)> = vec![("global".into(), GLOBAL.into())];
    if let Some(c) = caller.filter(|c| *c != family && *c != GLOBAL && (deps.is_empty() || deps.runs(c, family))) {
        layers.push((c.to_string(), c.to_string()));
    }
    if family != GLOBAL {
        layers.push(("own".into(), family.to_string()));
    }
    let mut placed: Vec<Placed> = Vec::new();
    for (layer, from) in &layers {
        let file = load(ao_home, from)?;
        let mut atts = file.attachments;
        atts.sort_by(|a, b| a.name.cmp(&b.name));
        for a in atts {
            let errs = a.validate(from);
            // a lower one of this name is replaced or switched off, unless forced
            if let Some(i) = placed.iter().position(|p| p.attachment.name == a.name && p.status == "active") {
                if placed[i].attachment.forced {
                    let by = placed[i].layer.clone();
                    placed.push(Placed { attachment: a, layer: layer.clone(), from: from.clone(), status: format!("ignored: forced by {by}") });
                    continue;
                }
                placed[i].status = if a.off { format!("off in {layer}") } else { format!("replaced by {layer}") };
            }
            let status = if !errs.is_empty() {
                format!("invalid: {}", errs.join("; "))
            } else if a.off {
                "off".into()
            } else if let Approval::Pending(why) = a.approval() {
                format!("pending: {why}")
            } else {
                "active".into()
            };
            placed.push(Placed { attachment: a, layer: layer.clone(), from: from.clone(), status });
        }
    }
    // in force first, in the layer order; the rest after
    let (mut on, off): (Vec<Placed>, Vec<Placed>) = placed.into_iter().partition(|p| p.active());
    on.extend(off);
    Ok(on)
}

/// THE ATTACHMENTS THAT FIRE at a point, in order, and the ones that do
/// not with the reason (for `exits test`).
pub fn firing<'a>(placed: &'a [Placed], c: &Context) -> (Vec<&'a Placed>, Vec<(&'a Placed, String)>) {
    let mut fire = Vec::new();
    let mut not = Vec::new();
    for p in placed {
        if !p.active() {
            if p.attachment.names(&c.point) {
                not.push((p, p.status.clone()));
            }
            continue;
        }
        match p.attachment.refuses(c) {
            None => fire.push(p),
            Some(why) if p.attachment.takes(&c.point) => not.push((p, why)),
            Some(_) => {}
        }
    }
    (fire, not)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn att(name: &str, point: &str, run: &str) -> Attachment {
        Attachment { name: name.into(), point: point.into(), run: Some(run.into()), ..Default::default() }
    }

    fn ctx(point: &str) -> Context {
        Context { point: point.into(), family: point.split('.').next().unwrap().into(), command: "prot restore".into(), ..Default::default() }
    }

    #[test]
    fn an_attachment_is_checked() {
        assert!(att("scan", "prot.restore.before", "aoex sens scan --source ${AO_EXIT_SOURCE}").validate("prot").is_empty());
        let shell = att("x", "prot.restore.before", "aoex prot backup; rm -rf /").validate("prot");
        assert!(shell.iter().any(|e| e.contains("no shell")), "{shell:?}");
        assert!(att("x", "prot.restore.before", "sh -c 'true'").validate("prot").iter().any(|e| e.contains("aoex <family>")));
        assert!(att("x", "*.restore.before", "aoex a b").validate("prot").iter().any(|e| e.contains("global layer's only")));
        assert!(att("x", "*.restore.before", "aoex a b").validate("ao").is_empty());
        let mut two = att("x", "prot.restore.before", "aoex a b");
        two.policy = Some("pkgm nightly".into());
        assert!(two.validate("prot").iter().any(|e| e.contains("exactly one")));
        let mut forced = att("x", "prot.restore.before", "aoex a b");
        forced.forced = true;
        assert!(forced.validate("prot").iter().any(|e| e.contains("forced")));
        let mut asy = att("x", "prot.restore.before", "aoex a b");
        asy.mode = Some("async".into());
        assert!(asy.validate("prot").iter().any(|e| e.contains("only sync")));
    }

    #[test]
    fn the_call_is_resolved_from_the_context() {
        let env: BTreeMap<String, String> = [("AO_EXIT_TARGET".to_string(), "/c h".to_string())].into();
        let a = att("v", "pkgm.pack.after", "aoex pkgm verify --source ${AO_EXIT_TARGET} --label 'a b'");
        assert_eq!(a.argv(&env).unwrap(), ["aoex", "pkgm", "verify", "--source", "/c h", "--label", "a b"]);
        assert!(att("v", "p.a.after", "aoex pkgm verify --source ${AO_EXIT_NOPE}").argv(&env).unwrap_err().contains("AO_EXIT_NOPE"));
        let card = Attachment { name: "c".into(), point: "p.a.after".into(), card: Some("wfen incident".into()), params: [("RUN_ID".to_string(), "$AO_EXIT_TARGET".to_string())].into(), ..Default::default() };
        assert_eq!(card.argv(&env).unwrap(), ["aoex", "wfen", "incident", "--run-id", "/c h"]);
        let pol = Attachment { name: "p".into(), point: "p.a.after".into(), policy: Some("prot tape-weekly".into()), ..Default::default() };
        assert_eq!(pol.argv(&env).unwrap(), ["aoex", "prot", "tape-weekly"]);
        assert_eq!(pol.target_family().as_deref(), Some("prot"));
    }

    #[test]
    fn conditions_say_why_not() {
        let mut a = att("s", "prot.restore.before", "aoex a b");
        a.when.policies = vec!["prod-*".into()];
        a.when.fields = [("target".to_string(), "/srv/*".to_string())].into();
        let mut c = ctx("prot.restore.before");
        assert!(a.refuses(&c).unwrap().contains("names no policy"));
        c.policy = Some("prod-db".into());
        assert!(a.refuses(&c).unwrap().contains("field target"));
        c.fields.insert("target".into(), "/srv/db".into());
        assert_eq!(a.refuses(&c), None);
        c.fields.insert("target".into(), "/tmp/x".into());
        assert!(a.refuses(&c).unwrap().contains("does not match"));
        let mut o = att("o", "prot.backup.after", "aoex a b");
        o.when.outcome = vec!["ok".into()];
        let mut c = ctx("prot.backup.after");
        c.outcome = Some("failed".into());
        assert!(o.refuses(&c).unwrap().contains("outcome failed"));
    }

    // tests: exits attach, exits test
    #[test]
    fn a_time_window_fires_inside_or_outside_the_hours_of_its_calendar() {
        let mut a = att("tape", "prot.backup.after", "aoex a b");
        a.when.window = Some("out-of-hours".into());
        a.when.calendar = Some("office".into());
        assert!(a.validate("prot").is_empty(), "{:?}", a.validate("prot"));
        assert_eq!(a.when.hours(), Some(("office", false)));
        let mut c = ctx("prot.backup.after");
        // nobody asked the engine: it does not fire, and says so
        assert!(a.refuses(&c).unwrap().contains("were not asked"));
        c.hours_unknown.insert("office".into(), "no timeframe office".into());
        assert!(a.refuses(&c).unwrap().contains("not known: no timeframe office"));
        c.hours.insert("office".into(), true);
        assert!(a.refuses(&c).unwrap().contains("inside the hours of office"));
        c.hours.insert("office".into(), false);
        assert_eq!(a.refuses(&c), None);
        a.when.window = Some("in-hours".into());
        assert!(a.refuses(&c).unwrap().contains("outside the hours of office"));
        c.hours.insert("office".into(), true);
        assert_eq!(a.refuses(&c), None);
        // always is no condition; the other conditions still count
        a.when.window = Some("always".into());
        a.when.calendar = None;
        assert_eq!((a.when.hours(), a.refuses(&ctx("prot.backup.after"))), (None, None));
        a.when.outcome = vec!["ok".into()];
        assert!(a.refuses(&ctx("prot.backup.after")).unwrap().contains("no outcome yet"));
    }

    // tests: exits approve
    #[test]
    fn four_eyes_a_second_account_approves_what_stands() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        let mut a = att("scan", "prot.restore.before", "aoex sens scan");
        a.four_eyes = true;
        a.maker = Some("ann".into());
        assert_eq!(a.approval(), Approval::Pending("attached by ann — a second account approves it (exits approve)".into()));
        attach(h, "prot", a.clone()).unwrap();
        attach(h, "prot", att("plain", "prot.backup.after", "aoex a b")).unwrap();
        let deps = Deps::default();
        let status = |n: &str| effective(h, &deps, "prot", None).unwrap().into_iter().find(|p| p.attachment.name == n).unwrap().status;
        assert!(status("scan").starts_with("pending: attached by ann"), "{}", status("scan"));
        assert_eq!(status("plain"), "active");
        // pending never fires
        let c = ctx("prot.restore.before");
        assert!(firing(&effective(h, &deps, "prot", None).unwrap(), &c).0.is_empty());
        // the maker cannot approve; nobody approves what needs none
        assert!(approve(h, "prot", "scan", "ann", "t").unwrap_err().contains("another account approves"));
        assert!(approve(h, "prot", "plain", "bob", "t").unwrap_err().contains("needs no approval"));
        assert!(approve(h, "prot", "nope", "bob", "t").unwrap_err().contains("no attachment nope"));
        approve(h, "prot", "scan", "bob", "2026-12-25T10:00:00Z").unwrap();
        assert_eq!(status("scan"), "active");
        assert_eq!(firing(&effective(h, &deps, "prot", None).unwrap(), &c).0.len(), 1);
        assert!(approve(h, "prot", "scan", "cid", "t").unwrap_err().contains("approved by bob and unchanged"));
        // a changed record is pending again
        let mut f = load(h, "prot").unwrap();
        f.attachments.iter_mut().find(|x| x.name == "scan").unwrap().run = Some("aoex sens scan --deep true".into());
        save(h, "prot", &f).unwrap();
        assert_eq!(status("scan"), "pending: changed since it was approved");
        // an approval by the maker's own name written into the file does not count
        let mut f = load(h, "prot").unwrap();
        let x = f.attachments.iter_mut().find(|x| x.name == "scan").unwrap();
        x.approved_by = Some("ann".into());
        x.approved_of = Some(x.fingerprint());
        save(h, "prot", &f).unwrap();
        assert!(status("scan").contains("approved by its maker ann"));
        // a record written before four eyes (no maker, no four_eyes) stays in force
        assert_eq!(att("old", "prot.restore.before", "aoex a b").approval(), Approval::NotNeeded);
        // timeout and retries
        let mut t = att("t", "prot.backup.after", "aoex a b");
        assert_eq!(t.timeout_secs(), 900);
        t.timeout = Some("90s".into());
        t.retries = Some(2);
        assert!(t.validate("prot").is_empty());
        assert_eq!(t.timeout_secs(), 90);
        t.timeout = Some("2h".into());
        t.retries = Some(9);
        let e = t.validate("prot").join(" | ");
        assert!(e.contains("at most 1h") && e.contains("retries is at most 5"), "{e}");
        assert_eq!((duration_secs("15m"), duration_secs("1h"), duration_secs("600"), duration_secs("x")), (Some(900), Some(3600), Some(600), None));
    }

    // tests: exits attach --veto
    #[test]
    fn an_attachment_s_own_veto_is_for_a_before_point_and_needs_a_second_account() {
        let mut a = att("hold", "prot.backup.before", "aoex a b");
        a.veto = true;
        assert!(a.validate("prot").is_empty(), "{:?}", a.validate("prot"));
        // written by hand without four_eyes: pending all the same, never in force
        assert!(matches!(a.approval(), Approval::Pending(_)), "{:?}", a.approval());
        a.approved_by = Some("bob".into());
        a.approved_of = Some(a.fingerprint());
        assert_eq!(a.approval(), Approval::Approved("bob".into()));
        // the veto is part of what was approved: added afterwards, it is pending again
        let mut plain = att("hold", "prot.backup.before", "aoex a b");
        plain.approved_by = Some("bob".into());
        plain.approved_of = Some(plain.fingerprint());
        plain.veto = true;
        assert_eq!(plain.approval(), Approval::Pending("changed since it was approved".into()));
        // what has happened cannot be refused
        for point in ["prot.backup.after", "prot.backup.failed"] {
            let mut late = att("hold", point, "aoex a b");
            late.veto = true;
            let e = late.validate("prot").join(" | ");
            assert!(e.contains("veto is for a `before` point"), "{point}: {e}");
        }
        // and a record without it reads and writes as before
        let text = serde_yaml::to_string(&att("n", "prot.backup.before", "aoex a b")).unwrap();
        assert!(!text.contains("veto"), "{text}");
    }

    // tests: exits attach --script-lang
    #[test]
    fn a_script_exit_is_shell_python_or_powershell() {
        for (lang, ok) in [("sh", true), ("python", true), ("powershell", true), ("perl", false), ("PowerShell", false)] {
            let mut a = att("s", "prot.backup.after", "aoex a b");
            a.run = None;
            a.script = Some(Script { lang: lang.into(), file: Some("x".into()), body: None, sha256: "ab".repeat(32) });
            (a.four_eyes, a.maker, a.timeout) = (true, Some("ann".into()), Some("2m".into()));
            assert_eq!(a.validate("prot").is_empty(), ok, "{lang}: {:?}", a.validate("prot"));
        }
    }

    // tests: exits attach, exits test
    #[test]
    fn a_script_exit_is_checked_and_always_needs_a_second_account() {
        let mut a = att("cmdb", "prot.backup.after", "aoex a b");
        a.run = None;
        a.script = Some(Script { lang: "sh".into(), file: Some("$AO_HOME/config/prot/exits/cmdb.sh".into()), body: None, sha256: "ab".repeat(32) });
        let e = a.validate("prot").join(" | ");
        assert!(e.contains("needs four eyes") && e.contains("names its timeout"), "{e}");
        a.four_eyes = true;
        a.maker = Some("ann".into());
        a.timeout = Some("2m".into());
        assert!(a.validate("prot").is_empty(), "{:?}", a.validate("prot"));
        assert_eq!(a.what(), "script sh $AO_HOME/config/prot/exits/cmdb.sh");
        assert!(matches!(a.approval(), Approval::Pending(_)));
        assert!(a.argv(&BTreeMap::new()).unwrap_err().contains("script exit"));
        assert_eq!(a.caps(), Caps { timeout_secs: 120, cpu_percent: 100, memory_bytes: 256 << 20, tasks: 32, output_bytes: 1 << 20 });
        // a record that drops four_eyes by hand is still pending, never in force
        let mut bare = a.clone();
        bare.four_eyes = false;
        assert!(matches!(bare.approval(), Approval::Pending(_)));
        // the approval holds for exactly this content: another hash is pending again
        a.approved_by = Some("bob".into());
        a.approved_of = Some(a.fingerprint());
        assert_eq!(a.approval(), Approval::Approved("bob".into()));
        a.script.as_mut().unwrap().sha256 = "cd".repeat(32);
        assert_eq!(a.approval(), Approval::Pending("changed since it was approved".into()));
        // what a script record may not say
        a.script = Some(Script { lang: "perl".into(), file: Some("x".into()), body: Some("y".into()), sha256: "XYZ".into() });
        a.timeout = None;
        a.limits = Some(Limits { timeout: Some("2h".into()), cpu: Some(64.0), memory: Some("1MiB".into()), tasks: Some(0), output: Some("1GiB".into()) });
        a.sandbox = Some(Sandbox { network: Some("any".into()), write: vec!["/etc".into()], read: vec![] });
        let e = a.validate("prot").join(" | ");
        for part in ["sh | python", "one of them", "64 lowercase hex", "only none is built", "sandbox.write is [scratch]", "limits.timeout `2h`", "limits.cpu", "limits.memory", "limits.tasks", "limits.output"] {
            assert!(e.contains(part), "{part}: {e}");
        }
        // limits without a script
        let mut plain = att("p", "prot.backup.after", "aoex a b");
        plain.limits = Some(Limits::default());
        assert!(plain.validate("prot").join(" ").contains("a script exit's"));
        assert_eq!((limit_bytes("256MiB"), limit_bytes("1GiB"), limit_bytes("4096B"), limit_bytes("x")), (Some(256 << 20), Some(1 << 30), Some(4096), None));
        assert_eq!((limit_bytes("4096"), limit_bytes("4G")), (None, None), "a size says its unit");
    }

    // tests: exits attach, exits test
    #[test]
    fn the_calling_account_and_its_roles_are_conditions() {
        let mut b = att("r", "prot.restore.before", "aoex a b");
        b.when.accounts = vec!["svc-*".into(), "ann".into()];
        b.when.roles = vec!["operator".into()];
        assert!(b.validate("prot").is_empty());
        let mut c = ctx("prot.restore.before");
        assert!(b.refuses(&c).unwrap().contains("account is not known"));
        c.account = Some("bob".into());
        assert!(b.refuses(&c).unwrap().contains("account bob not in when.accounts"));
        c.account = Some("svc-backup".into());
        assert!(b.refuses(&c).unwrap().contains("holds no role"));
        c.roles = vec!["viewer".into()];
        assert!(b.refuses(&c).unwrap().contains("no role of the account (viewer)"));
        c.roles.push("operator".into());
        assert_eq!(b.refuses(&c), None);
        let y = serde_yaml::to_string(&b).unwrap();
        assert_eq!(serde_yaml::from_str::<Attachment>(&y).unwrap(), b);
    }

    // tests: exits attach
    #[test]
    fn a_window_and_its_calendar_go_together() {
        let with = |w: Option<&str>, c: Option<&str>| {
            let mut a = att("t", "prot.backup.after", "aoex a b");
            a.when.window = w.map(str::to_string);
            a.when.calendar = c.map(str::to_string);
            a.validate("prot").join("\n")
        };
        assert!(with(Some("nights"), Some("office")).contains("always | in-hours | out-of-hours"));
        assert!(with(Some("in-hours"), None).contains("needs when.calendar"));
        assert!(with(Some("out-of-hours"), Some(" ")).contains("needs when.calendar"));
        assert!(with(None, Some("office")).contains("needs when.window"));
        assert!(with(Some("always"), Some("office")).contains("needs when.window"));
        assert!(with(Some("in-hours"), Some("office; rm")).contains("timeframe's or a calendar's name"));
        for ok in [(Some("always"), None), (None, None), (Some("in-hours"), Some("office")), (Some("out-of-hours"), Some("de:business-days"))] {
            assert_eq!(with(ok.0, ok.1), "", "{ok:?}");
        }
        // the file form reads and writes them
        let f: ExitsFile = serde_yaml::from_str("attachments:\n- name: t\n  point: prot.backup.after\n  run: aoex a b\n  when: {outcome: [ok], window: out-of-hours, calendar: office}\n").unwrap();
        assert_eq!(f.attachments[0].when.hours(), Some(("office", false)));
        assert!(serde_yaml::to_string(&f).unwrap().contains("window: out-of-hours"));
        assert!(!serde_yaml::to_string(&att("n", "p.a.after", "aoex a b")).unwrap().contains("window"), "none given, none written");
    }

    // tests: exits test
    #[test]
    fn the_calendars_to_ask_are_those_of_the_attachments_taking_the_point() {
        let place = |name: &str, point: &str, cal: Option<&str>, off: bool| {
            let mut a = att(name, point, "aoex a b");
            if let Some(c) = cal {
                a.when.window = Some("in-hours".into());
                a.when.calendar = Some(c.into());
            }
            a.off = off;
            Placed { attachment: a, layer: "own".into(), from: "prot".into(), status: "active".into() }
        };
        let placed = vec![place("a", "prot.backup.after", Some("office"), false), place("b", "prot.backup.after", Some("office"), false), place("c", "prot.backup.after", Some("night"), false), place("d", "prot.restore.before", Some("weekend"), false), place("e", "prot.backup.after", None, false), place("f", "prot.backup.after", Some("gone"), true)];
        assert_eq!(calendars_needed(&placed, "prot.backup.after"), ["office", "night"]);
        assert!(calendars_needed(&placed, "prot.verify.after").is_empty());
    }

    #[test]
    fn the_layers_replace_switch_off_force_and_all_fire() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        let mut forced = att("scan", "*.restore.before", "aoex sens scan");
        forced.forced = true;
        attach(h, "ao", forced).unwrap();
        attach(h, "ao", att("tape", "prot.backup.after", "aoex prot archive")).unwrap();
        attach(h, "ao", att("check", "prot.restore.before", "aoex pkgm verify")).unwrap();
        // the family: replaces check, switches tape off, cannot touch scan, adds its own
        attach(h, "prot", att("check", "prot.restore.before", "aoex pkcm verify")).unwrap();
        attach(h, "prot", Attachment { name: "tape".into(), off: true, ..Default::default() }).unwrap();
        attach(h, "prot", Attachment { name: "scan".into(), off: true, ..Default::default() }).unwrap();
        attach(h, "prot", att("mine", "prot.restore.before", "aoex prot recovery list")).unwrap();
        let p = effective(h, &Deps::default(), "prot", None).unwrap();
        let st: BTreeMap<String, Vec<String>> = p.iter().fold(BTreeMap::new(), |mut m, x| {
            m.entry(x.attachment.name.clone()).or_default().push(format!("{}:{}", x.layer, x.status));
            m
        });
        assert_eq!(st["scan"], ["global:active", "own:ignored: forced by global"]);
        assert_eq!(st["tape"], ["global:off in own", "own:off"]);
        assert_eq!(st["check"], ["own:active", "global:replaced by own"]);
        let (fire, not) = firing(&p, &ctx("prot.restore.before"));
        let names: Vec<String> = fire.iter().map(|x| format!("{}/{}", x.layer, x.attachment.name)).collect();
        assert_eq!(names, ["global/scan", "own/check", "own/mine"], "all matching fire, global first");
        assert!(not.iter().any(|(x, why)| x.attachment.name == "check" && why.contains("replaced")));
        assert!(detach(h, "prot", "mine").unwrap());
        assert!(!detach(h, "prot", "mine").unwrap());
    }

    #[test]
    fn the_product_layer_is_the_caller_running_the_family() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        attach(h, "prot", att("verify-after-pack", "pkgm.pack.after", "aoex pkgm verify")).unwrap();
        let deps = Deps::parse("families:\n- family: prot\n  class: product\n  require-all: [pkgm]\n- family: pkgm\n  class: substrate\n").unwrap();
        let fires = |caller| {
            let p = effective(h, &deps, "pkgm", caller).unwrap();
            firing(&p, &ctx("pkgm.pack.after")).0.len()
        };
        assert_eq!(fires(Some("prot")), 1);
        assert_eq!(fires(None), 0);
        assert_eq!(fires(Some("migr")), 0, "migr does not run pkgm here");
    }

    #[test]
    fn words() {
        assert_eq!(split_words("aoex  a 'b c' \"d\"").unwrap(), ["aoex", "a", "b c", "d"]);
        assert!(split_words("aoex 'a").is_err());
        assert_eq!(substitute("x$AO_EXIT_A-y", &[("AO_EXIT_A".to_string(), "1".to_string())].into()).unwrap(), "x1-y");
    }
}
