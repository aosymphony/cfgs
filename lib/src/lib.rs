//! cfgs — THE FLEET'S CONFIGURATION (user-ruled 2026-10-15: "i want to
//! change the configs not only in the browser but also on the command line
//! (with an extensive help)"; "configs do not only control the gui" — a
//! family of its own).
//!
//! Every family declares its settings in `specs/configs/settings.yaml`;
//! this library owns that format and everything a reader or a writer of a
//! setting needs, as plain functions over paths and serde values:
//!
//! - [`catalogue`] — the format, the check of a catalogue, the validation
//!   of a value (typed JSON from a browser or text from a command line),
//!   the permission a change needs, when it takes effect;
//! - [`stores`] — where a value lives and how it is read and written: the
//!   per-account preferences, a family GUI daemon's files, the estate's
//!   authorization policy, the installation's environment files;
//! - [`discover`] — the catalogues of the installed families (or of a
//!   fleet of checkouts);
//! - [`groups`] — the fleet's ONE group vocabulary (every setting names
//!   one group; the Configuration window's windows are the groups);
//! - [`layers`] — global and family configuration: the layers of a
//!   setting (global ao · the running product · the family's own · the
//!   account; a forced global over all), resolved identically for the
//!   GUI and `aoex cfgs`;
//! - [`envlayers`] — the same layers for a setting in an environment file
//!   of the installation: the host's line is the global value, a family and
//!   an account may have their own, and the `aoex` dispatcher hands the
//!   value in force to the command it starts;
//! - [`records`] — the estate's records (store `estate-records`): one YAML
//!   file of a family's records in the estate store, a key-value per record
//!   field (`moni.rules.<rule>.interval-secs`), estate-wide or per node;
//! - [`audit`] — the hash-chained record of every change made through
//!   this library's writers (`aoex cfgs list changes`);
//! - [`exchange`] — the configuration as one file (`aoex cfgs export keys |
//!   import keys`): the document's format;
//! - [`notify`] — the change signal (`$AO_DATA/state/cfgs/changed.json`, a
//!   generation and the change, never the value) a running service watches
//!   instead of polling the values;
//! - [`exits`] — the attachments of user exits: at an exit point, the
//!   activity to run, in the same layers (global < product < family,
//!   forced; all matching fire).
//!
//! `aoex cfgs` is built on it, and so is the guip daemon's `settings`
//! module — the browser and the command line write with the same code.

pub mod audit;
pub mod catalogue;
pub mod discover;
mod doc;
pub mod envlayers;
pub mod envs;
pub mod exchange;
pub mod exits;
pub mod groups;
pub mod layers;
pub mod notify;
pub mod records;
pub mod stores;
pub mod units;

pub use catalogue::{allowed, check, parse, permission_for, shown, validate, Catalogue, Choice, Example, GuiCopy, Section, Setting};
pub use fndn_prim::envname;
pub use discover::{fleet, installed, Catalogues, CATALOGUE_REL};
pub use layers::{layered, At, Deps, Layers, Resolved, GLOBAL};

#[cfg(test)]
mod tests;
