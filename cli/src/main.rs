//! `aoex cfgs` — EVERY FAMILY'S SETTINGS ON THE COMMAND LINE (user-ruled
//! 2026-10-15: "i want to change the configs not only in the browser but
//! also on the command line (with an extensive help)"; "configs do not
//! only control the gui").
//!
//! The settings are the catalogues the installed families ship
//! (`$AO_HOME/<family>/specs/configs/settings.yaml`, read by cfgs-lib).
//! `help` explains them — with no daemon running; `list keys` and `get key`
//! show the values in force; `set key` and `reset key` change one where it
//! lives:
//!
//! - a family GUI daemon's store (an account's own preferences, a family's
//!   GUI configuration, the estate's authorization policy) THROUGH the
//!   running daemon (`/api/v1/settings`), with the caller's session — the
//!   daemon checks the value and the permission, and an open GUI takes the
//!   change;
//! - an environment file of the installation (`$AO_HOME/config/ao.env`,
//!   `config/<family>.env`) directly — the caller's permission checked
//!   here — and the command names the service to restart. It never
//!   restarts anything.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use cfgs_lib::catalogue::{daemon_store, env_store, records_store, shared_store};
use cfgs_lib::envlayers::{env_layered, host_bound, EnvAt, EnvLayers};
use cfgs_lib::layers::{self, in_view, scope_tag, At, Item, Layers, Resolved, Run, GLOBAL};
use cfgs_lib::{allowed, groups, layered, permission_for, shown, stores, validate, Catalogue, Catalogues, Deps, Setting};
use clap::{Parser, Subcommand};
use serde_json::{json, Value};

/// Every family's key-values: what each one does, its value, and changing it.
///
/// A key-value is named `<family>.<section>.<name>` (guip.tables.max-length,
/// wfen.engine.service-account). `aoex cfgs help` explains every one;
/// `aoex cfgs help <family|section|key>` one part in full.
#[derive(Parser)]
#[command(name = "aoex-cfgs", bin_name = "aoex cfgs", version, disable_help_subcommand = true)]
struct Cli {
    /// Read the catalogues of a fleet of checkouts (`<dir>/ao-*/specs/
    /// configs/settings.yaml`) instead of the installed families (a
    /// development host). Empty = the installed families' catalogues.
    #[arg(long, global = true, env = "AO_CFGS_CATALOGUE_ROOT", value_name = "CATALOGUE_ROOT")]
    catalogue_root: Option<PathBuf>,
    #[command(subcommand)]
    command: Top,
}

