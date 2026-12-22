//! WHERE A VALUE LIVES — the stores' file forms, read and written whole
//! (tmp + rename) so a reader never sees half a file.
//!
//! - user-prefs: `$AO_DATA/ao/fgui-prefs/<user>.json`, one file per account
//!   (0600, the directory 0700), shared by every family's GUI daemon;
//! - fgui-config / fgui-settings: a field of `$AO_DATA/<family>/fgui/
//!   config.json` / `settings.json` (a family's GUI daemon);
//! - fgui-auth: `$AO_DATA/ao/fgui-auth.toml`, the estate's authorization
//!   policy (one `on_auth_error` line);
//! - login-policy: a field of the accounts plane's login policy (the
//!   `[policy]` of `$AO_DATA/ao/users.toml`), read and written THROUGH
//!   ao-user's library by the GUI daemon — an admin's session, validated,
//!   audited — never as a file here;
//! - ao-env / env-file: a `NAME=value` line of `$AO_HOME/config/ao.env` or
//!   of the file the setting names (`config/wfen.env`): every other line
//!   and every comment kept, the file 0644.

use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

use crate::catalogue::Setting;

// ── the per-account preferences ─────────────────────────────────────

/// `$AO_DATA/ao/fgui-prefs`.
pub fn prefs_dir(ao_data: &Path) -> PathBuf {
    ao_data.join("ao").join("fgui-prefs")
}

/// An account name as a file name: letters, digits, `.`, `_`, `-`; anything
/// else becomes `_`, and a name that would be empty or a dot-name is refused.
pub fn user_file_name(user: &str) -> Result<String, String> {
    let n: String = user.trim().chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' }).collect();
    if n.is_empty() || n.starts_with('.') {
        return Err(format!("account name `{user}` cannot name a preferences file"));
    }
    Ok(format!("{n}.json"))
}

pub fn prefs_path(ao_data: &Path, user: &str) -> Result<PathBuf, String> {
    Ok(prefs_dir(ao_data).join(user_file_name(user)?))
}

/// One account's stored values (key → value); nothing stored is empty.
pub fn load_prefs(ao_data: &Path, user: &str) -> Map<String, Value> {
    prefs_path(ao_data, user)
        .ok()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| match v {
            Value::Object(o) => Some(o),
            _ => None,
        })
        .unwrap_or_default()
}

/// Write one account's values: the directory 0700, the file 0600.
pub fn save_prefs(ao_data: &Path, user: &str, prefs: &Map<String, Value>) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let p = prefs_path(ao_data, user)?;
    let dir = prefs_dir(ao_data);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    let tmp = p.with_extension(format!("json.{}.tmp", std::process::id()));
    let body = serde_json::to_vec_pretty(&Value::Object(prefs.clone())).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, body).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Set (Some) or reset (None) one user setting.
pub fn set_pref(ao_data: &Path, user: &str, key: &str, value: Option<Value>) -> Result<(), String> {
    let mut m = load_prefs(ao_data, user);
    match value {
        Some(v) => {
            m.insert(key.to_string(), v);
        }
        None => {
            m.remove(key);
        }
    }
    save_prefs(ao_data, user, &m)
}

/// THE ACCOUNTS THAT KEEP VALUES OF THEIR OWN: the name of every
/// preferences file, sorted — the accounts a per-account key-value may
/// differ for. (A name is the file's: a character a file name cannot hold
/// reads `_` there.)
pub fn pref_accounts(ao_data: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(prefs_dir(ao_data))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".json")).map(str::to_string))
        .filter(|n| !n.is_empty() && !n.starts_with('.'))
        .collect();
    out.sort();
    out
}

/// The account in local mode (an estate without accounts): the OS user.
pub fn local_user() -> String {
    std::env::var("USER").or_else(|_| std::env::var("LOGNAME")).ok().filter(|u| !u.trim().is_empty()).unwrap_or_else(|| "local".into())
}

// ── a family GUI daemon's files ─────────────────────────────────────

/// A family's GUI state directory: `$AO_DATA/<family>/fgui`.
pub fn fgui_state_dir(ao_data: &Path, family: &str) -> PathBuf {
    ao_data.join(family).join("fgui")
}

