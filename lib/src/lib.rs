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
//!   fleet of checkouts).
//!
//! `aoex cfgs` is built on it; the fgui daemon's `settings` module is the
//! same code and moves onto this crate once ao-cfgs carries a cohort tag.

pub mod catalogue;
pub mod discover;
pub mod stores;

pub use catalogue::{allowed, check, parse, permission_for, shown, validate, Catalogue, Choice, Example, GuiCopy, Section, Setting};
pub use discover::{fleet, installed, Catalogues, CATALOGUE_REL};

#[cfg(test)]
mod tests;