#[derive(Subcommand)]
enum Top {
    /// Explain the key-values, or one family, group or key in full.
    ///
    /// Explain the key-values: with no topic the command, the scopes, the
    /// layers, the stores, the permissions and every family's key-values by
    /// group; with a family, a group or a key, that part in full — values
    /// with their meanings, default, where it is stored, who may change it,
    /// when a change counts, examples and the current value.
    Help {
        /// A family (`guip`), a group (`tables`), a family's group
        /// (`guip.tables`) or a key-value (`guip.tables.max-length`).
        topic: Option<String>,
    },
    /// List: keys — every key with its value in force, by group; changes — who changed which; versions — the numbered changes a rollback goes back to.
    List {
        #[command(subcommand)]
        cmd: ListCmd,
    },
    /// Show: key — one key's value in force and where it comes from.
    Get {
        #[command(subcommand)]
        cmd: GetCmd,
    },
    /// Change: key — the value of one key where it lives.
    Set {
        #[command(subcommand)]
        cmd: SetCmd,
    },
    /// Reset to inherited: key — one key, or every key of a group.
    Reset {
        #[command(subcommand)]
        cmd: ResetCmd,
    },
    /// Force a global value: key — one key, or a whole group.
    Force {
        #[command(subcommand)]
        cmd: ForceCmd,
    },
    /// Watch: changes — wait for the next change of a key-value (the change signal).
    Watch {
        #[command(subcommand)]
        cmd: WatchCmd,
    },
    /// Roll out: key — a new value node by node, each through a health gate, rolled back on a failure.
    Rollout {
        #[command(subcommand)]
        cmd: RolloutCmd,
    },
    /// Roll back: change — put back the values of a version of the audit.
    Rollback {
        #[command(subcommand)]
        cmd: RollbackCmd,
    },
    /// Export: keys — the values stored at a layer and the forced keys, as one YAML file.
    Export {
        #[command(subcommand)]
        cmd: ExportCmd,
    },
    /// Import: keys — a file `export keys` wrote, every entry checked before any is written.
    Import {
        #[command(subcommand)]
        cmd: ImportCmd,
    },
    /// Migrate: units — the node's size values to an explicit unit; envs — the
    /// former variables of renamed settings to their derived names.
    Migrate {
        #[command(subcommand)]
        cmd: MigrateCmd,
    },
    /// Write the man pages (`aoex-cfgs.1`, `aoex-cfgs-<verb>.1`).
    #[command(hide = true)]
    GenMan {
        #[arg(long, default_value = "cli/man")]
        out: PathBuf,
    },
    /// Dump the full-fidelity CLI surface spec (`specs/run/cli/cli.yaml`).
    #[command(hide = true, name = "gen-specs-cli")]
    GenSpecsCli {
        #[arg(long, default_value = "specs/run/cli/cli.yaml")]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum ListCmd {
    /// The changes of the key-values: who set, reset or forced which, where,
    /// when, and from what to what.
    ///
    /// The audit of every change made through cfgs (`set key`, `reset key`,
    /// `force key`): `$AO_DATA/state/cfgs/audit.jsonl`, one hash-chained line
    /// per change. With `--key` (or `--group`), its changes only; `--since` a
    /// date or a time (RFC 3339, `2026-11-01`). The chain is checked: a
    /// removed or edited line is reported (exit 1).
    #[command(name = "changes")]
    Changes {
        /// Only the changes of this key. Empty = every change (or --group's).
        #[arg(long, value_name = "KEY", conflicts_with = "group")]
        key: Option<String>,
        /// Only the changes of this group. Empty = every change (or --key's).
        #[arg(long, value_name = "SETTINGS_GROUP")]
        group: Option<String>,
        /// From this date or time on (RFC 3339 prefix, `2026-11-01`).
        #[arg(long)]
        since: Option<String>,
        /// The form of the answer: text or json.
        #[arg(long, value_name = "OUTPUT", value_parser = ["text", "json"], default_value = "text")]
        output: String,
    },
    /// The versions: every change of the audit numbered, the value before
    /// and after, and whether a rollback can put it back.
    ///
    /// Version N is the configuration right after the N-th change; `aoex
    /// cfgs rollback change --to N` goes back to it. With --key only that
    /// key's changes (numbered as in the whole list). The chain is checked
    /// first: a broken chain is refused (exit 1).
    #[command(name = "versions")]
    Versions {
        /// Only the changes of this key. Empty = every change.
        #[arg(long, value_name = "KEY")]
        key: Option<String>,
        /// The form of the answer: text or json.
        #[arg(long, value_name = "OUTPUT", value_parser = ["text", "json"], default_value = "text")]
        output: String,
    },
    /// List the keys by group with their values in force and where each
    /// comes from.
    ///
    /// The keys by group, with their values in force and where each
    /// comes from (global · <product> · own · forced · account).
    #[command(name = "keys")]
    Keys {
        /// Only the keys of this family's catalogue. Empty = every
        /// installed family's.
        #[arg(long = "catalogue-family", value_name = "CATALOGUE_FAMILY")]
        catalogue: Option<String>,
        /// The Configuration of this family: every value as it holds for
        /// it (its own, inherited from global, or forced). Empty = the
        /// global Configuration (family ao).
        #[arg(long, value_name = "FAMILY")]
        family: Option<String>,
        /// Only one group (`aoex cfgs help` lists them).
        #[arg(long, value_name = "SETTINGS_GROUP")]
        group: Option<String>,
        /// Only one scope: user | instance | estate.
        #[arg(long)]
        scope: Option<String>,
        /// The family whose command is running — its values are the
        /// defaults it gives the families it runs (default: AO_RUN_FAMILY).
        #[arg(long = "for", value_name = "RUN_FAMILY", env = "AO_RUN_FAMILY")]
        caller: Option<String>,
        /// The suite the command is started through — its values are the
        /// defaults it gives everything that runs under it (default:
        /// AO_RUN_SUITE).
        #[arg(long, value_name = "RUN_SUITE", env = "AO_RUN_SUITE")]
        suite: Option<String>,
        /// The form of the answer: text or json.
        #[arg(long, value_name = "OUTPUT", value_parser = ["text", "json"], default_value = "text")]
        output: String,
    },
}

#[derive(Subcommand)]
enum GetCmd {
    /// Show the value of one key-value in force and where it comes from.
    ///
    /// One key-value's value in force for a family, where it comes from and
    /// every layer behind it: `get key --key <key>` (the global one) or
    /// `get key --key <key> --family <family>`.
    #[command(name = "key")]
    Key {
        /// The key (`guip.tables.max-length`).
        #[arg(long, value_name = "KEY")]
        key: String,
        /// The family whose value in force is shown. Empty = the global
        /// value (family ao).
        #[arg(long)]
        family: Option<String>,
        /// The account whose value in force is shown (a per-account
        /// key-value; another account's needs `configure` on ao). Empty =
        /// your own account.
        #[arg(long, value_name = "ACCOUNT")]
        account: Option<String>,
        /// A per-node value of the estate's records (a key-value whose help
        /// says it may differ per node): the value in force on that node (its override, else the
        /// estate-wide value). Empty = the estate-wide value.
        #[arg(long, value_name = "NODE")]
        node: Option<String>,

        /// The family whose command is running (default: AO_RUN_FAMILY).
        #[arg(long = "for", value_name = "RUN_FAMILY", env = "AO_RUN_FAMILY")]
        caller: Option<String>,
        /// The suite the command is started through — its values are the
        /// defaults it gives everything that runs under it (default:
        /// AO_RUN_SUITE).
        #[arg(long, value_name = "RUN_SUITE", env = "AO_RUN_SUITE")]
        suite: Option<String>,
        /// The form of the answer: text or json.
        #[arg(long, value_name = "OUTPUT", value_parser = ["text", "json"], default_value = "text")]
        output: String,
    },
}

#[derive(Subcommand)]
enum SetCmd {
    /// Change the value of one key where it lives.
    ///
    /// A layered key-value: without --family your account's own value (a
    /// per-account key-value) or the GLOBAL value (family ao); with --family
    /// F that family's override (`--family ao` is the global one); with
    /// --account A the own value of that account (a per-account key-value). A
    /// key-value forced by global is refused below it. An estate key-value
    /// goes into its environment file — the global value — and the command
    /// names the service that must restart; with --family F it is F's own
    /// value, handed to F's commands. A GUI daemon's switch goes to its
    /// daemon.
    #[command(name = "key")]
    Key {
        /// The key (`guip.tables.max-length`).
        #[arg(long, value_name = "KEY")]
        key: String,
        /// Its new value (`aoex cfgs help <key>` names what is allowed).
        #[arg(long, value_name = "VALUE", allow_hyphen_values = true)]
        value: String,
        /// The family whose value is written (its override; ao = global).
        /// Empty = your account's own value (a per-account key-value), else
        /// the global value (family ao); a GUI daemon's key-value: every
        /// daemon's.
        #[arg(long)]
        family: Option<String>,
        /// The account whose own value is written (a per-account key-value):
        /// it holds for that account alone, in every family, over the family
        /// values — not with --family. Another account than your own needs
        /// `configure` on ao. Empty = your own account (a per-account
        /// key-value without --family).
        #[arg(long, value_name = "ACCOUNT")]
        account: Option<String>,
        /// A per-node value of the estate's records (a key-value whose help
        /// says it may differ per node): that node's override beside the
        /// estate-wide value. Empty = the estate-wide value.
        #[arg(long, value_name = "NODE")]
        node: Option<String>,
        /// true = a DRY RUN: the value checked and the change it would make
        /// reported (where, old → new) — nothing written.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum ResetCmd {
    /// Reset to inherited: the value stored at that layer is removed (an
    /// estate key-value: back to its default). `--group <SETTINGS_GROUP>` resets every
    /// key-value of the group at that layer.
    #[command(name = "key")]
    Key {
        /// The key (or name --group). Empty = --group names the
        /// keys (one of the two is given).
        #[arg(long, value_name = "KEY", required_unless_present = "group")]
        key: Option<String>,
        /// Every key-value of this group.
        #[arg(long, value_name = "SETTINGS_GROUP", conflicts_with = "key")]
        group: Option<String>,
        /// The family whose value is removed (ao = global). Empty = your
        /// account's own value (a per-account key-value), else the global
        /// value (family ao); a GUI daemon's key-value: every daemon's.
        #[arg(long)]
        family: Option<String>,
        /// The account whose own value is removed (a per-account key-value;
        /// not with --family, not with --group). Another account than your
        /// own needs `configure` on ao. Empty = your own account.
        #[arg(long, value_name = "ACCOUNT")]
        account: Option<String>,
        /// A per-node value of the estate's records (a key-value whose help
        /// says it may differ per node): that node's override beside the
        /// estate-wide value. Empty = the estate-wide value.
        #[arg(long, value_name = "NODE")]
        node: Option<String>,
        /// true = a DRY RUN: the value checked and the change it would make
        /// reported (where, old → new) — nothing written.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum MigrateCmd {
    /// Convert every size value of this node to an explicit unit (the size
    /// sweep's node step, before the new binaries go live).
    ///
    /// A size carries its unit: KB MB GB TB are powers of 1000, KiB MiB GiB
    /// TiB powers of 1024; a bare letter (8G) and a bare number are refused
    /// by the new binaries. This finds the values written the old way — the
    /// size settings of the environment files (the bench sizes, the OSD
    /// memory target, the vvft class caps' memory=, the wfen broker sizes,
    /// the guip worker memory cap, wl.env's MEMORY_LIMIT), the tape
    /// libraries' capacity, and the stored objects (every family's policies,
    /// wfen's stored workflows, commands and schedules, the broker's bus
    /// definitions) — and rewrites each with its family's former reading (a
    /// bare letter was binary: 8G → 8GiB; where KB/MB/GB were read as binary
    /// too, 4GB → 4GiB). Every change goes into cfgs' audit (before and
    /// after). A policy's version history is left as it was written. Needs
    /// `configure` on ao; it restarts nothing. The install runs it itself,
    /// before a family's units restart.
    #[command(name = "units")]
    Units {
        /// true = a DRY RUN: every value it would convert listed (file,
        /// line, key, before → after) — nothing written.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
        /// true = the ACTIVATION CHECK: exit 1 while a value without its unit
        /// remains (the install converts, then runs it before a family's
        /// units restart) — nothing written.
        #[arg(long, value_name = "CHECK", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        check: bool,
        /// THE INSTALLER'S RUN (hidden; ao-ao deploy/host/migrate-units.sh,
        /// before a family's units restart): the conversion without a
        /// session — an install has none. Taken only from the operating-system
        /// account that owns the installation or its data (or root), which
        /// writes these files anyway; the audit names it `install:<account>`.
        #[arg(long, hide = true, value_name = "INSTALLER", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        installer: bool,
    },
    /// Rename the former variables this node's environment files still hold
    /// to the names derived from the settings' keys.
    ///
    /// A setting's variable is derived from its key: <family>.<group>.<key>
    /// lives in AO_<FAMILY>_<GROUP>_<KEY> (bnch.bench.cephfs.size in
    /// AO_BNCH_BENCH_CEPHFS_SIZE, ctpl.http.listen in AO_CTPL_HTTP_LISTEN). A
    /// renamed setting names its former variable (AO_BENCH_CEPHFS_SIZE,
    /// CTPL_LISTEN) and the release from which it is refused; until then
    /// every reader takes the derived name first, the former one after, and
    /// from then on no reader takes it. This renames each former line (the
    /// value, its quotes and comment kept); a file that holds both names
    /// keeps the derived one and loses the former line. The install runs it
    /// and stops an activation while a former name remains. Every rename
    /// goes into cfgs' audit. Needs `configure` on ao; it restarts nothing.
    #[command(name = "envs")]
    Envs {
        /// true = a DRY RUN: every line it would rename listed (file, line,
        /// key, former → derived name) — nothing written.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
        /// true = THE CHECK: exit 1 while a former variable remains — nothing
        /// written.
        #[arg(long, value_name = "CHECK", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        check: bool,
        /// THE INSTALLER'S RUN (hidden; ao-ao deploy/host/migrate-units.sh,
        /// before a family's units restart): the renames without a session,
        /// taken only from root or the account that owns the installation or
        /// its data; the audit names it `install:<account>`.
        #[arg(long, hide = true, value_name = "INSTALLER", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        installer: bool,
    },
}

#[derive(Subcommand)]
enum WatchCmd {
    /// Wait for the next change of a key-value and say it (key, layer,
    /// family, action, generation — never the value).
    ///
    /// Every change cfgs's writers make (the command line, the GUI, an
    /// import, a rollback) rewrites the change signal
    /// `$AO_DATA/state/cfgs/changed.json`: a generation that only grows and
    /// the change. This waits — woken by the file system, not by polling the
    /// values — until a generation after --after (default: the one now, so
    /// the next change) and prints it; a service or a script reloads what it
    /// needs. Exit 0 with the change; 1 when none came within
    /// --timeout-secs. The signal is this node's.
    #[command(name = "changes")]
    Changes {
        /// Answer the first change after this generation. Empty = the
        /// generation now (wait for the next change).
        #[arg(long, value_name = "GENERATION")]
        after: Option<u64>,
        /// How long to wait, in seconds.
        #[arg(long = "timeout-secs", value_name = "TIMEOUT_SECS", default_value_t = 60)]
        timeout_secs: u64,
        /// The form of the answer: text or json.
        #[arg(long, value_name = "OUTPUT", value_parser = ["text", "json"], default_value = "text")]
        output: String,
    },
}

#[derive(Subcommand)]
enum RolloutCmd {
    /// Roll a new value out node by node: each node's override, the bake
    /// time, the health gate; a failed gate puts the nodes done back.
    ///
    /// For a key-value of the estate's records that may differ per node
    /// (its help says "a node may override it"). In the order of --nodes:
    /// the value is set as that node's override, the rollout waits
    /// --bake-secs, then runs the health gate for that node — --health-command
    /// (`{node}` is the node's name), else the setting
    /// cfgs.rollout.health-command, else `aoex hlth status --scope ao --node
    /// true --url http://{node}:7899` (exit 0 pass, 1 warn, 2 fail). A gate
    /// that fails (a warn too with --allow-warn false) puts every node done
    /// back to its override before (or none), in reverse order, and ends
    /// with exit 1 naming the node and the gate's answer; the estate value
    /// is not touched. When every node passed, the value becomes the
    /// estate-wide value and the rollout's node overrides are taken out.
    /// Every write is in the audit, marked `via rollout <key>`. Needs the
    /// permission `set key` needs. cfgs restarts nothing.
    #[command(name = "key")]
    Key {
        /// The key-value (a record key names its record:
        /// `moni.rules.host.interval-secs`).
        #[arg(long, value_name = "KEY")]
        key: String,
        /// The new value (`aoex cfgs help <key>` names what is allowed).
        #[arg(long, value_name = "VALUE", allow_hyphen_values = true)]
        value: String,
        /// The nodes, in the order of the rollout (comma-separated: ao01,ao02,ao03).
        #[arg(long, value_name = "NODES", value_delimiter = ',', required = true)]
        nodes: Vec<String>,
        /// How long each node runs with the new value before its gate, in seconds.
        #[arg(long = "bake-secs", value_name = "BAKE_SECS", default_value_t = 30)]
        bake_secs: u64,
        /// The health gate for one node, `{node}` its name (a shell command:
        /// exit 0 pass, 1 warn, other fail). Empty = the setting
        /// cfgs.rollout.health-command, else hlth's verdict of the node.
        #[arg(long = "health-command", env = "AO_CFGS_ROLLOUT_HEALTH_COMMAND", value_name = "HEALTH_COMMAND")]
        health_command: Option<String>,
        /// true (the default) = a warn (exit 1) passes the gate; false = only a pass.
        #[arg(long = "allow-warn", value_name = "ALLOW_WARN", action = clap::ArgAction::Set, default_value_t = true)]
        allow_warn: bool,
        /// true = a DRY RUN: the steps listed (node, value before → after,
        /// the gate) — nothing written, no gate run.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum RollbackCmd {
    /// Put back the values of a version: every key-value changed after
    /// change N gets the value it had before.
    ///
    /// Version N is the configuration right after the N-th line of the
    /// audit (`aoex cfgs list versions` numbers them; 0 = before the first
    /// change). For every key-value and layer changed after N (with --key,
    /// that key only) the value before its first change after N is put back
    /// — written as `set key`, `reset key` or `force key` write it, with
    /// their permission, each in the audit marked `via rollback to N`. Every
    /// value is checked against today's catalogue first; one it no longer
    /// takes refuses the rollback, nothing written. A GUI daemon's switch and
    /// the conversions of `migrate` are named and left as they are. The
    /// chain must be unbroken.
    #[command(name = "change")]
    Change {
        /// The version to go back to: the number of the last change kept
        /// (`list versions`); 0 = before the first change.
        #[arg(long, value_name = "VERSION")]
        to: usize,
        /// Only this key's changes. Empty = every key changed after the version.
        #[arg(long, value_name = "KEY")]
        key: Option<String>,
        /// true = a DRY RUN: every value it would put back listed — nothing written.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum ExportCmd {
    /// Write the configuration as one YAML file: every value stored at a
    /// layer and every forced key.
    ///
    /// The values stored at a layer — global (family ao), a family's own,
    /// the host's environment line, the estate's records and a node's
    /// override — and the keys forced by global, of the whole estate, of
    /// one family's catalogue (--catalogue-family) or of one group
    /// (--group). The accounts' own values and a GUI daemon's running
    /// switches are no part of it. `import keys` reads the file back. The
    /// file is written whole, mode 0600; without --file the document goes
    /// to stdout. It changes nothing.
    #[command(name = "keys")]
    Keys {
        /// Only the keys of this family's catalogue. Empty = every
        /// installed family's.
        #[arg(long = "catalogue-family", value_name = "CATALOGUE_FAMILY")]
        catalogue: Option<String>,
        /// Only one group (`aoex cfgs help` lists them). Empty = every group.
        #[arg(long, value_name = "SETTINGS_GROUP")]
        group: Option<String>,
        /// The file written. Empty or `-` = stdout.
        #[arg(long, value_name = "FILE")]
        file: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum ImportCmd {
    /// Write the values of a file `export keys` wrote — every entry checked
    /// before any is written.
    ///
    /// Every entry is checked first: the key known, the value valid for it,
    /// the layer one the key has, the family and the node named where the
    /// layer needs them. One that fails refuses the whole file, each failing
    /// entry named, and nothing is written. Then every value not already
    /// stored is written as `set key` writes it (its permission, its line in
    /// the audit, marked `via import`), and the forced keys are forced. A
    /// value the file does not name is left as it is; a force is never
    /// lifted by an import.
    #[command(name = "keys")]
    Keys {
        /// The file `export keys` wrote (`-` = stdin).
        #[arg(long, value_name = "FILE")]
        file: PathBuf,
        /// true = a DRY RUN: every value it would write listed, every check
        /// made — nothing written.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum ForceCmd {
    /// FORCE a global value over every family and account — one key or
    /// a whole group; `--clear true` lifts it. Needs `configure` on ao.
    #[command(name = "key")]
    Key {
        /// The key (or name --group). Empty = --group names the keys (one
        /// of the two is given).
        #[arg(long, value_name = "KEY", required_unless_present = "group")]
        key: Option<String>,
        /// Every key of this group.
        #[arg(long, value_name = "SETTINGS_GROUP", conflicts_with = "key")]
        group: Option<String>,
        /// true = lift the force.
        #[arg(long, value_name = "CLEAR", action = clap::ArgAction::Set, default_value_t = false)]
        clear: bool,
        /// true = a DRY RUN: the value checked and the change it would make
        /// reported (where, old → new) — nothing written.
        #[arg(long = "dry-run", value_name = "DRY_RUN", num_args = 0..=1, default_missing_value = "true",
              action = clap::ArgAction::Set, default_value_t = false)]
        dry_run: bool,
    },
}

/// THE RELEASED FORMS RENAMED (verb first, every command names its object,
/// the key): `aoex cfgs get <key>` is `aoex cfgs get key --key <key>`,
/// `set <key> <value>` is `set key --key <key> --value <value>`, …
/// A released form is REFUSED with the new command (exit 2), never run —
/// as a renamed family is by the `aoex` dispatcher. The verb followed by its
/// object (in either number), by the router's `policy` (`get policy`, `set
/// policy`) or by a help flag is no released form (a verb alone is one:
/// `aoex cfgs list` was the whole list; `history` is `list changes`); the other order
/// (`key get`) is the command (ao-clap `command_spec::syntax_order`).
/// The former object words `kv` and `kvs` (`set kv <key> <value>`, `list
/// kvs`) are no released form of this kind: the family's former forms
/// (`specs/run/cli/former.yaml`, ao-clap `command_spec::former`) read them
/// as `set key` and `list keys`.
const RENAMED: &[(&str, &str)] = &[("list", "keys"), ("get", "key"), ("set", "key"), ("reset", "key"), ("force", "key")];

/// Every object word of a renamed verb (either number, and the former
/// ones): a verb followed by one of them is the new form, a former form the
/// shared layer rewrites, or a wrong object the parser names.
const OBJECTS: &[&str] = &["key", "keys", "kv", "kvs", "change", "changes", "version", "versions"];

/// The released one-word commands renamed to other words: `history` is
/// `list changes`.
const RENAMED_WORDS: &[(&str, &str)] = &[("history", "list changes")];

/// The global options before the command that take a value.
const WITH_VALUE: &[&str] = &["--catalogue-root", "--policy", "--cfgs-policy"];

/// The refusal of a released form (`argv` without the binary), `None` for
/// every other call.
fn released_form(argv: &[String]) -> Option<String> {
    let mut off = 0;
    while off < argv.len() && argv[off].starts_with('-') && argv[off] != "--" {
        off += if WITH_VALUE.contains(&argv[off].as_str()) { 2 } else { 1 };
    }
    let verb = argv.get(off)?;
    if let Some((_, new)) = RENAMED_WORDS.iter().find(|(o, _)| o == verb) {
        return Some(format!("aoex cfgs {verb}: renamed to `{new}` — `aoex cfgs {new} --help`"));
    }
    let (_, object) = RENAMED.iter().find(|(v, _)| v == verb)?;
    match argv.get(off + 1).map(String::as_str) {
        Some("-h" | "--help" | "policy") => return None,
        Some(n) if OBJECTS.contains(&n) => return None,
        _ => {}
    }
    Some(format!("aoex cfgs {verb}: renamed to `{verb} {object}` — `aoex cfgs {verb} {object} --help`"))
}

/// An empty `AO_CFGS_CATALOGUE_ROOT` (the setting's default, written into an
/// environment file) means "not set": clap would refuse it as a value the
/// option needs.
fn drop_empty_env() {
    if std::env::var_os("AO_CFGS_CATALOGUE_ROOT").is_some_and(|v| v.is_empty()) {
        std::env::remove_var("AO_CFGS_CATALOGUE_ROOT");
    }
}
/// THE FAMILY'S REST API (`aoex cfgs serve [--listen ADDR]`, the fleet's
/// REST doctrine, ao-ao docs/md/rest-api.md): the activities of the command
/// spec over HTTP — cfgs is not on the shared router, so it answers `serve`
/// itself, before its parser.
fn rest_family() -> command_spec::router::Family {
    command_spec::router::Family {
        name: "cfgs",
        env_prefix: "CFGS",
        share_dir: "ao-cfgs",
        spec_path: "specs/run/cli/cli.yaml",
        routable_verbs: &[],
        workflow_verbs: &[],
        mode_defaults: &[],
        compiled_verbs: &[],
        restart_verbs: &[],
        idempotent_verbs: &[],
        surface: &[],
        source_wf_dir: Some(concat!(env!("CARGO_MANIFEST_DIR"), "/../specs/run/wf")),
        inline_flag: None,
    }
}

/// `aoex cfgs serve …` → the server, else `None` (the parser's turn).
fn serve_if_asked() -> Option<ExitCode> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.first().map(String::as_str) != Some(command_spec::rest::SERVE_VERB) {
        return None;
    }
    Some(match command_spec::rest::server::serve_main(&rest_family(), &argv[1..], command_spec::rest::server::Options::default()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    })
}


fn main() -> ExitCode {
    // the release this binary was built from: `--version`, `info`, the GUI
    command_spec::release_main!();
    if let Some(code) = serve_if_asked() {
        return code;
    }
    drop_empty_env();
    // a released form (`get <key>`, `set <key> <value>`, …) is refused with
    // its new command
    if let Some(m) = released_form(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{m}");
        return ExitCode::from(2);
    }
    // the fleet policy: set | get policy, --policy P | none, the default policy
    let cli = command_spec::clap_bridge::parse_with_policy::<Cli>();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("aoex cfgs: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    if let Top::GenMan { out } = &cli.command {
        return gen_man(out);
    }
    if let Top::GenSpecsCli { out } = &cli.command {
        return gen_specs_cli(out);
    }
    run_in(&Env::from_process(), cli)
}

/// Run one parsed command against the installation's roots `env`.
fn run_in(env: &Env, cli: Cli) -> Result<(), String> {
    let cats = catalogues(env, cli.catalogue_root.as_deref());
    for p in &cats.problems {
        eprintln!("aoex cfgs: warning: {p}");
    }
    let deps = deps(env, cli.catalogue_root.as_deref());
    let ctx = Ctx { env, cats: &cats, deps: &deps, dry: false, account: None };
    match cli.command {
        Top::Help { topic } => help(&ctx, topic.as_deref()),
        Top::List { cmd: ListCmd::Keys { catalogue, family, group, scope, caller, suite, output } } => {
            let suite = suite_of(&ctx, suite);
            list(&ctx, catalogue.as_deref(), family.as_deref(), group.as_deref(), scope.as_deref(), Run { suite: suite.as_deref(), caller: caller.as_deref() }, output == "json")
        }
        Top::Get { cmd: GetCmd::Key { key, family, account, node, caller, suite, output } } => {
            let json = output == "json";
            if let Some(n) = node.as_deref() {
                return get_record(&ctx, &key, Some(n), json);
            }
            let account = named(account);
            if let Some(a) = &account {
                of_account(&ctx, find(ctx.cats, &key)?, a, None, None)?;
            }
            let suite = suite_of(&ctx, suite);
            get(&Ctx { account: account.as_deref(), ..ctx }, &key, family.as_deref(), Run { suite: suite.as_deref(), caller: caller.as_deref() }, json)
        }
        Top::Set { cmd: SetCmd::Key { key, value, family, account, node, dry_run } } => match named(account) {
            Some(a) => {
                let ctx = Ctx { dry: dry_run, ..ctx };
                exchange::set_once(&ctx, &format!("{key} of {a}"), &value, None, || change_account(&ctx, &key, Some(Value::String(value.clone())), &a, family.as_deref(), node.as_deref()))
            }
            None => {
                let ctx = Ctx { dry: dry_run, ..ctx };
                exchange::set_once(&ctx, &key, &value, family.as_deref(), || change_at(&ctx, &key, Some(Value::String(value.clone())), family.as_deref(), node.as_deref()))
            }
        },
        Top::Reset { cmd: ResetCmd::Key { key: Some(key), family, account, node, dry_run, .. } } => match named(account) {
            Some(a) => change_account(&Ctx { dry: dry_run, ..ctx }, &key, None, &a, family.as_deref(), node.as_deref()),
            None => change_at(&Ctx { dry: dry_run, ..ctx }, &key, None, family.as_deref(), node.as_deref()),
        },
        Top::Reset { cmd: ResetCmd::Key { key: None, account: Some(a), .. } } if !a.trim().is_empty() => Err(format!("--account {}: one key-value at a time — name --key (a group is reset at a family's layer, or for your own account)", a.trim())),
        Top::Reset { cmd: ResetCmd::Key { key: None, group, family, dry_run, .. } } => reset_group(&Ctx { dry: dry_run, ..ctx }, group.as_deref().unwrap_or_default(), family.as_deref()),
        Top::Force { cmd: ForceCmd::Key { key, group, clear, dry_run } } => force(&Ctx { dry: dry_run, ..ctx }, key.as_deref().or(group.as_deref()).unwrap_or_default(), !clear),
        Top::List { cmd: ListCmd::Changes { key, group, since, output } } => history(&ctx, key.as_deref().or(group.as_deref()), since.as_deref(), output == "json"),
        Top::Watch { cmd: WatchCmd::Changes { after, timeout_secs, output } } => watch_changes(&ctx, after, timeout_secs, output == "json"),
        Top::Rollout { cmd: RolloutCmd::Key { key, value, nodes, bake_secs, health_command, allow_warn, dry_run } } => {
            rollout::rollout(&Ctx { dry: dry_run, ..ctx }, &key, &value, &nodes, bake_secs, named(health_command).as_deref(), allow_warn)
        }
        Top::List { cmd: ListCmd::Versions { key, output } } => versions::list(&ctx, named(key).as_deref(), output == "json"),
        Top::Rollback { cmd: RollbackCmd::Change { to, key, dry_run } } => versions::rollback(&Ctx { dry: dry_run, ..ctx }, to, named(key).as_deref()),
        Top::Export { cmd: ExportCmd::Keys { catalogue, group, file } } => exchange::export(&ctx, named(catalogue).as_deref(), named(group).as_deref(), file.as_deref().filter(|f| !f.as_os_str().is_empty())),
        Top::Import { cmd: ImportCmd::Keys { file, dry_run } } => exchange::import(&Ctx { dry: dry_run, ..ctx }, &file),
        Top::Migrate { cmd: MigrateCmd::Units { dry_run, check, installer } } => migrate_units(&Ctx { dry: dry_run, ..ctx }, check, installer),
        Top::Migrate { cmd: MigrateCmd::Envs { dry_run, check, installer } } => migrate_envs(&Ctx { dry: dry_run, ..ctx }, check, installer),
        Top::GenMan { .. } | Top::GenSpecsCli { .. } => unreachable!(),
    }
}

/// `migrate units`: list, check, or convert the node's size values
/// (cfgs_lib::units), each conversion in the audit. File by file: a file
/// that cannot be rewritten is named and fails the command after the others
/// were converted — what was converted is in the audit either way.
fn migrate_units(ctx: &Ctx, check: bool, installer: bool) -> Result<(), String> {
    let env = ctx.env;
    let found = cfgs_lib::units::scan(&env.ao_home, env.ao_data.as_deref());
    if found.is_empty() {
        println!("every size value of this node carries its unit — nothing to convert ({}{})", env.ao_home.display(), env.ao_data.as_ref().map(|d| format!(", {}", d.display())).unwrap_or_default());
        return Ok(());
    }
    for c in &found {
        println!("{}:{}  {}  {} → {}", c.file.display(), c.line, c.key, c.before, c.after);
    }
    let mut by_file: std::collections::BTreeMap<&Path, Vec<cfgs_lib::units::Change>> = std::collections::BTreeMap::new();
    for c in &found {
        by_file.entry(c.file.as_path()).or_default().push(c.clone());
    }
    let files = by_file.len();
    if check {
        return Err(format!("{} size value(s) in {files} file(s) carry no unit — `aoex cfgs migrate units` converts them (the new binaries refuse them)", found.len()));
    }
    if ctx.dry {
        dry_said(&format!("{} size value(s) in {files} file(s), as listed", found.len()));
        return Ok(());
    }
    let account = if installer {
        Some(format!("install:{}", installer_account(env)?))
    } else {
        require_on(env, "configure", Some("ao"))?;
        None
    };
    let (mut values, mut done, mut failed) = (0, 0, Vec::new());
    for cs in by_file.values() {
        match cfgs_lib::units::apply(cs) {
            Ok(()) => {
                for c in cs {
                    // the file the value lives in stands where a family layer's family does
                    audit_as(env, account.clone(), "migrate-units", &format!("{}:{}", c.key, c.line), "host", &c.file.display().to_string(), Some(Value::String(c.before.clone())), Some(Value::String(c.after.clone())));
                }
                values += cs.len();
                done += 1;
            }
            Err(e) => failed.push(e),
        }
    }
    if done > 0 {
        println!("converted {values} size value(s) in {done} file(s); a service reads its environment file when it starts — restart the families whose files changed");
    }
    if failed.is_empty() {
        return Ok(());
    }
    Err(format!("{} file(s) not converted — {}", failed.len(), failed.join("; ")))
}

/// `migrate envs`: list, check, or rename the former variables of the
/// node's environment files (cfgs_lib::envs), each rename in the audit.
fn migrate_envs(ctx: &Ctx, check: bool, installer: bool) -> Result<(), String> {
    let env = ctx.env;
    let cats = catalogues(env, None);
    let found = cfgs_lib::envs::scan(&env.ao_home, cats.families.iter().flat_map(|(c, _)| c.settings.iter()));
    if found.is_empty() {
        println!("every renamed setting of this node is under its derived variable — nothing to rename ({})", env.ao_home.display());
        return Ok(());
    }
    for r in &found {
        let refused = if r.refused { format!("   (refused since {}: no reader takes it)", r.until) } else { String::new() };
        if r.shadowed {
            println!("{}:{}  {}  {} — dropped, {} is there and wins{refused}", r.file.display(), r.line, r.key, r.from, r.to);
        } else {
            println!("{}:{}  {}  {} → {}{refused}", r.file.display(), r.line, r.key, r.from, r.to);
        }
    }
    let mut by_file: std::collections::BTreeMap<&Path, Vec<cfgs_lib::envs::Rename>> = std::collections::BTreeMap::new();
    for r in &found {
        by_file.entry(r.file.as_path()).or_default().push(r.clone());
    }
    let files = by_file.len();
    if check {
        let refused = found.iter().filter(|r| r.refused).count();
        let why = if refused > 0 { format!("{refused} of them refused already — no reader takes an old name past its release") } else { "their alias ends with its release".to_string() };
        return Err(format!("{} former variable(s) in {files} file(s) — `aoex cfgs migrate envs` renames them ({why})", found.len()));
    }
    if ctx.dry {
        dry_said(&format!("{} former variable(s) in {files} file(s), as listed", found.len()));
        return Ok(());
    }
    let account = if installer {
        Some(format!("install:{}", installer_account(env)?))
    } else {
        require_on(env, "configure", Some("ao"))?;
        None
    };
    let (mut lines, mut done, mut failed) = (0, 0, Vec::new());
    for (file, rs) in &by_file {
        match cfgs_lib::envs::apply(file, rs) {
            Ok(()) => {
                for r in rs {
                    audit_as(env, account.clone(), "migrate-envs", &r.key, "host", &r.file.display().to_string(), Some(Value::String(r.from.clone())), Some(Value::String(r.to.clone())));
                }
                lines += rs.len();
                done += 1;
            }
            Err(e) => failed.push(e),
        }
    }
    if done > 0 {
        println!("renamed {lines} former variable(s) in {done} file(s); a service reads its environment file when it starts — restart the families whose files changed");
    }
    if failed.is_empty() {
        return Ok(());
    }
    Err(format!("{} file(s) not renamed — {}", failed.len(), failed.join("; ")))
}

/// THE INSTALLER'S ACCOUNT (`migrate units --installer`): the
/// operating-system account of this process, taken only when it is root or
/// owns the installation (`$AO_HOME`) or its data (`$AO_DATA`) — the account
/// an install runs as, which writes these files with or without cfgs.
fn installer_account(env: &Env) -> Result<String, String> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata("/proc/self").map(|m| m.uid()).map_err(|e| format!("--installer: this process's account cannot be read (/proc/self: {e})"))?;
    let owns = |p: &Path| std::fs::metadata(p).is_ok_and(|m| m.uid() == uid);
    if uid == 0 || owns(&env.ao_home) || env.ao_data.as_deref().is_some_and(owns) {
        return Ok(stores::local_user());
    }
    Err(format!("--installer is the install's own run: only root or the account that owns {} (or its data) — log in and run `aoex cfgs migrate units`", env.ao_home.display()))
}

/// What every verb reads: the roots, the catalogues and the closure.
struct Ctx<'a> {
    env: &'a Env,
    cats: &'a Catalogues,
    deps: &'a Deps,
    /// A DRY RUN: every check made, the change reported, nothing written.
    dry: bool,
    /// `get key --account A`: the account whose value in force is shown
    /// (None: the caller's own).
    account: Option<&'a str>,
}

/// An option's value that names something: an empty one (a card's
/// `--account ""`) names nothing.
fn named(v: Option<String>) -> Option<String> {
    v.map(|x| x.trim().to_string()).filter(|x| !x.is_empty())
}

/// THE INSTALL CLOSURE (ao-ao specs/deploy/family-deps.yaml): of the fleet
/// named, else of the installed family ao, else of the recorded fleet.
fn deps(env: &Env, root: Option<&Path>) -> Deps {
    if let Some(r) = root {
        return Deps::fleet(r);
    }
    let d = Deps::installed(&env.ao_home);
    if !d.is_empty() {
        return d;
    }
    match std::env::var("AO_FLEET_ROOT").ok().filter(|v| !v.is_empty()) {
        Some(f) => Deps::fleet(Path::new(&f)),
        None => d,
    }
}

// ── the estate ─────────────────────────────────────────────────────

/// The installation and data roots — the `aoex` dispatcher sets both from
/// `$AO_HOME/config/ao.env`. Never a guess for AO_DATA: without it nothing
/// that lives there is read or written.
struct Env {
    ao_home: PathBuf,
    ao_data: Option<PathBuf>,
}

impl Env {
    fn from_process() -> Self {
        Env { ao_home: fndn_prim::place::ao_home(&|k| std::env::var(k).ok()), ao_data: fndn_prim::place::Roots::now().data_named().map(Path::to_path_buf) }
    }
    fn data(&self) -> Result<&Path, String> {
        self.ao_data.as_deref().ok_or_else(|| "AO_DATA is not set — the `aoex` dispatcher sets it from $AO_HOME/config/ao.env".to_string())
    }
}

/// The catalogues: a fleet of checkouts when named, else the installed
/// families; with none installed, the fleet the installation records
/// (AO_FLEET_ROOT, a development host).
fn catalogues(env: &Env, root: Option<&Path>) -> Catalogues {
    if let Some(r) = root {
        return cfgs_lib::fleet(r);
    }
    let c = cfgs_lib::installed(&env.ao_home);
    if !c.is_empty() {
        return c;
    }
    match std::env::var("AO_FLEET_ROOT").ok().filter(|v| !v.is_empty()) {
        Some(f) => cfgs_lib::fleet(Path::new(&f)),
        None => c,
    }
}

fn find<'a>(cats: &'a Catalogues, key: &str) -> Result<&'a Setting, String> {
    if cats.is_empty() {
        return Err("no family ships a key-value catalogue here — none installed under AO_HOME (or name --catalogue-root)".into());
    }
    if let Some(s) = cats.setting(key) {
        if s.key != key && s.record_of(key).is_none() {
            eprintln!("note: `{key}` is the former name of `{}` — it is accepted for one release; use `{}`", s.key, s.key);
        }
        return Ok(s);
    }
    if let Some(why) = cats.old_name(key) {
        return Err(why);
    }
    cats.setting(key).ok_or_else(|| {
        let near: Vec<&str> = cats.all().map(|(_, s)| s.key.as_str()).filter(|k| k.starts_with(key.split('.').next().unwrap_or("")) && !key.is_empty()).take(8).collect();
        if near.is_empty() {
            format!("unknown key-value `{key}` — `aoex cfgs help` lists them")
        } else {
            format!("unknown key-value `{key}` — of that family: {}", near.join(", "))
        }
    })
}

// ── the GUI daemons ────────────────────────────────────────────────

/// What became of a request to one family's daemon.
enum Reach {
    Ok(Value),
    /// The daemon answered with a refusal: its status and reason.
    Refused(u16, String),
    /// Nothing listens, or no answer in time.
    Unreachable,
}

/// THE FAMILY GUI DAEMONS of the estate: `$AO_DATA/ao/guip-ports.map`
/// (family → port, on this host's loopback), the caller's session sent
/// along.
struct Daemons {
    ports: Vec<(String, u16)>,
    session: Option<String>,
    agent: ureq::Agent,
    rows: std::cell::RefCell<BTreeMap<String, Option<Value>>>,
}

impl Daemons {
    fn new(env: &Env) -> Self {
        let ports = env
            .ao_data
            .as_ref()
            .and_then(|d| std::fs::read_to_string(d.join("ao").join("guip-ports.map")).ok())
            .map(|t| {
                t.lines()
                    .filter_map(|l| {
                        let mut it = l.split_whitespace();
                        let f = it.next()?;
                        let p = it.next()?.parse().ok()?;
                        (!f.starts_with('#')).then(|| (f.to_string(), p))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_millis(800)).timeout(Duration::from_secs(15)).build();
        Daemons { ports, session: usrl_lib::current_session(), agent, rows: Default::default() }
    }

    fn port(&self, family: &str) -> Option<u16> {
        self.ports.iter().find(|(f, _)| f == family).map(|(_, p)| *p)
    }

    fn call(&self, family: &str, method: &str, path: &str, body: Option<Value>) -> Reach {
        let Some(port) = self.port(family) else {
            return Reach::Unreachable;
        };
        let url = format!("http://127.0.0.1:{port}{path}");
        let mut req = self.agent.request(method, &url);
        if let Some(t) = &self.session {
            req = req.set("Authorization", &format!("Bearer {t}"));
        }
        let res = match body {
            Some(b) => req.send_json(b),
            None => req.call(),
        };
        match res {
            Ok(r) => match r.into_json::<Value>() {
                Ok(v) => Reach::Ok(v),
                // a daemon without the settings routes answers an unknown
                // path with the GUI's page
                Err(_) => Reach::Refused(0, "this daemon has no settings routes yet — install the guip family and restart the estate".into()),
            },
            Err(ureq::Error::Status(code, r)) => {
                let why = r.into_json::<Value>().ok().and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string)).unwrap_or_default();
                let why = match code {
                    404 | 405 if why.is_empty() || !path.contains("/settings/") => {
                        "this daemon has no settings routes yet — install the guip family and restart the estate".to_string()
                    }
                    _ if why.is_empty() => format!("HTTP {code}"),
                    _ => why,
                };
                Reach::Refused(code, why)
            }
            Err(_) => Reach::Unreachable,
        }
    }

    /// One family's settings rows (GET /api/v1/settings), cached.
    fn rows(&self, family: &str) -> Option<Value> {
        if let Some(v) = self.rows.borrow().get(family) {
            return v.clone();
        }
        let v = match self.call(family, "GET", "/api/v1/settings", None) {
            Reach::Ok(v) => Some(v),
            _ => None,
        };
        self.rows.borrow_mut().insert(family.to_string(), v.clone());
        v
    }

    /// The setting's row as one family's daemon serves it.
    fn row(&self, family: &str, key: &str) -> Option<Value> {
        self.rows(family)?.get("settings")?.as_array()?.iter().find(|r| r.get("key").and_then(|k| k.as_str()) == Some(key)).cloned()
    }

    /// The daemon to ask about a store shared by every family: `ao` first
    /// (the platform's own), else any that answers.
    fn any(&self) -> Option<String> {
        let mut order: Vec<&str> = self.ports.iter().map(|(f, _)| f.as_str()).collect();
        order.sort_by_key(|f| (*f != "ao", *f));
        order.into_iter().find(|f| self.rows(f).is_some()).map(str::to_string)
    }
}

// ── values in force ────────────────────────────────────────────────

/// A value and where it comes from.
struct Current {
    value: Value,
    source: String,
}

fn typed_or_default(s: &Setting, v: Option<Value>, from: &str) -> Current {
    match v.and_then(|v| validate(s, &v).ok()) {
        Some(v) => Current { value: v, source: from.into() },
        None => Current { value: s.default.clone(), source: "default".into() },
    }
}

/// The account a user setting belongs to, read here (no daemon): the
/// session's account, or the OS user on an estate without accounts.
fn caller(env: &Env) -> Result<Option<String>, String> {
    let Some(auth) = accounts(env)? else {
        return Ok(Some(stores::local_user()));
    };
    Ok(usrl_lib::current_session().and_then(|t| auth.session(&t)).map(|i| i.user))
}

/// The account whose value is read: the one `--account` names, else the
/// caller's.
fn whose(ctx: &Ctx) -> Result<Option<String>, String> {
    match ctx.account {
        Some(a) => Ok(Some(a.to_string())),
        None => caller(ctx.env),
    }
}

/// THE ESTATE'S ACCOUNTS, when it has any: None for an estate without an
/// account store (local mode). Never opened where there is no store — the
/// account plane would make its session key there. The store is where
/// op/usrm opens it (`usrl_lib::users_file_in`: `AO_USERS_FILE`, else
/// `<data>/ao/users.toml`).
fn accounts(env: &Env) -> Result<Option<usrl_lib::Auth>, String> {
    let users = usrl_lib::users_file_in(&env.data()?);
    if !users.is_file() {
        return Ok(None);
    }
    let auth = usrl_lib::Auth::with_paths(users, roles_file(env));
    Ok(auth.enrolled().then_some(auth))
}

fn roles_file(env: &Env) -> PathBuf {
    std::env::var("AO_ROLES_FILE").ok().filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| env.ao_home.join("config").join("roles.yaml"))
}

/// A setting's value read from its store's file (no daemon): `family` is
/// the daemon's family for a per-family store.
fn from_file(env: &Env, s: &Setting, family: Option<&str>, user: Option<&str>) -> Option<Current> {
    let field = s.store_field();
    let data = env.ao_data.as_deref();
    let v = match s.store.as_str() {
        "user-prefs" => {
            let (d, u) = (data?, user?);
            stores::load_prefs(d, u).get(&s.key).cloned()
        }
        "guip-config" => stores::json_field(&stores::guip_state_dir(data?, family?).join("config.json"), &field),
        "guip-settings" => stores::json_field(&stores::guip_state_dir(data?, family?).join("settings.json"), &field),
        "guip-auth" => stores::auth_mode(&stores::auth_policy_path(data?)).map(Value::String),
        "ao-env" | "env-file" => stores::setting_env_value(&env.ao_home, s).map(|(v, _)| Value::String(v)),
        _ => None,
    };
    Some(typed_or_default(s, v, if env_store(&s.store) { "host" } else { "file" }))
}

/// The value in force of a setting kept by the GUI daemons, as `family`'s
/// daemon reports it, else from the file.
fn daemon_value(env: &Env, d: &Daemons, s: &Setting, family: &str, user: &dyn Fn() -> Option<String>) -> Option<Current> {
    if let Some(r) = d.row(family, &s.key) {
        let v = r.get("value").cloned().unwrap_or(Value::Null);
        let src = r.get("source").and_then(|x| x.as_str()).unwrap_or("daemon");
        return Some(Current { value: v, source: format!("{src}, via {family}'s daemon") });
    }
    from_file(env, s, Some(family), user().as_deref())
}

/// The families whose GUI daemon keeps a per-family setting: the ports
/// map's, or one named.
fn per_family_targets(d: &Daemons, only: Option<&str>) -> Result<Vec<String>, String> {
    match only {
        Some(f) => {
            if d.port(f).is_none() {
                return Err(format!("no GUI daemon of family `{f}` in guip-ports.map"));
            }
            Ok(vec![f.to_string()])
        }
        None => {
            let v: Vec<String> = d.ports.iter().map(|(f, _)| f.clone()).collect();
            if v.is_empty() {
                return Err("no GUI daemon is recorded ($AO_DATA/ao/guip-ports.map is missing or empty)".into());
            }
            Ok(v)
        }
    }
}

/// Every value of a setting in force: one line per family for a
/// per-family store, else one.
fn values(env: &Env, d: &Daemons, s: &Setting, only: Option<&str>) -> Result<Vec<(Option<String>, Current)>, String> {
    let user_cell = std::cell::OnceCell::new();
    let user = || user_cell.get_or_init(|| caller(env).ok().flatten()).clone();
    if env_store(&s.store) {
        return Ok(vec![(None, from_file(env, s, None, None).unwrap_or(Current { value: s.default.clone(), source: "default".into() }))]);
    }
    if records_store(&s.store) {
        // a record key is one key-value per record: its own rows say it
        let cur = match s.placeholder() {
            Some((_, n)) => Current { value: s.default.clone(), source: format!("per {n} — `aoex cfgs get key --key {}` with the {n} named", s.key) },
            None => record_value(env, s, &s.key, None).unwrap_or(Current { value: s.default.clone(), source: "default".into() }),
        };
        return Ok(vec![(None, cur)]);
    }
    if !daemon_store(&s.store) {
        return Ok(vec![(None, Current { value: s.default.clone(), source: format!("default — store `{}` is not one cfgs reads", s.store) })]);
    }
    if shared_store(&s.store) {
        let fam = only.map(str::to_string).or_else(|| d.any());
        let cur = match &fam {
            Some(f) => daemon_value(env, d, s, f, &user),
            None => from_file(env, s, None, user().as_deref()),
        };
        return Ok(vec![(None, cur.unwrap_or(Current { value: s.default.clone(), source: "default (no session or no AO_DATA)".into() }))]);
    }
    let mut out = Vec::new();
    for f in per_family_targets(d, only)? {
        let cur = daemon_value(env, d, s, &f, &user).unwrap_or(Current { value: s.default.clone(), source: "default".into() });
        out.push((Some(f), cur));
    }
    Ok(out)
}

// ── values, layered or not ─────────────────────────────────────────

/// A setting's value in a family's Configuration: LAYERED (resolved by
/// cfgs-lib from the layer files — the same rule the GUI daemons use), or
/// one value kept by a GUI daemon or an environment file.
enum Shown {
    Layered(Resolved),
    Plain(Vec<(Option<String>, Current)>),
}

fn shown_value(ctx: &Ctx, d: &Daemons, s: &Setting, target: &str, run: Run) -> Result<Shown, String> {
    if layered(s) {
        let data = ctx.env.data()?;
        let user = if s.is_user() { whose(ctx)? } else { None };
        let l = Layers::new(data, ctx.deps);
        return Ok(Shown::Layered(l.resolve(s, target, run, user.as_deref())));
    }
    // an environment setting: the host's line, unless a layer over it holds
    // a value (or family ao forces it)
    if env_layered(s) {
        if let Some(data) = ctx.env.ao_data.as_deref() {
            let user = if s.accounts { whose(ctx)? } else { None };
            let r = EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps }.resolve(s, target, run, user.as_deref());
            if r.forced || r.own.is_some() || r.suite.is_some() || r.caller.is_some() || r.account.is_some() || !r.candidates.is_empty() {
                return Ok(Shown::Layered(r));
            }
        }
    }
    let only = (target != GLOBAL && !shared_store(&s.store) && daemon_store(&s.store)).then_some(target);
    values(ctx.env, d, s, only).map(Shown::Plain)
}