/// `$AO_DATA/ao/fgui-auth.toml`.
pub fn auth_policy_path(ao_data: &Path) -> PathBuf {
    ao_data.join("ao").join("fgui-auth.toml")
}

/// A JSON object file's field (fgui-config, fgui-settings); None when the
/// file or the field is not there.
pub fn json_field(path: &Path, field: &str) -> Option<Value> {
    let v: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    v.get(field).cloned()
}

/// Write one field of a JSON object file (None removes it), keeping the
/// others; `base` fills a missing file.
pub fn set_json_field(path: &Path, field: &str, value: Option<Value>, base: Value) -> Result<Value, String> {
    let mut v = std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).filter(|v| v.is_object()).unwrap_or(base);
    match value {
        Some(x) => v[field] = x,
        None => {
            if let Some(o) = v.as_object_mut() {
                o.remove(field);
            }
        }
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(v)
}

/// The authorization policy file's mode (`on_auth_error = "…"`).
pub fn auth_mode(path: &Path) -> Option<String> {
    // `on_auth_error = "…"` in the fleet's one KEY=value dialect (fndn_prim::read)
    fndn_prim::read::env_value(path, "on_auth_error").filter(|m| m == "message" || m == "banner" || m == "ignore")
}

/// Write the authorization policy file.
pub fn write_auth_mode(path: &Path, mode: &str) -> Result<(), String> {
    if !matches!(mode, "ignore" | "message" | "banner") {
        return Err("on_auth_error must be ignore|message|banner".into());
    }
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let body = format!(
        "# GENERATED by the fgui daemon — the authorization policy.\n\
# ignore  = a missing login does not stop the activity; it runs, and\n\
#           the GUI reports `run without login`\n\
# message = the gate is enforced; the refusal reaches the message window\n\
# banner  = enforced, and the refusal also shows in a banner\n\
on_auth_error = \"{mode}\"\n"
    );
    std::fs::write(path, body).map_err(|e| format!("write policy: {e}"))
}

// ── the installation's environment files ───────────────────────────

/// THE FILE an environment setting lives in: `$AO_HOME/config/ao.env` for
/// ao-env, `$AO_HOME/<file>` for env-file.
pub fn env_file_path(ao_home: &Path, s: &Setting) -> Option<PathBuf> {
    match s.store.as_str() {
        "ao-env" => Some(ao_home.join("config").join("ao.env")),
        "env-file" => s.file.as_deref().filter(|f| !f.is_empty() && !f.starts_with('/') && !f.contains("..")).map(|f| ao_home.join(f)),
        _ => None,
    }
}

