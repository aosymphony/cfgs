---
kind: reference
topic: commands
---

# CFGS commands

*The commands of the configuration family cfgs: `aoex cfgs` explains every family's key-values, shows the value in force and where it comes from, and changes it where it lives. The rules behind them — the catalogue, the stores, the layers, who may change what — are in [`configuration.md`](configuration.md).*

## The commands

| Command | What it does |
|---|---|
| `aoex cfgs help [<topic>]` | explain the key-values: with no topic the command, the layers, the scopes, the permissions, the groups and every family's key-values; with a family (`fgui`), a group (`tables`), a family's group (`fgui.tables`) or a key, that part in full |
| `aoex cfgs list kvs [<catalogue>] [--family F] [--group G] [--scope S] [--for P] [--json]` | the key-values by group, with the value in force, the scope and the source; without `--family` the global configuration (family ao) |
| `aoex cfgs get key [<family>] <key> [--node N] [--for P] [--json]` | one key-value for one family: the value in force, every layer, and what a reset to inherited gives; `--node N` a value of the estate's records as it holds on that node |
| `aoex cfgs set kv <key> <value> [--family F \| --node N]` | change one key-value where it lives; `--family F` writes F's own value (`ao` = global); without it your account's value (a per-account key-value), else the global one; a key-value of the estate's records (`moni.rules.<rule>.<field>`) goes into the one source in the estate store, `--node N` that node's override |
| `aoex cfgs reset key <key> [--family F \| --node N]` | reset to inherited: the value stored at that layer is removed; the layer as for `set kv` (`--node N`: a node's override of the estate's records) |
| `aoex cfgs reset key --group G [--family F]` | the same for every key-value of a group |
| `aoex cfgs force key <key\|group> [--clear]` | force a global value over every family and account; `--clear` lifts it |
| `aoex cfgs list changes [<key\|group>] [--since DATE] [--json]` | the changes of the key-values: who set, reset or forced which, at which layer, when, from what to what — the hash-chained audit `$AO_DATA/state/cfgs/audit.jsonl`; a broken chain is reported (exit 1) |
| `aoex cfgs migrate units [--dry-run] [--check]` | the node step of the size sweep: every size value of this node written without its unit (the size settings of the environment files, the tape libraries' capacity, every family's stored policies, wfen's stored workflows, commands and schedules, the broker's bus definitions) rewritten with its family's former reading (`8G` → `8GiB`; where `KB`/`MB`/`GB` were read as binary, `4GB` → `4GiB`), each change in the audit; `--dry-run` lists them (file, line, key, before → after), `--check` exits 1 while one remains; a policy's version history is left as written. The install runs the conversion itself — when cfgs is installed and before a family's units restart (ao `deploy/host/migrate-units.sh`, as the account that owns the data, the audit's account `install:<account>`) — and then the check, so only a value it could not convert stops an activation |
| `aoex cfgs migrate envs [--dry-run] [--check]` | the node step of a renamed variable: a setting's variable is derived from its key (`<family>.<group>.<key>` → `AO_<FAMILY>_<GROUP>_<KEY>`), a renamed setting names its former variable and the release from which it is no longer read (`env_legacy`); every former line this node's environment files still hold is renamed to the derived name (the value, its quotes and comment kept), a former line beside the derived one is dropped (the derived one wins for every reader), each change in the audit; `--dry-run` lists them (file, line, key, former → derived), `--check` exits 1 while one remains |
| `aoex cfgs serve [--listen ADDR]` | the family's REST API (ao-ao `docs/md/rest-api.md`): the activities above over HTTP, port = the GUI port + 100; no card, not in `--help` |
| `aoex cfgs set\|get policy` | the parameter policies of these commands ([`policies.md`](policies.md)) |

- A key-value is named `<family>.<section>.<name>` (`fgui.tables.max-length`, `wfen.engine.service-account`).
- `--catalogue-root <dir>` (every command; `AO_CFGS_CATALOGUE_ROOT`) reads the catalogues of a fleet of checkouts instead of the installed families; empty = the installed families' catalogues.
- `--for P` (`AO_RUN_FAMILY`) resolves a value as it holds in a run of family P.
- `help`, `list kvs` and `get key` only read; `set kv`, `reset key`, `force key`, `migrate units` and `migrate envs` write.
- Each command names its object by what it takes: `key` (a key), `kv` (a key and a value), `kvs` (the keys with their values).
- The other order is the same command: `aoex cfgs key get <key>`, `aoex cfgs kv set <key> <value>`, `aoex cfgs kvs list`, `aoex cfgs changes list`.
- The forms without the object (`aoex cfgs get <key>`, `set <key> <value>`, `list`, `reset <key>`, `force <key>`) and `history` (now `list changes`) are refused with the command to type instead (exit 2).
- `policy get` and `policy set` are `get policy` and `set policy` (the other word order); a key-value's key is never the word `policy`.
- cfgs never restarts a service: a change that needs a restart names the unit.

## Examples

```sh
aoex cfgs help fgui.tables                       # one family's group, in full
aoex cfgs list kvs --family pkmg --group storage     # pkmg's storage settings, each with its source
aoex cfgs get key ctnr ctnr.runs.wl-launch           # one value, every layer
aoex cfgs set kv fgui.general.colour-mode forest --family pkmg
aoex cfgs reset key fgui.general.colour-mode --family pkmg
aoex cfgs force key tables                           # family ao's table settings hold everywhere
aoex cfgs migrate units --dry-run                    # the size values this node holds without their unit
aoex cfgs migrate units                              # convert them (8G → 8GiB), each change audited
aoex cfgs migrate envs --dry-run                     # the former variable names this node still holds
aoex cfgs migrate envs                               # rename them to the derived names, each change audited
```

## Exit status

- 0 when the change was made everywhere it was asked for.
- 1 with `aoex cfgs: <reason>` otherwise.
- 2 for a command line clap refuses.

## Permissions

- Your account's value of a user key-value: your session.
- A global value or a force: `configure` on `ao`.
- A family's own value: `configure` on that family.
- An estate key-value: the `configure` permission.
- The table in full: [`configuration.md`](configuration.md) §5.

## The cards

- `specs/run/wf/atomic/` — 9 generated atomic cards, one per command: `help`, `list.kvs`, `list.changes`, `get.key`, `set.kv`, `reset.key`, `force.key`, `policy.set`, `policy.get`.
- They are written by `ao/scripts/build/gen-atomic-cards.py` from `specs/run/cli/cli.yaml`; regenerate, never edit.
- cfgs has no workflow (base or compound) card.

## In the GUI

- The Configuration window (the line-1 ⚙): one window per group, the same code as `aoex cfgs` ([`../../../fgui/docs/md/configs.md`](../../../fgui/docs/md/configs.md) §6).