/// The value as one cell and its source as one word (plus the candidates
/// outside a run).
fn cell(sh: &Shown) -> (String, String) {
    match sh {
        Shown::Layered(r) => {
            let mut src = if r.forced { "forced by global".to_string() } else { r.source.clone() };
            if !r.candidates.is_empty() {
                let c: Vec<String> = r.candidates.iter().map(|c| format!("{}={}", c.family, shown(&c.value))).collect();
                src.push_str(&format!("; in a run of {}", c.join(", ")));
            }
            (shown(&r.value), src)
        }
        Shown::Plain(v) => summary(v),
    }
}

fn shown_json(s: &Setting, sh: &Shown) -> Value {
    let mut o = json!({ "key": s.key, "group": s.group, "scope": scope_tag(s), "layered": layered(s) || env_layered(s), "default": s.default });
    match sh {
        Shown::Layered(r) => {
            o["value"] = r.value.clone();
            o["source"] = json!(r.source);
            o["resolved"] = serde_json::to_value(r).unwrap_or_default();
        }
        Shown::Plain(vals) => {
            let (v, src) = summary(vals);
            o["value"] = if vals.len() == 1 { vals[0].1.value.clone() } else { json!(v) };
            o["source"] = json!(src);
            o["values"] = vals.iter().map(|(f, c)| json!({ "family": f, "value": c.value, "source": c.source })).collect();
        }
    }
    o
}

