//! ONE DOCUMENT, CHANGED BY ONE WRITER AT A TIME — what every writer of a
//! settings file does the same way:
//!
//! - under the document's lock ([`locked`], `<file>.lock`): two changes at the
//!   same moment — two threads of the GUI, the GUI and the command line, two
//!   nodes on a shared directory — are made one after the other, on what the
//!   one before wrote;
//! - from what is THERE: a file that cannot be read is an error of the change,
//!   never an empty document written over it ([`object`]);
//! - whole and synced ([`replace`]): after a power loss the old content or the
//!   new, never an empty file; a file that was there keeps its mode and owner.

use std::path::Path;

use fndn_prim::durable::{atomic_write, StoreLock};
use serde_json::{Map, Value};

/// `change` under the lock of the document at `path` (its directory is made).
pub(crate) fn locked<R>(path: &Path, change: impl FnOnce() -> Result<R, String>) -> Result<R, String> {
    let _held = StoreLock::exclusive(path).map_err(|e| format!("lock {}: {e}", path.display()))?;
    change()
}

/// The bytes of a document; `None` = it is not there, or holds nothing.
pub(crate) fn bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(b) if b.iter().all(u8::is_ascii_whitespace) => Ok(None),
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e} — nothing was changed", path.display())),
    }
}

/// A document that cannot be understood: what a writer says instead of
/// replacing it.
pub(crate) fn unreadable(path: &Path, why: impl std::fmt::Display) -> String {
    format!("{}: {why} — nothing was changed; put the file right, or move it away to start with an empty one", path.display())
}

/// A JSON object document for a writer.
pub(crate) fn object(path: &Path) -> Result<Option<Map<String, Value>>, String> {
    let Some(b) = bytes(path)? else { return Ok(None) };
    match serde_json::from_slice(&b) {
        Ok(Value::Object(o)) => Ok(Some(o)),
        Ok(_) => Err(unreadable(path, "not a JSON object")),
        Err(e) => Err(unreadable(path, e)),
    }
}

/// Write the document whole. `mode` is a new file's; `always`: also that of a
/// file that was there (a private document), else it keeps its own.
pub(crate) fn replace(path: &Path, body: &[u8], mode: u32, always: bool) -> Result<(), String> {
    use std::os::unix::fs::{chown, MetadataExt, PermissionsExt};
    let said = |e: std::io::Error| format!("{}: {e}", path.display());
    let before = std::fs::metadata(path).ok();
    let mode = before.as_ref().filter(|_| !always).map_or(mode, |m| m.mode() & 0o7777);
    atomic_write(path, body, mode).map_err(said)?;
    if let Some(b) = before {
        // the file of another account stays its own (root may give it back)
        let _ = chown(path, Some(b.uid()), Some(b.gid()));
    }
    // the umask took from the asked mode
    let has = std::fs::metadata(path).map_err(said)?.mode() & 0o7777;
    if has != mode {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).map_err(said)?;
    }
    Ok(())
}