/// The name of an active line (`NAME=…` or `export NAME=…`), if it is one
/// — the fleet's one env dialect (`fndn_prim::envfile`), shell names only.
fn line_name(line: &str) -> Option<&str> {
    fndn_prim::envfile::parse_line(line).map(|(k, _)| k).filter(|k| k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

/// A variable's value in an environment file — the fleet's one env dialect
/// (`fndn_prim::read`: the LAST active line wins, as a shell reading the
/// file would see it; matched quotes only; an inline ` #` comment).
pub fn env_value(path: &Path, name: &str) -> Option<String> {
    fndn_prim::read::env_value(path, name)
}

/// AN ENVIRONMENT SETTING'S VALUE in its file: the variable
/// ([`Setting::env_name`]), else its former name while it lasts
/// ([`Setting::legacy_env`]) — with the name it was found under.
pub fn setting_env_value(ao_home: &Path, s: &Setting) -> Option<(String, String)> {
    let file = env_file_path(ao_home, s)?;
    let name = s.env_name()?;
    let legacy: Vec<&str> = s.legacy_env().into_iter().collect();
    fndn_prim::envname::lookup(|k| env_value(&file, k), &name, &legacy).map(|(v, f)| match f {
        fndn_prim::envname::Found::Name => (v, name.clone()),
        fndn_prim::envname::Found::Legacy(l) => (v, l),
    })
}

/// A RETIRED FORMER VARIABLE ([`Setting::env_retired`]) the setting's file
/// still holds: the refusal naming it, the variable and the release —
/// no reader takes it; `aoex cfgs migrate envs` renames it.
pub fn setting_env_refused(ao_home: &Path, s: &Setting) -> Option<String> {
    let file = env_file_path(ao_home, s)?;
    let l = s.env_retired.as_ref()?;
    env_value(&file, &l.name)?;
    let name = s.env_name()?;
    Some(format!(
        "{}: {} holds {}, an old name refused since {} — the setting is {name} now; `aoex cfgs migrate envs` renames it",
        s.key,
        file.display(),
        l.name,
        l.until
    ))
}

/// SET (Some) OR REMOVE (None) an environment setting in its file: the
/// variable written, its former names' lines taken out (the value moves to
/// the derived name).
pub fn set_setting_env(ao_home: &Path, s: &Setting, value: Option<&str>) -> Result<(PathBuf, String), String> {
    let file = env_file_path(ao_home, s).ok_or_else(|| format!("{}: no file named for store {}", s.key, s.store))?;
    let name = s.env_name().ok_or_else(|| format!("{}: no variable named", s.key))?;
    let also: Vec<&str> = s.former_envs().into_iter().map(|(n, _, _)| n).collect();
    set_env_value_as(&file, &name, &also, value)?;
    Ok((file, name))
}

/// A typed value as an environment value: a string bare, in double quotes
/// when a shell would split it; a bool `true`/`false`; a number as
/// written. ONE FORM EVERY READER TAKES ALIKE — the `aoex` dispatcher trims
/// the quotes, systemd's EnvironmentFile and a shell `.` strip them — so a
/// value with a double quote, a backslash or a line break, which the
/// readers would unescape differently, is refused; so is a `$` or a
/// backtick, which a shell sourcing the file (the install drivers do)
/// would expand and the other readers would not.
pub fn env_text(v: &Value) -> Result<String, String> {
    let t = match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if t.chars().any(|c| matches!(c, '"' | '\\' | '$' | '`') || c.is_control()) {
        return Err(format!(
            "`{t}`: a double quote, a backslash, a `$`, a backtick or a control character cannot stand in an environment file — every reader would take it differently"
        ));
    }
    Ok(if t.is_empty() || t.chars().any(|c| c.is_whitespace() || matches!(c, '#' | '\'' | ';' | '&' | '|' | '<' | '>' | '(' | ')')) {
        format!("\"{t}\"")
    } else {
        t
    })
}

/// SET (Some) OR REMOVE (None) one variable of an environment file: the
/// first active line of the name is replaced, any later ones removed (one
/// value, no shadowed duplicates), a missing one appended; every other
/// line and every comment kept. Written whole (tmp + rename), 0644. A
/// file that is not there is created for a set (its directory must be).
pub fn set_env_value(path: &Path, name: &str, value: Option<&str>) -> Result<(), String> {
    set_env_value_as(path, name, &[], value)
}

/// [`set_env_value`] where the variable may stand under a former name too
/// (`also`): the first active line of either is replaced by `name=value`,
/// every other line of either removed.
pub fn set_env_value_as(path: &Path, name: &str, also: &[&str], value: Option<&str>) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut out: Vec<String> = Vec::new();
    let mut done = false;
    for l in text.lines() {
        if line_name(l).is_some_and(|n| n == name || also.contains(&n)) {
            if !done {
                if let Some(v) = value {
                    out.push(format!("{name}={v}"));
                }
                done = true;
            }
            continue;
        }
        out.push(l.to_string());
    }
    if !done {
        match value {
            Some(v) => out.push(format!("{name}={v}")),
            None => return Ok(()),
        }
    }
    let mut body = out.join("\n");
    body.push('\n');
    let dir = path.parent().ok_or_else(|| format!("{}: no directory", path.display()))?;
    // A FAMILY'S OWN DIRECTORY UNDER config/ IS MADE when the installation
    // is there (2026-10-21: `<family>.runs.wl-launch` lives in
    // config/<family>/runs.env for every family, and most have no
    // directory of their own yet); a missing installation is still refused
    if !dir.is_dir() && dir.parent().is_some_and(|p| p.is_dir() && p.file_name().is_some_and(|n| n == "config")) {
        std::fs::create_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    if !dir.is_dir() {
        return Err(format!("{}: no such directory — is the installation there?", dir.display()));
    }
    let tmp = path.with_extension(format!("cfgs.{}.tmp", std::process::id()));
    std::fs::write(&tmp, body).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o644)).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}