// ── list / get ─────────────────────────────────────────────────────

fn check_group(group: Option<&str>) -> Result<(), String> {
    match group {
        Some(g) if groups::get(g).is_none() => Err(format!("--group {g}: one of {}", groups::ids().join(" | "))),
        _ => Ok(()),
    }
}

fn selected<'a>(cats: &'a Catalogues, catalogue: Option<&str>, scope: Option<&str>, group: Option<&str>, target: &str) -> Result<Vec<(&'a Catalogue, &'a Setting)>, String> {
    if let Some(sc) = scope {
        if !cfgs_lib::catalogue::SCOPES.contains(&sc) {
            return Err(format!("--scope {sc}: user | instance | estate"));
        }
    }
    check_group(group)?;
    if let Some(f) = catalogue {
        if cats.family(f).is_none() {
            if let Some(why) = cats.old_name(f) {
                return Err(why);
            }
            return Err(format!("no key-value catalogue of family `{f}` — those there: {}", cats.families.iter().map(|(c, _)| c.family.as_str()).collect::<Vec<_>>().join(", ")));
        }
    }
    let mut v: Vec<(&Catalogue, &Setting)> = cats
        .all()
        .filter(|(c, s)| catalogue.is_none_or(|f| c.family == f) && scope.is_none_or(|x| s.scope == x) && group.is_none_or(|x| s.group == x) && in_view(s, target))
        .collect();
    // THE GROUPS' ORDER, then the family, then the catalogue's own order
    v.sort_by_key(|(c, s)| (groups::rank(&s.group), c.family.clone()));
    Ok(v)
}

