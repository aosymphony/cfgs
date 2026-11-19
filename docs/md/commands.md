---
kind: reference
topic: commands
---

# CFGS commands

*The commands of the configuration family cfgs: `aoex cfgs` explains every family's settings, shows the value in force and where it comes from, and changes it where it lives. The rules behind them — the catalogue, the stores, the layers, who may change what — are in [`configuration.md`](configuration.md).*

## The commands

| Command | What it does |
|---|---|
| `aoex cfgs help [<topic>]` | explain the settings: with no topic the command, the layers, the scopes, the permissions, the groups and every family's settings; with a family (`fgui`), a group (`tables`), a family's group (`fgui.tables`) or a key, that part in full |
| `aoex cfgs list [<catalogue>] [--family F] [--group G] [--scope S] [--for P] [--json]` | the settings by group, with the value in force, the scope and the source; without `--family` the global configuration (family ao) |
| `aoex cfgs get [<family>] <key> [--for P] [--json]` | one setting for one family: the value in force, every layer, and what a reset to inherited gives |
| `aoex cfgs set <key> <value> [--family F]` | change one setting where it lives; `--family F` writes F's own value (`ao` = global) |
| `aoex cfgs reset <key> [--family F]` | reset to inherited: the value stored at that layer is removed |
| `aoex cfgs reset --group G [--family F]` | the same for every setting of a group |
| `aoex cfgs force <key\|group> [--clear]` | force a global value over every family and account; `--clear` lifts it |
| `aoex cfgs history [<key\|group>] [--since DATE] [--json]` | the changes of the settings: who set, reset or forced which, at which layer, when, from what to what — the hash-chained audit `$AO_DATA/state/cfgs/audit.jsonl`; a broken chain is reported (exit 1) |
| `aoex cfgs serve [--listen ADDR]` | the family's REST API (ao-ao `docs/md/rest-api.md`): the activities above over HTTP, port = the GUI port + 100; no card, not in `--help` |
| `aoex cfgs policy set\|get` | the parameter policies of these commands ([`policies.md`](policies.md)) |

- A setting is named `<family>.<section>.<name>` (`fgui.tables.max-length`, `wfen.engine.service-account`).
- `--catalogue-root <dir>` (every command; `AO_CFGS_CATALOGUE_ROOT`) reads the catalogues of a fleet of checkouts instead of the installed families.
- `--for P` (`AO_RUN_FAMILY`) resolves a value as it holds in a run of family P.
- `help`, `list` and `get` only read; `set`, `reset` and `force` write.
- `get policy` and `set policy` are `policy get` and `policy set` (the other word order); a setting's key is never the word `policy`.
- cfgs never restarts a service: a change that needs a restart names the unit.

## Examples

```sh
aoex cfgs help fgui.tables                       # one family's group, in full
aoex cfgs list --family pkmg --group storage     # pkmg's storage settings, each with its source
aoex cfgs get ctnr ctnr.runs.wl-launch           # one value, every layer
aoex cfgs set fgui.general.colour-mode forest --family pkmg
aoex cfgs reset fgui.general.colour-mode --family pkmg
aoex cfgs force tables                           # family ao's table settings hold everywhere
```

## Exit status

- 0 when the change was made everywhere it was asked for.
- 1 with `aoex cfgs: <reason>` otherwise.
- 2 for a command line clap refuses.

## Permissions

- Your account's value of a user setting: your session.
- A global value or a force: `configure` on `ao`.
- A family's own value: `configure` on that family.
- An estate setting: the `configure` permission.
- The table in full: [`configuration.md`](configuration.md) §5.

## The cards

- `specs/run/wf/atomic/` — 8 generated atomic cards, one per command: `help`, `list`, `get`, `set`, `reset`, `force`, `policy.set`, `policy.get`.
- They are written by `ao/scripts/build/gen-atomic-cards.py` from `specs/run/cli/cli.yaml`; regenerate, never edit.
- cfgs has no workflow (base or compound) card.

## In the GUI

- The Configuration window (the line-1 ⚙): one window per group, the same code as `aoex cfgs` ([`../../../fgui/docs/md/configs.md`](../../../fgui/docs/md/configs.md) §6).