/// One setting's values as one cell: the same everywhere, or by family.
fn summary(vals: &[(Option<String>, Current)]) -> (String, String) {
    if vals.len() == 1 {
        return (shown(&vals[0].1.value), vals[0].1.source.clone());
    }
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (f, c) in vals {
        by.entry(shown(&c.value)).or_default().push(f.clone().unwrap_or_default());
    }
    if by.len() == 1 {
        let (v, fs) = by.into_iter().next().unwrap();
        return (v, format!("every family's daemon ({})", fs.len()));
    }
    let mut parts: Vec<(String, Vec<String>)> = by.into_iter().collect();
    parts.sort_by_key(|(_, fs)| std::cmp::Reverse(fs.len()));
    let text = parts
        .iter()
        .enumerate()
        .map(|(i, (v, fs))| if i == 0 && fs.len() > 4 { format!("{v} ({} families)", fs.len()) } else { format!("{v} ({})", fs.join(", ")) })
        .collect::<Vec<_>>()
        .join(" | ");
    (text, "per family".into())
}

fn view_title(target: &str) -> String {
    if target == GLOBAL {
        "the global Configuration (family ao)".into()
    } else {
        format!("the Configuration of {target} — its own values, inherited from global where it has none")
    }
}

fn list(ctx: &Ctx, catalogue: Option<&str>, family: Option<&str>, group: Option<&str>, scope: Option<&str>, run: Run, as_json: bool) -> Result<(), String> {
    let target = family.unwrap_or(GLOBAL);
    let mut rows = selected(ctx.cats, catalogue, scope, group, target)?;
    // another family's environment setting this family holds a value of
    if let (Some(data), true) = (ctx.env.ao_data.as_deref(), target != GLOBAL) {
        let l = EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps };
        let at = EnvAt::Family(target.to_string());
        let held = selected(ctx.cats, catalogue, scope, group, GLOBAL)?;
        rows.extend(held.into_iter().filter(|(c, s)| c.family != target && env_layered(s) && l.held(&at, s).is_some()));
        rows.sort_by_key(|(c, s)| (groups::rank(&s.group), c.family.clone()));
    }
    if rows.is_empty() {
        return Err("no key-value matches".into());
    }
    let d = Daemons::new(ctx.env);
    let mut out = Vec::new();
    for (_, s) in rows {
        let sh = shown_value(ctx, &d, s, target, run).unwrap_or_else(|e| Shown::Plain(vec![(None, Current { value: s.default.clone(), source: format!("default — {e}") })]));
        out.push((s, sh));
    }
    if as_json {
        let v: Vec<Value> = out.iter().map(|(s, sh)| shown_json(s, sh)).collect();
        println!("{}", serde_json::to_string_pretty(&json!({ "family": target, "for": run.caller, "suite": run.suite, "settings": v })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("{}", view_title(target));
    let w = out.iter().map(|(s, _)| s.key.len()).max().unwrap_or(10);
    let mut last = String::new();
    for (s, sh) in &out {
        if s.group != last {
            let g = groups::get(&s.group);
            println!("\n{} — {}", s.group.to_uppercase(), g.map(|g| g.title.as_str()).unwrap_or(""));
            last = s.group.clone();
        }
        let (v, src) = cell(sh);
        println!("  {:<w$}  {:<8}  {}   [{}]", s.key, scope_tag(s), v, src, w = w);
    }
    Ok(())
}

fn opt(v: &Option<Value>) -> String {
    match v {
        Some(v) if shown(v).is_empty() => "(empty)".into(),
        Some(v) => shown(v),
        None => "—".into(),
    }
}

/// The suite of `--suite` / AO_RUN_SUITE when it is one and installed; else said and left out.
fn suite_of(ctx: &Ctx, name: Option<String>) -> Option<String> {
    layers::suite_named(name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()), &ctx.env.ao_home, ctx.deps).unwrap_or_else(|why| {
        eprintln!("aoex cfgs: warning: {why}");
        None
    })
}

/// The value the suite holds and gives to nobody, and why ([`layers::guards`]).
fn suite_unused(ctx: &Ctx, s: &Setting, suite: Option<&str>, target: &str) -> Option<(String, Value, &'static str)> {
    let (x, data) = (suite.filter(|x| *x != target)?, ctx.env.ao_data.as_deref()?);
    let held = if env_layered(s) { EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps }.held(&EnvAt::Family(x.into()), s) } else { layers::layer_value(data, x, s) };
    Some((x.to_string(), held?, layers::guards(s)?))
}

fn get(ctx: &Ctx, key: &str, family: Option<&str>, run: Run, as_json: bool) -> Result<(), String> {
    let s = find(ctx.cats, key)?;
    if records_store(&s.store) {
        if family.is_some() {
            return Err(format!("{}: one value for the estate (the estate's records) — it has no family layer; drop the family", s.key));
        }
        return get_record(ctx, key, None, as_json);
    }
    // a former variable whose release is over, still in the node's file:
    // no reader takes it — refused, naming the variable (migrate envs)
    if env_store(&s.store) {
        if let Some(r) = stores::setting_env_refused(&ctx.env.ao_home, s) {
            return Err(r);
        }
    }
    let target = family.unwrap_or(GLOBAL);
    let d = Daemons::new(ctx.env);
    let sh = shown_value(ctx, &d, s, target, run)?;
    if as_json {
        let mut v = shown_json(s, &sh);
        v["family"] = json!(target);
        if let Some((x, held, why)) = suite_unused(ctx, s, run.suite, target) {
            v["suite_unused"] = json!({ "family": x, "value": held, "why": why });
        }
        // FOR WHOM A VALUE OF ITS OWN HOLDS: the families, and (to who may
        // write them: `configure` on ao) the accounts
        if let (true, Some(data)) = (layered(s), ctx.env.ao_data.as_deref()) {
            let l = Layers::new(data, ctx.deps);
            let fams: Vec<String> = ctx.deps.families().map(str::to_string).chain(ctx.cats.families.iter().map(|(c, _)| c.family.clone())).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
            v["families_own"] = json!(l.keep_own(s, fams.iter().map(String::as_str)));
            if s.is_user() && require_on(ctx.env, "configure", Some("ao")).is_ok() {
                v["accounts_own"] = json!(l.accounts_own(s));
            }
        }
        println!("{}", serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?);
        return Ok(());
    }
    match &sh {
        Shown::Layered(r) => {
            println!("{target}: {} = {}   [{}]", s.key, if shown(&r.value).is_empty() { "(empty)".into() } else { shown(&r.value) }, r.source);
            println!("  scope       {} · group {}", scope_tag(s), s.group);
            println!("  global      {}{}", opt(&r.global), if r.forced { "   FORCED — holds for every family and account" } else { "" });
            if let Some(c) = &r.suite {
                println!("  {:<11} {}   (the suite the command is started through)", format!("suite {}", c.family), shown(&c.value));
            }
            if let Some(c) = &r.caller {
                println!("  {:<11} {}   (the family whose command is running)", c.family, shown(&c.value));
            }
            if target != GLOBAL {
                println!("  own         {}", opt(&r.own));
            }
            if s.is_user() || s.accounts {
                println!("  account     {}", opt(&r.account));
            }
            if !r.candidates.is_empty() {
                let c: Vec<String> = r.candidates.iter().map(|c| format!("{} = {}", c.family, shown(&c.value))).collect();
                println!("  candidates  {}   (in a run of that family; outside a run none is used)", c.join(", "));
            }
            if !r.forced {
                if (s.is_user() || s.accounts) && r.account.is_some() {
                    println!("  reset to inherited ({}) → {} [{}]", ctx.account.map(|a| format!("account {a}")).unwrap_or_else(|| "your account".into()), shown(&r.family_value), r.family_from);
                } else if target != GLOBAL && r.own.is_some() {
                    println!("  reset to inherited ({target}) → {} [{}]", shown(&r.inherited), r.inherited_from);
                }
            }
        }
        Shown::Plain(vals) => {
            if vals.len() == 1 {
                println!("{target}: {} = {}   [{}]", s.key, shown(&vals[0].1.value), vals[0].1.source);
            } else {
                for (f, c) in vals {
                    println!("{} = {}   [{}: {}]", s.key, shown(&c.value), f.as_deref().unwrap_or(""), c.source);
                }
            }
            let how = if env_layered(s) { "the host's value, inherited by every family" } else { "one value, not inherited" };
            println!("  scope       {} · group {} · {how}", scope_tag(s), s.group);
        }
    }
    if let Some((x, held, why)) = suite_unused(ctx, s, run.suite, target) {
        println!("  {:<11} {}   (not used: {why}, and a suite only chooses defaults)", format!("suite {x}"), shown(&held));
    }
    Ok(())
}

// ── set / reset / force ────────────────────────────────────────────

/// GATE A CHANGE on the caller's permission, as the daemon gates its
/// stores: on an estate with accounts the session must carry it — and,
/// for a layer, on that family's object (`configure` on `ao` for the
/// global configuration, on `ao:<family>` for a family's); without
/// accounts (local mode) the files' own permissions are the only gate.
fn require_on(env: &Env, perm: &str, object: Option<&str>) -> Result<(), String> {
    let Some(auth) = accounts(env)? else {
        return Ok(());
    };
    let tok = usrl_lib::current_session().ok_or_else(|| format!("log in (`aoex usrm login`) — this change needs the {perm} permission"))?;
    let who = auth.require_permission(&tok, perm)?;
    if let Some(obj) = object {
        let _ = auth.compile_rights();
        if let Ok(i) = command_spec::rights::Cache::at(auth.rights_path()).get() {
            let d = i.check(&who.user, perm, obj, None);
            if !d.allowed {
                return Err(d.why);
            }
        }
    }
    Ok(())
}

/// A family named for a layer: ao, or one the closure (or a catalogue)
/// knows.
fn known_family(ctx: &Ctx, f: &str) -> Result<(), String> {
    if let Some(why) = ctx.cats.old_name(f) {
        return Err(format!("--family {f}: {why}"));
    }
    if f == GLOBAL || ctx.deps.families().any(|x| x == f) || ctx.cats.family(f).is_some() || (ctx.deps.is_empty() && !f.is_empty()) {
        return Ok(());
    }
    Err(format!("--family {f}: no such family here"))
}

fn layer_words(at: &At) -> String {
    match at {
        At::Layer(f) if f == GLOBAL => "global (family ao) — every family inherits it".into(),
        At::Layer(f) => format!("{f}'s own value — over global and over any product running {f}"),
        At::Account(u) => format!("your account ({u}) — over the family values"),
    }
}

/// A change with its node (the estate's records only).
fn change_at(ctx: &Ctx, key: &str, value: Option<Value>, family: Option<&str>, node: Option<&str>) -> Result<(), String> {
    let s = find(ctx.cats, key)?;
    if records_store(&s.store) {
        if family.is_some() {
            return Err(format!("{}: one value for the estate (the estate's records) — it has no family layer; drop --family", s.key));
        }
        let typed = match &value {
            Some(v) => Some(validate(s, v).map_err(|e| e.replacen(&s.key, key, 1))?),
            None => None,
        };
        return change_record(ctx, s, key, typed, node);
    }
    if node.is_some() {
        return Err(format!("{}: only a key-value of the estate's records differs per node — drop --node", s.key));
    }
    change(ctx, key, value, family)
}

/// MAY `account`'S OWN VALUE of `s` BE READ OR WRITTEN HERE (`--account A`):
/// a per-account key-value, no family and no node beside it (an account's
/// value holds in every family), a name that can name an account; one's own
/// account by one's session, another's with `configure` on ao.
fn of_account(ctx: &Ctx, s: &Setting, account: &str, family: Option<&str>, node: Option<&str>) -> Result<(), String> {
    if !(s.is_user() || s.accounts) {
        return Err(format!("{}: not a per-account key-value (scope {}) — it has one value for all accounts; drop --account", s.key, scope_tag(s)));
    }
    if family.is_some_and(|f| !f.trim().is_empty()) {
        return Err(format!("{}: --account names an account's own value, which holds in every family — drop --family (or drop --account: the family's value, for all accounts)", s.key));
    }
    if node.is_some_and(|n| !n.trim().is_empty()) {
        return Err(format!("{}: only a key-value of the estate's records differs per node — drop --node", s.key));
    }
    stores::user_file_name(account)?;
    if caller(ctx.env)?.as_deref() != Some(account) {
        require_on(ctx.env, "configure", Some("ao")).map_err(|e| format!("{}: the value of another account ({account}) — {e}", s.key))?;
        // asked after the permission: who may not write it learns no names
        if accounts(ctx.env)?.is_some() {
            known_account(account).map_err(|e| format!("{}: {e}", s.key))?;
        }
    }
    Ok(())
}

/// IS `account` AN ACCOUNT OF THE ESTATE (`--account A` of another than
/// one's own, on an estate with accounts): asked of usrm, which owns the
/// accounts — `aoex usrm list local-accounts --output json`, its binary
/// found as the access check finds it (`command_spec::access::
/// authorize_bin`), the caller's session passed on by the environment. An
/// account usrm does not list is refused, and so is the call when usrm
/// gives no answer: a value is never stored for a name nobody vouches for.
fn known_account(account: &str) -> Result<(), String> {
    let cannot = |why: &str| format!("--account {account}: usrm could not be asked whether the account exists ({why}) — nothing is read or written");
    let bin = command_spec::access::authorize_bin(&|k| std::env::var(k).ok()).ok_or_else(|| cannot("aoex-usrm is not installed here"))?;
    let out = std::process::Command::new(&bin).args(USRM_ACCOUNTS).stdin(std::process::Stdio::null()).output().map_err(|e| cannot(&format!("{}: {e}", bin.display())))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(cannot(why.lines().find(|l| !l.trim().is_empty()).unwrap_or("no answer").trim()));
    }
    let names = account_names(&out.stdout).ok_or_else(|| cannot("its answer is not the list of accounts"))?;
    if names.iter().any(|n| n == account) {
        return Ok(());
    }
    Err(format!("--account {account}: no such account (`aoex usrm list local-accounts` names the estate's accounts) — nothing is read or written"))
}

/// The question to usrm: the estate's accounts, as JSON.
const USRM_ACCOUNTS: [&str; 4] = ["list", "local-accounts", "--output", "json"];

/// The names in usrm's answer (pure): a JSON list of accounts, each with
/// its `name`. None = not that list.
fn account_names(answer: &[u8]) -> Option<Vec<String>> {
    let v: Value = serde_json::from_slice(answer).ok()?;
    v.as_array()?.iter().map(|a| a.get("name").and_then(Value::as_str).map(str::to_string)).collect()
}

/// A NAMED ACCOUNT'S OWN VALUE (`set key --account A`, `reset key --account
/// A` — the Configuration table's `accounts` column: a list of accounts is
/// one such call per account): written where the caller's own is, in that
/// account's preferences (an environment key-value: its layer file).
fn change_account(ctx: &Ctx, key: &str, value: Option<Value>, account: &str, family: Option<&str>, node: Option<&str>) -> Result<(), String> {
    let s = find(ctx.cats, key)?;
    of_account(ctx, s, account, family, node)?;
    let typed = match &value {
        Some(v) => Some(validate(s, v)?),
        None => None,
    };
    let words = format!("account {account} — over the family values, in every family");
    if layered(s) {
        return write_layered(ctx, s, typed, At::Account(account.to_string()), &words);
    }
    change_env_layer_as(ctx, s, typed, EnvAt::Account(account.to_string()), Some(&words))
}

/// A RECORD's value: the node's override, else the estate-wide value,
/// else (none stored) `None` — the family's own value holds.
fn record_value(env: &Env, s: &Setting, key: &str, node: Option<&str>) -> Option<Current> {
    let file = cfgs_lib::records::file_of(&env.ao_home, env.ao_data.as_deref(), s)?;
    if let Some(n) = node {
        if let Ok(Some(v)) = cfgs_lib::records::path_of(s, key, Some(n)).and_then(|p| cfgs_lib::records::get(&file, &p)) {
            return Some(Current { value: v, source: format!("node {n} ({})", file.display()) });
        }
    }
    let p = cfgs_lib::records::path_of(s, key, None).ok()?;
    cfgs_lib::records::get(&file, &p).ok().flatten().map(|v| Current { value: v, source: format!("estate ({})", file.display()) })
}

/// `get key` of the estate's records.
fn get_record(ctx: &Ctx, key: &str, node: Option<&str>, as_json: bool) -> Result<(), String> {
    let s = find(ctx.cats, key)?;
    if !records_store(&s.store) {
        return Err(format!("{}: only a key-value of the estate's records differs per node — drop --node", s.key));
    }
    if s.placeholder().is_some() && s.record_of(key).is_none() {
        let (_, n) = s.placeholder().unwrap_or_default();
        return Err(format!("{}: name the {n} — `{}`", s.key, s.key.replace(&format!("<{n}>"), &format!("<{n} id>"))));
    }
    let file = cfgs_lib::records::file_of(&ctx.env.ao_home, ctx.env.ao_data.as_deref(), s).ok_or_else(|| format!("{}: no records file", s.key))?;
    let cur = record_value(ctx.env, s, key, node);
    let (value, source) = match &cur {
        Some(c) => (c.value.clone(), c.source.clone()),
        None => (Value::Null, format!("not set — the {} family's own value holds (the shipped one, shown by its family)", s.family())),
    };
    if as_json {
        println!("{}", serde_json::to_string_pretty(&json!({ "key": key, "setting": s.key, "group": s.group, "scope": "estate", "node": node, "value": value, "source": source, "file": file.display().to_string(), "layered": false })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("estate: {key} = {}   [{source}]", if value.is_null() { "(not set)".to_string() } else { shown(&value) });
    println!("  scope       estate · group {} · one value for the estate{}", s.group, if s.nodes { ", a node may override it (--node)" } else { "" });
    println!("  stored in   {} (the estate's records — one source for every node)", file.display());
    Ok(())
}

/// SET OR RESET a value of the estate's records: the permission
/// (`configure` on ao), the file written, the audit.
fn change_record(ctx: &Ctx, s: &Setting, key: &str, typed: Option<Value>, node: Option<&str>) -> Result<(), String> {
    let env = ctx.env;
    if s.placeholder().is_some() && s.record_of(key).is_none() {
        let (_, n) = s.placeholder().unwrap_or_default();
        return Err(format!("{}: name the {n} — `{}`", s.key, s.key.replace(&format!("<{n}>"), &format!("<{n} id>"))));
    }
    let perm = permission_for(s).unwrap_or("configure");
    require_on(env, perm, Some("ao")).map_err(|e| format!("{key}: {e}"))?;
    let file = cfgs_lib::records::file_of(&env.ao_home, env.ao_data.as_deref(), s).ok_or_else(|| format!("{}: no records file named", s.key))?;
    let path = cfgs_lib::records::path_of(s, key, node)?;
    let at = node.map(|n| format!("node {n}")).unwrap_or_else(|| "the estate".into());
    if ctx.dry {
        let old = cfgs_lib::records::get(&file, &path)?;
        dry_said(&format!("{key} {} → {}   (for {at}, {} in {})", old.as_ref().map(shown).unwrap_or_else(|| "(not set)".into()), typed.as_ref().map(shown).unwrap_or_else(|| "(not set — the family's own value)".into()), path.join("."), file.display()));
        return Ok(());
    }
    let old = cfgs_lib::records::set(&file, &path, typed.as_ref(), &cfgs_lib::records::head(s))?;
    audit(env, if typed.is_some() { "set" } else { "reset" }, key, if node.is_some() { "node" } else { "estate" }, node.unwrap_or(""), old, typed.clone());
    match &typed {
        Some(v) => println!("{key} = {}   (for {at}; {} in {})", shown(v), path.join("."), file.display()),
        None => println!("{key} reset   (for {at} — the {} family's own value holds; {} removed from {})", s.family(), path.join("."), file.display()),
    }
    println!("  takes effect {} (every node reads the one source)", s.applies_text());
    Ok(())
}

fn change(ctx: &Ctx, key: &str, value: Option<Value>, family: Option<&str>) -> Result<(), String> {
    let s = find(ctx.cats, key)?;
    // the value is checked here first — a refusal names what it may be
    let typed = match &value {
        Some(v) => Some(validate(s, v)?),
        None => None,
    };
    if layered(s) {
        return change_layered(ctx, s, typed, family);
    }
    let env = ctx.env;
    if env_store(&s.store) {
        return match family {
            Some(f) if f != GLOBAL => change_env_layer(ctx, s, typed, EnvAt::Family(f.to_string())),
            None if s.accounts => {
                let who = caller(env)?.ok_or_else(|| format!("{}: log in (`aoex usrm login`) — it is kept per account; or name --family F (ao = the host's)", s.key))?;
                change_env_layer(ctx, s, typed, EnvAt::Account(who))
            }
            _ => change_env(env, s, typed, ctx.dry),
        };
    }
    if !daemon_store(&s.store) {
        return Err(format!("{}: it lives in `{}`, a store cfgs does not write — change it the way its family documents", s.key, s.store));
    }
    let d = Daemons::new(env);
    let targets: Vec<String> = if shared_store(&s.store) {
        match family.map(str::to_string).or_else(|| d.any()) {
            Some(f) => vec![f],
            None => return Err(format!("{}: no GUI daemon answers — it is kept by the running daemons (start the estate, or change it in the GUI later)", s.key)),
        }
    } else {
        per_family_targets(&d, family)?
    };
    let (method, path, body) = match &typed {
        Some(v) => ("PUT", "/api/v1/settings".to_string(), Some(json!({ s.key.clone(): v }))),
        None => ("DELETE", format!("/api/v1/settings/{}", s.key), None),
    };
    let what = match &typed {
        Some(v) => format!("{} = {}", s.key, shown(v)),
        None => format!("{} reset to its default {}", s.key, shown(&s.default)),
    };
    if ctx.dry {
        dry_said(&format!("{what}   ({method} {path} to the GUI daemon(s): {})", targets.join(", ")));
        return Ok(());
    }
    let (mut ok, mut refused, mut gone) = (Vec::new(), Vec::new(), Vec::new());
    for f in &targets {
        match d.call(f, method, &path, body.clone()) {
            Reach::Ok(_) => ok.push(f.clone()),
            Reach::Refused(code, why) => refused.push(format!("{f}: refused ({code}) — {why}")),
            Reach::Unreachable => gone.push(f.clone()),
        }
    }
    if !ok.is_empty() {
        audit(env, if typed.is_some() { "set" } else { "reset" }, &s.key, "daemon", &ok.join(","), None, typed.clone());
        if shared_store(&s.store) {
            println!("{what}   (for the whole estate; through {}'s daemon)", ok[0]);
        } else {
            println!("{what}   (OK in {} of {}: {})", ok.len(), targets.len(), ok.join(", "));
        }
    }
    for r in &refused {
        println!("  {r}");
    }
    if !gone.is_empty() {
        println!("  not running, unchanged: {}", gone.join(", "));
    }
    if ok.is_empty() {
        return Err(format!("{}: changed nowhere", s.key));
    }
    if !refused.is_empty() {
        return Err(format!("{}: refused by {} daemon(s)", s.key, refused.len()));
    }
    Ok(())
}

/// A LAYERED SETTING is written in its layer file here (cfgs-lib, the same
/// code the GUI daemons write with): an open GUI takes it at its next
/// read (within 30 s, or on focus).
/// WHO CHANGED IT, for the audit: the session's account, else the OS user.
fn audit_account(env: &Env) -> String {
    caller(env).ok().flatten().unwrap_or_else(stores::local_user)
}

thread_local! {
    /// WHAT MAKES THE CHANGES NOW, when it is no single command of its own
    /// (an import, a rollback, a rollout): written into each audit line.
    static VIA: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Run `f` with every audit line it writes marked `via`.
fn with_via<T>(via: &str, f: impl FnOnce() -> T) -> T {
    let before = VIA.with(|v| std::mem::replace(&mut *v.borrow_mut(), via.to_string()));
    let out = f();
    VIA.with(|v| *v.borrow_mut() = before);
    out
}

/// Record one change in the audit ($AO_DATA/state/cfgs/audit.jsonl). A
/// change that cannot be recorded is said, never silently dropped.
fn audit(env: &Env, action: &str, key: &str, layer: &str, family: &str, old: Option<Value>, new: Option<Value>) {
    audit_as(env, None, action, key, layer, family, old, new)
}

/// [`audit`] under a named account (the installer's run), else the caller's.
#[allow(clippy::too_many_arguments)]
fn audit_as(env: &Env, account: Option<String>, action: &str, key: &str, layer: &str, family: &str, old: Option<Value>, new: Option<Value>) {
    let Ok(data) = env.data() else {
        eprintln!("aoex cfgs: warning: AO_DATA is not set — the change of {key} is not in the audit");
        return;
    };
    let c = cfgs_lib::audit::Change {
        account: account.unwrap_or_else(|| audit_account(env)),
        via: VIA.with(|v| v.borrow().clone()),
        action: action.into(),
        key: key.into(),
        layer: layer.into(),
        family: family.into(),
        old: old.unwrap_or(Value::Null),
        new: new.unwrap_or(Value::Null),
        ..Default::default()
    };
    let (who, act, lay, fam) = (c.account.clone(), c.action.clone(), c.layer.clone(), c.family.clone());
    if let Err(e) = cfgs_lib::audit::append(data, c) {
        eprintln!("aoex cfgs: warning: the change of {key} is not in the audit — {e}");
        return;
    }
    notify_event(env, key, &who, &act, &lay, &fam);
}

/// THE NOTIFIER'S EVENT `cfgs.key.changed` (setting cfgs.changes.ntfr-event,
/// off by default): for a key-value that applies at once (`now`), a notice
/// through family ntfr's routes — the key, the layer, the family, who; never
/// the value (the audit holds it). A notifier that cannot be reached is said
/// as a warning; the change stands.
fn notify_event(env: &Env, key: &str, who: &str, action: &str, layer: &str, family: &str) {
    let on = std::env::var("AO_CFGS_CHANGES_NTFR_EVENT").ok().or_else(|| stores::env_value(&env.ao_home.join("config").join("ao.env"), "AO_CFGS_CHANGES_NTFR_EVENT"));
    if !on.is_some_and(|v| matches!(v.trim(), "true" | "on" | "yes" | "1")) {
        return;
    }
    let cats = catalogues(env, None);
    let now = cats.setting(key).is_some_and(|s| s.applies.is_empty() || s.applies.iter().any(|a| a == "now"));
    if !now {
        return;
    }
    use fndn_prim::call::ntfr::{send, Notice, Sent};
    let n = Notice::new("cfgs.key.changed", "info", format!("{key}: {action} at {layer}{}", if family.is_empty() { String::new() } else { format!(" {family}") }))
        .text("A key-value that applies at once changed; a running service reloads it. The value is in the audit (`aoex cfgs list changes`).")
        .field("key", key)
        .field("action", action)
        .field("layer", layer)
        .field("family", family)
        .field("account", who)
        .label("key", key);
    match send(&n) {
        Sent::NotRun(why) => eprintln!("aoex cfgs: warning: the notifier could not run for {key} — {why}"),
        Sent::TimedOut(after) => eprintln!("aoex cfgs: warning: the notifier did not answer within {after:?} for {key}"),
        _ => {}
    }
}

/// `watch changes`: the next change signal after a generation.
fn watch_changes(ctx: &Ctx, after: Option<u64>, timeout_secs: u64, as_json: bool) -> Result<(), String> {
    let data = ctx.env.data()?;
    let after = after.unwrap_or_else(|| cfgs_lib::notify::generation(data));
    let Some(s) = cfgs_lib::notify::wait(data, after, Duration::from_secs(timeout_secs)) else {
        return Err(format!("no change after generation {after} within {timeout_secs} s ({})", cfgs_lib::notify::path(data).display()));
    };
    if as_json {
        println!("{}", serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?);
    } else {
        let at = if s.family.is_empty() { s.layer.clone() } else { format!("{} {}", s.layer, s.family) };
        let via = if s.via.is_empty() { String::new() } else { format!("   (via {})", s.via) };
        println!("generation {}  {}  {:<8} {:<36} {at}{via}", s.generation, s.ts, s.action, s.key);
    }
    Ok(())
}

fn history(ctx: &Ctx, key: Option<&str>, since: Option<&str>, json: bool) -> Result<(), String> {
    let data = ctx.env.data()?;
    let rows = cfgs_lib::audit::read(data, key.filter(|k| !k.is_empty()), since.filter(|s| !s.is_empty()));
    let chain = cfgs_lib::audit::verify(data);
    if json {
        println!("{}", serde_json::to_string_pretty(&json!({ "changes": rows, "chain": chain.as_ref().map(|_| "ok".to_string()).unwrap_or_else(|e| e.clone()) })).unwrap_or_default());
    } else if rows.is_empty() {
        println!("no change recorded{}", key.map(|k| format!(" of {k}")).unwrap_or_default());
    } else {
        for c in &rows {
            let at = if c.family.is_empty() { c.layer.clone() } else { format!("{} {}", c.layer, c.family) };
            let via = if c.via.is_empty() { String::new() } else { format!("   (via {})", c.via) };
            println!("{}  {:<12} {:<8} {:<36} {:<14} {} → {}{via}", c.ts, c.account, c.action, c.key, at, shown(&c.old), shown(&c.new));
        }
    }
    chain.map(|_| ()).map_err(|e| format!("the audit {}: {e}", cfgs_lib::audit::path(data).display()))
}

fn change_layered(ctx: &Ctx, s: &Setting, typed: Option<Value>, family: Option<&str>) -> Result<(), String> {
    let env = ctx.env;
    let at = match family {
        Some(f) => {
            known_family(ctx, f)?;
            At::Layer(f.to_string())
        }
        None if s.is_user() => At::Account(caller(env)?.ok_or_else(|| format!("{}: log in (`aoex usrm login`) — it is kept per account; or name --family F (ao = global)", s.key))?),
        None => At::Layer(GLOBAL.into()),
    };
    if let At::Layer(f) = &at {
        require_on(env, "configure", Some(&layers::rights_object(f))).map_err(|e| format!("{}: {e}", s.key))?;
    }
    let words = layer_words(&at);
    write_layered(ctx, s, typed, at, &words)
}

/// The write of [`change_layered`] at a layer already chosen and permitted;
/// `words` say whose value it is.
fn write_layered(ctx: &Ctx, s: &Setting, typed: Option<Value>, at: At, words: &str) -> Result<(), String> {
    let env = ctx.env;
    let data = env.data()?;
    let l = Layers::new(data, ctx.deps);
    let old = match &at {
        At::Layer(f) => layers::layer_value(data, f, s),
        At::Account(u) => stores::load_prefs(data, u).get(&s.key).cloned(),
    };
    if ctx.dry {
        if typed.is_some() {
            l.refuse_if_forced(s, &at)?;
        }
        let new = match &typed {
            Some(v) => shown(v),
            None => "(inherited)".into(),
        };
        dry_said(&format!("{} {} → {}   ({words})", s.key, old.as_ref().map(shown).unwrap_or_else(|| "(not set)".into()), new));
        return Ok(());
    }
    l.write(s, &at, typed.as_ref())?;
    match &at {
        At::Layer(f) if f == GLOBAL => audit(env, if typed.is_some() { "set" } else { "reset" }, &s.key, "global", "", old, typed.clone()),
        At::Layer(f) => audit(env, if typed.is_some() { "set" } else { "reset" }, &s.key, "family", f, old, typed.clone()),
        At::Account(u) => audit(env, if typed.is_some() { "set" } else { "reset" }, &s.key, "account", u, old, typed.clone()),
    }
    let target = match &at {
        At::Layer(f) => f.clone(),
        At::Account(_) => GLOBAL.to_string(),
    };
    let user = match &at {
        At::Account(u) => Some(u.as_str()),
        _ => None,
    };
    let now = l.resolve(s, &target, None, user);
    match &typed {
        Some(v) => println!("{} = {}   ({words})", s.key, shown(v)),
        None => println!("{} reset to inherited at {words} — now {} [{}]", s.key, shown(&now.value), now.source),
    }
    if now.forced && at != At::Layer(GLOBAL.into()) {
        println!("  note: forced by global — {} holds everywhere until the force is lifted", shown(&now.value));
    } else if now.forced {
        println!("  forced: every family and every account takes it");
    }
    println!("  takes effect {} (an open GUI within 30 s or on focus)", s.applies_text());
    Ok(())
}

/// A VALUE OF AN ENVIRONMENT SETTING OVER THE HOST'S LINE: a family's or an
/// account's own, in its layer file (cfgs-lib `envlayers`). A family's needs
/// the permission the host's line needs (`configure` on ao, not only on the
/// family): these settings name programs, directories and addresses.
fn change_env_layer(ctx: &Ctx, s: &Setting, typed: Option<Value>, at: EnvAt) -> Result<(), String> {
    change_env_layer_as(ctx, s, typed, at, None)
}

/// [`change_env_layer`]; `whose` says whose value it is where it is not the
/// caller's own account (`--account A`).
fn change_env_layer_as(ctx: &Ctx, s: &Setting, typed: Option<Value>, at: EnvAt, whose: Option<&str>) -> Result<(), String> {
    let env = ctx.env;
    let data = env.data()?;
    if let Some(why) = host_bound(s) {
        return Err(format!("{}: one value for the host (scope host) — it has no family layer ({why}); drop --family", s.key));
    }
    let (layer, owner) = match &at {
        EnvAt::Family(f) => {
            known_family(ctx, f)?;
            require_on(env, permission_for(s).unwrap_or("configure"), Some("ao")).map_err(|e| format!("{}: {e}", s.key))?;
            ("family", f.clone())
        }
        EnvAt::Account(u) => ("account", u.clone()),
    };
    let words = match (&at, whose) {
        (_, Some(w)) => w.to_string(),
        (EnvAt::Family(f), _) => layer_words(&At::Layer(f.clone())),
        (EnvAt::Account(u), _) => layer_words(&At::Account(u.clone())),
    };
    let l = EnvLayers { ao_home: &env.ao_home, ao_data: data, deps: ctx.deps };
    let old = l.held(&at, s);
    if ctx.dry {
        if typed.is_some() && l.forced(s) {
            return Err(format!("{}: forced by global (family ao) — only the host's value counts", s.key));
        }
        dry_said(&format!("{} {} → {}   ({words})", s.key, old.as_ref().map(shown).unwrap_or_else(|| "(not set)".into()), typed.as_ref().map(shown).unwrap_or_else(|| "(inherited)".into())));
        return Ok(());
    }
    l.write(s, &at, typed.as_ref())?;
    audit(env, if typed.is_some() { "set" } else { "reset" }, &s.key, layer, &owner, old, typed.clone());
    match (&typed, &at) {
        (Some(v), _) => println!("{} = {}   ({words})", s.key, shown(v)),
        (None, EnvAt::Family(f)) => {
            let now = l.resolve(s, f, None, None);
            println!("{} reset to inherited at {words} — now {} [{}]", s.key, shown(&now.value), now.source);
        }
        (None, _) => println!("{} reset to inherited at {words}", s.key),
    }
    println!("  takes effect from the next command started (`aoex` hands it to the command); a running service keeps the host's value");
    Ok(())
}

fn reset_group(ctx: &Ctx, group: &str, family: Option<&str>) -> Result<(), String> {
    check_group(Some(group))?;
    let f = family.unwrap_or(GLOBAL);
    known_family(ctx, f)?;
    require_on(ctx.env, "configure", Some(&layers::rights_object(f)))?;
    let data = ctx.env.data()?;
    let l = Layers::new(data, ctx.deps);
    let at = At::Layer(f.to_string());
    let envs = EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps };
    let env_at = EnvAt::Family(f.to_string());
    // the host's lines are no layer of a family: a reset of ao's group keeps them
    let env_held: Vec<&Setting> = ctx.cats.all().map(|(_, s)| s).filter(|s| f != GLOBAL && s.group == group && env_layered(s) && envs.held(&env_at, s).is_some()).collect();
    if !env_held.is_empty() {
        require_on(ctx.env, "configure", Some("ao"))?;
    }
    let before: Vec<(String, Option<Value>)> = ctx
        .cats
        .all()
        .map(|(_, s)| s)
        .filter(|s| s.group == group)
        .map(|s| (s.key.clone(), if env_layered(s) { if f == GLOBAL { None } else { envs.held(&env_at, s) } } else { layers::layer_value(data, f, s) }))
        .collect();
    if ctx.dry {
        let held: Vec<String> = before.iter().filter(|(_, v)| v.is_some()).map(|(k, v)| format!("{k} {} → (inherited)", v.as_ref().map(shown).unwrap_or_default())).collect();
        dry_said(&format!("group {group} at {}: {} key-value(s) would be reset{}{}", layer_words(&at), held.len(), if held.is_empty() { "" } else { " — " }, held.join(", ")));
        return Ok(());
    }
    let mut done = l.reset_group(ctx.cats.all().map(|(_, s)| s), group, &at)?;
    for s in env_held {
        envs.write(s, &env_at, None)?;
        done.push(s.key.clone());
    }
    for k in &done {
        let old = before.iter().find(|(b, _)| b == k).and_then(|(_, v)| v.clone());
        audit(ctx.env, "reset", k, if f == GLOBAL { "global" } else { "family" }, if f == GLOBAL { "" } else { f }, old, None);
    }
    if done.is_empty() {
        println!("group {group}: {f} holds no value of it — nothing to reset");
    } else {
        println!("group {group} reset to inherited at {} — {} key-value(s): {}", layer_words(&at), done.len(), done.join(", "));
    }
    Ok(())
}

fn force(ctx: &Ctx, item: &str, on: bool) -> Result<(), String> {
    let it = Item::parse(item);
    match &it {
        Item::Key(k) => {
            let s = find(ctx.cats, k)?;
            if !layered(s) && !env_layered(s) {
                return Err(format!("{k}: one value for the {} (store {}) — not layered, nothing to force", scope_tag(s), s.store));
            }
        }
        Item::Group(g) => {
            if groups::get(g).is_none() {
                return Err(format!("`{g}` is neither a key-value (a key has dots) nor a group — {}", groups::ids().join(" | ")));
            }
        }
    }
    require_on(ctx.env, "configure", Some("ao")).map_err(|e| format!("{item}: forcing is the global configuration's — {e}"))?;
    let data = ctx.env.data()?;
    let was = match &it {
        Item::Key(k) => find(ctx.cats, k).map(|s| layers::forced(data, s) || EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps }.forced(s)).unwrap_or(false),
        Item::Group(_) => false,
    };
    if ctx.dry {
        dry_said(&format!("{item}: forced {was} → {on} (global)"));
        return Ok(());
    }
    layers::set_forced(data, &it, on)?;
    audit(ctx.env, if on { "force" } else { "unforce" }, item, "global", "", Some(Value::Bool(was)), Some(Value::Bool(on)));
    match (&it, on) {
        (Item::Key(k), true) => {
            let s = find(ctx.cats, k)?;
            let l = Layers::new(data, ctx.deps);
            let r = if env_layered(s) { EnvLayers { ao_home: &ctx.env.ao_home, ao_data: data, deps: ctx.deps }.resolve(s, GLOBAL, None, None) } else { l.resolve(s, GLOBAL, None, None) };
            println!("{k}: forced — the global value {} [{}] holds for every family and every account", shown(&r.value), r.global.as_ref().map(|_| "global").unwrap_or("default"));
        }
        (Item::Group(g), true) => println!("group {g}: forced — the global value of each of its layered key-values holds for every family and every account"),
        (_, false) => println!("{item}: no longer forced — each layer's own value counts again"),
    }
    Ok(())
}

/// THE DRY RUN'S REPORT: what the change would be, on stdout; nothing
/// written, no audit line.
fn dry_said(what: &str) {
    println!("DRY RUN — would change: {what}; nothing changed");
}

fn change_env(env: &Env, s: &Setting, typed: Option<Value>, dry: bool) -> Result<(), String> {
    let perm = permission_for(s).unwrap_or("configure");
    require_on(env, perm, Some("ao")).map_err(|e| format!("{}: {e}", s.key))?;
    let file = stores::env_file_path(&env.ao_home, s).ok_or_else(|| format!("{}: no file named for store {}", s.key, s.store))?;
    let name = s.env_name().ok_or_else(|| format!("{}: no variable named", s.key))?;
    let name = name.as_str();
    let text = match &typed {
        Some(v) => Some(stores::env_text(v).map_err(|e| format!("{}: {e}", s.key))?),
        None => None,
    };
    let found = stores::setting_env_value(&env.ao_home, s);
    let old = found.as_ref().map(|(v, _)| Value::String(v.clone()));
    if dry {
        let new = typed.clone().unwrap_or_else(|| s.default.clone());
        dry_said(&format!("{} {} → {}   ({name} in {})", s.key, old.as_ref().map(shown).unwrap_or_else(|| "(unset)".into()), shown(&new), file.display()));
        return Ok(());
    }
    stores::set_setting_env(&env.ao_home, s, text.as_deref()).map_err(|e| format!("{}: {e}", s.key))?;
    if let Some((_, under)) = found.as_ref().filter(|(_, under)| under != name) {
        println!("  the former variable {under} is taken out of {} — the value is {name} now", file.display());
    }
    audit(env, if typed.is_some() { "set" } else { "reset" }, &s.key, "host", "", old, typed.clone());
    match &typed {
        Some(v) => println!("{} = {}   ({name} in {})", s.key, shown(v), file.display()),
        None => println!("{} reset to its default {}   ({name} removed from {})", s.key, shown(&s.default), file.display()),
    }
    println!("  takes effect {}", s.applies_text());
    let units = s.restarts();
    if !units.is_empty() {
        println!("  a running service reads it at its start — restart {} (cfgs never restarts a service)", units.join(", "));
    }
    // A VALUE IN THE ENVIRONMENT WINS over the file: say so, where this
    // shell already carries one (the dispatcher loads ao.env's AO_* lines,
    // so a wfen.env variable that ao.env also sets is shadowed by it)
    if let Ok(cur) = std::env::var(name) {
        let ours = text.as_deref().map(|t| t.trim_matches('"').to_string());
        if s.store == "env-file" && ours.as_deref() != Some(cur.as_str()) {
            println!("  note: {name}={cur} is set in this environment (ao.env or the shell) and wins over {}", file.display());
        }
    }
    Ok(())
}

// ── help ───────────────────────────────────────────────────────────

const WIDTH: usize = 78;

/// Fill a paragraph to the width, every line after an indent.
fn fill(text: &str, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let mut out = String::new();
    let mut line = String::new();
    for w in text.split_whitespace() {
        if !line.is_empty() && indent + line.chars().count() + 1 + w.chars().count() > WIDTH {
            out.push_str(&pad);
            out.push_str(&line);
            out.push('\n');
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() {
        out.push_str(&pad);
        out.push_str(&line);
        out.push('\n');
    }
    out
}

const OVERVIEW: &str = "\
aoex cfgs — every family's key-values, explained and changed on the command line
by the same rules as in the GUI's Configuration window.

  aoex cfgs help [<family>|<group>|<family>.<group>|<key>]   this text, or one part
  aoex cfgs list keys [--catalogue-family F] [--family F] [--group G] [--scope S] [--for P] [--suite S] [--output json]
  aoex cfgs get key --key K [--family F] [--account A] [--for P] [--suite S] [--output json]
  aoex cfgs set key --key K --value V [--family F | --account A]
  aoex cfgs reset key --key K [--family F | --account A]  |  aoex cfgs reset key --group G [--family F]
  aoex cfgs force key --key K | --group G [--clear true]
  aoex cfgs list changes [--key K | --group G] [--since DATE] [--output json]
  aoex cfgs list versions [--key K] [--output json]
  aoex cfgs watch changes [--after GENERATION] [--timeout-secs S] [--output json]
  aoex cfgs rollback change --to N [--key K] [--dry-run true]
  aoex cfgs rollout key --key K --value V --nodes N1,N2,… [--bake-secs S] [--health-command CMD] [--dry-run true]
  aoex cfgs export keys [--catalogue-family F] [--group G] [--file FILE]
  aoex cfgs import keys --file FILE [--dry-run true]
  Each also in the other order: aoex cfgs key get --key K, aoex cfgs key set …

A key-value is named <family>.<part>.<name> and belongs to one GROUP. Each
installed family ships its catalogue ($AO_HOME/<family>/specs/configs/
settings.yaml); a value is checked against it before anything is written,
and a refusal names what is allowed.

GLOBAL AND FAMILY CONFIGURATION (a layered key-value — scope family or account)
  From the weakest to the strongest:
    default   the catalogue's
    global    family ao's value — every family inherits it
    suite <S> the suite the call was started through (aoex <suite> …, its GUI;
              AO_RUN_SUITE, --suite S): the defaults it gives everything that
              runs under it, in a workflow, a schedule and on another node too.
              Never for a key-value that guards something (rights, secrets,
              gates, the audit trail)
    <P>       the family whose command is running (AO_RUN_FAMILY, --for P),
              when it runs the family: the default it gives its substrates
    own       the family's own value (set key --family F)
    account   your own value, for a per-account key-value (set key without
              --family); another account's with set key --account A
  A FORCED global value (force key --key K | --group G, configure on ao) holds
  over every layer; a set below it is refused. reset key removes the value
  of one layer: the next weaker one holds again (reset to inherited).

SCOPES
  account   each account its own value, over the family values
  family    one value per family, inherited from global
  instance  one family GUI daemon's running switch
  estate    one value for every GUI of the estate
  host      a line of an environment file of the installation: the global
            value. A family may have its own (set key --family F), which
            `aoex` hands to its commands; help <key> says which key-values
            have one value for the host

WHO MAY CHANGE WHAT (an estate with accounts; `aoex usrm login` first)
  your account's values          your session
  global (family ao), force      configure on ao
  a family's value               configure on that family (ao:<family>)
  host key-values, and a         configure on ao
  family's own value of one
  the authorization policy (guip.general.auth-errors)   admin-users
  the documents gate's exemptions
  (user.account-documents.exempt)                       admin-users

WHEN A CHANGE COUNTS
  A GUI key-value at once (an open GUI takes it within 30 s or on focus). An
  environment key-value from the next command started, and in a running
  service after its restart — cfgs names the service and never restarts it.
";

fn groups_text() -> String {
    let mut o = String::from("\nGROUPS (in the order of the Configuration window)\n");
    for g in groups::all() {
        o.push_str(&format!("  {:<12} {}\n", g.id, g.title));
    }
    o
}

fn help(ctx: &Ctx, topic: Option<&str>) -> Result<(), String> {
    let (env, cats) = (ctx.env, ctx.cats);
    let Some(t) = topic else {
        print!("{OVERVIEW}");
        print!("{}", groups_text());
        if cats.is_empty() {
            println!("\nNo family ships a key-value catalogue here (none under {}).", env.ao_home.display());
            return Ok(());
        }
        for (c, _) in &cats.families {
            println!();
            print!("{}", family_text(c, false, None));
        }
        println!("\n`aoex cfgs help <key>` gives a key-value's full help, its examples and its current value.");
        return Ok(());
    };
    if let Some(c) = cats.family(t) {
        print!("{}", family_text(c, true, None));
        return Ok(());
    }
    if let Some(g) = groups::get(t) {
        println!("{} — {}", g.id.to_uppercase(), g.title);
        print!("{}", fill(&g.help, 2));
        for (_, s) in cats.all().filter(|(_, s)| s.group == g.id) {
            println!();
            print!("{}", indent(&setting_text(s, None), 2));
        }
        return Ok(());
    }
    if let Some((fam, grp)) = t.split_once('.').filter(|(_, r)| !r.contains('.')) {
        if let (Some(c), Some(_)) = (cats.family(fam), groups::get(grp)) {
            print!("{}", family_text(c, true, Some(grp)));
            return Ok(());
        }
    }
    let s = find(cats, t)?;
    let d = Daemons::new(env);
    let cur = if records_store(&s.store) && s.record_of(t).is_some() {
        Some(record_value(env, s, t, None).map(|c| (shown(&c.value), c.source)).unwrap_or_else(|| ("(not set)".into(), format!("the {} family's own value holds", s.family()))))
    } else {
        shown_value(ctx, &d, s, GLOBAL, Run::default()).ok().map(|sh| cell(&sh))
    };
    print!("{}", setting_text(s, cur));
    Ok(())
}

fn family_text(c: &Catalogue, full: bool, only: Option<&str>) -> String {
    let mut o = format!("{} — {} key-value(s)\n", c.family.to_uppercase(), c.settings.len());
    for g in groups::all().iter().filter(|g| only.is_none_or(|x| x == g.id)) {
        let mine: Vec<&Setting> = c.settings.iter().filter(|s| s.group == g.id).collect();
        if mine.is_empty() {
            continue;
        }
        o.push_str(&format!("\n  {} — {}\n", g.id, g.title));
        if full {
            o.push_str(&fill(&g.help, 4));
        }
        for s in mine {
            if full {
                o.push('\n');
                o.push_str(&indent(&setting_text(s, None), 4));
            } else {
                o.push_str(&format!("    {:<38} {} · {} · default {}\n", s.key, scope_tag(s), allowed(s), shown(&s.default)));
                o.push_str(&fill(&s.label, 6));
            }
        }
    }
    o
}

fn indent(t: &str, n: usize) -> String {
    let pad = " ".repeat(n);
    t.lines().map(|l| if l.is_empty() { "\n".to_string() } else { format!("{pad}{l}\n") }).collect()
}

fn where_text(s: &Setting) -> String {
    match s.store.as_str() {
        "user-prefs" => "your account's preferences, $AO_DATA/ao/guip-prefs/<account>.json; a family's and the global default in $AO_DATA/<family>/cfgs/layer.json".into(),
        "guip-config" => format!("$AO_DATA/<family>/guip/config.json, field {} (ao's = global; a family's own overrides it)", s.store_field()),
        "cfgs" => "$AO_DATA/<family>/cfgs/layer.json (ao's = global; a family's own overrides it)".into(),
        "guip-settings" => format!("$AO_DATA/<family>/guip/settings.json, field {} (each family's GUI daemon)", s.store_field()),
        "guip-auth" => "$AO_DATA/ao/guip-auth.toml (the estate's; through any GUI daemon)".into(),
        "ao-env" => format!("{}=… in $AO_HOME/config/ao.env{}{}", s.env_name().as_deref().unwrap_or("?"), legacy_text(s), env_layer_text(s)),
        "env-file" => format!("{}=… in $AO_HOME/{}{}{}", s.env_name().as_deref().unwrap_or("?"), s.file.as_deref().unwrap_or("?"), legacy_text(s), env_layer_text(s)),
        "estate-records" => format!("the estate's records: <estate store>/{} (else $AO_HOME/config/{}), field {} — one source for every node{}", s.file.as_deref().unwrap_or("?"), s.file.as_deref().unwrap_or("?"), s.key.split('.').skip(1).collect::<Vec<_>>().join("."), if s.nodes { "; a node's override under nodes.<node> (--node)" } else { "" }),
        other => format!("store `{other}` (not one cfgs writes)"),
    }
}

/// Where a family's own value of an environment setting lives.
fn env_layer_text(s: &Setting) -> &'static str {
    if env_layered(s) {
        " (global); a family's own value in $AO_DATA/<family>/cfgs/env.json"
    } else {
        ""
    }
}

/// The former variable of a renamed setting, as the help says it.
fn legacy_text(s: &Setting) -> String {
    let mut o = String::new();
    if let Some(l) = &s.env_legacy {
        o.push_str(&format!(" (the former name {} is read until {})", l.name, l.until));
    }
    if let Some(l) = &s.env_retired {
        o.push_str(&format!(" (the former name {} is refused since {} — aoex cfgs migrate envs renames it)", l.name, l.until));
    }
    o
}

fn setting_text(s: &Setting, cur: Option<(String, String)>) -> String {
    let mut o = format!("{} — {}\n", s.key, s.label);
    o.push_str(&fill(&s.help, 2));
    o.push_str(&format!("  type      {} — {}\n", s.kind, allowed(s)));
    if !s.values.is_empty() {
        o.push_str("  values\n");
        let w = s.values.iter().map(|v| v.value.len()).max().unwrap_or(4);
        for v in &s.values {
            o.push_str(&format!("    {:<w$}  {}\n", v.value, v.meaning, w = w));
        }
    }
    o.push_str(&format!("  default   {}\n", if shown(&s.default).is_empty() { "(empty)".to_string() } else { shown(&s.default) }));
    o.push_str(&format!("  group     {}\n", s.group));
    o.push_str(&format!("  scope     {}\n", scope_tag(s)));
    o.push_str(&format!(
        "  layers    {}\n",
        if layered(s) {
            if s.is_user() {
                "global · the running family · own · account — inherited, overridable, may be forced by global"
            } else {
                "global · the running family · own — inherited, overridable, may be forced by global"
            }
        } else if env_layered(s) {
            if s.accounts {
                "global (the host's line) · the running family · own · account — inherited, overridable, may be forced by global"
            } else {
                "global (the host's line) · the running family · own — inherited, overridable, may be forced by global"
            }
        } else {
            "one value — not inherited"
        }
    ));
    o.push_str(&format!("  stored in {}\n", where_text(s)));
    o.push_str(&format!(
        "  who       {}\n",
        match permission_for(s) {
            None if layered(s) => "your own session for your account's value; configure on ao (global) or on the family (its value)".to_string(),
            None => "your own session (each account its own value)".to_string(),
            Some(p) if layered(s) => format!("the {p} permission on ao (global) or on the family (its value)"),
            Some(p) => format!("the {p} permission (an estate with accounts)"),
        }
    ));
    o.push_str(&format!("  counts    {}\n", s.applies_text()));
    if let Some(p) = &s.parameter {
        o.push_str(&format!("  parameter --{p} (card variable {}) — a command not given it takes this setting\n", cfgs_lib::envname::var_of(p)));
    }
    if !s.examples.is_empty() {
        o.push_str("  examples\n");
        for e in &s.examples {
            let v = if e.value.is_empty() { "\"\"".to_string() } else if e.value.contains(' ') { format!("'{}'", e.value) } else { e.value.clone() };
            o.push_str(&format!("    aoex cfgs set key --key {} --value {v}\n", s.key));
            if !e.gives.is_empty() {
                o.push_str(&fill(&format!("→ {}", e.gives), 6));
            }
        }
    }
    if let Some((v, src)) = cur {
        o.push_str(&format!("  now       {}   [{}]\n", if v.is_empty() { "(empty)".into() } else { v }, src));
    }
    o
}

// ── man pages ──────────────────────────────────────────────────────

/// `gen-specs-cli` — the CLI surface spec (`specs/run/cli/cli.yaml`) from the
/// live clap tree, the policy verbs included as the man pages carry them
/// (user-ruled 2026-10-28: every family with a CLI has a cli.yaml, and with
/// it at least a minimal GUI showing that CLI).
fn gen_specs_cli(out: &std::path::Path) -> Result<(), String> {
    use clap::CommandFactory;
    let cmd = command_spec::clap_bridge::with_policy(Cli::command(), "cfgs");
    let spec = command_spec::clap_bridge::dump(&cmd, "cfgs", "aoex-cfgs", false);
    let head = "\
# `cfgs` — CLI surface spec: the valid commands at every level (a
# level's children live under its `commands:` wrapper) and every
# parameter (help/type/default/env/possible values).
# Generated by the binary's gen-specs-cli verb from the live clap tree —
# the Rust source stays the single definition. Regenerate after any CLI
# surface change (like gen-man).
";
    let yaml = spec.to_spec_yaml().map_err(|e| e.to_string())?;
    let yaml = command_spec::stamp_kind_markers(&yaml, &[], &[]);
    // the commands whose effect is wrapped (`fndn_prim::once`)
    let yaml = command_spec::stamp_after_loss(&yaml, &[("export keys", "recognises-itself"), ("set key", "recognises-itself")]);
    if let Some(parent) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(out, format!("{head}{yaml}")).map_err(|e| e.to_string())?;
    println!("wrote {}", out.display());
    Ok(())
}


fn gen_man(out: &Path) -> Result<(), String> {
    use clap::CommandFactory;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    fn write(cmd: &clap::Command, name: &str, out: &Path) -> Result<(), String> {
        let mut buf = Vec::new();
        clap_mangen::Man::new(cmd.clone().name(name.to_string())).render(&mut buf).map_err(|e| e.to_string())?;
        std::fs::write(out.join(format!("{name}.1")), buf).map_err(|e| e.to_string())?;
        for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set()) {
            write(sub, &format!("{name}-{}", sub.get_name()), out)?;
        }
        Ok(())
    }
    write(&command_spec::clap_bridge::with_policy(Cli::command(), "cfgs"), "aoex-cfgs", out)
}

mod exchange;
mod rollout;
mod versions;

#[cfg(test)]
#[path = "command_tests.rs"]
mod command_tests;
#[cfg(test)]
mod prim_roots_diff;
