---
kind: guide
---

# Configuration

## Every family's settings — explained, checked and changed by the same rules in the GUI and on the command line

*Consumers: operators changing a setting, family maintainers adding their settings*

**aomation GmbH — October 2026**

*Guide — published 2026-10-15*

*Companion documents: [README](../../README.md) · ao-fgui [configs](../../../ao-fgui/docs/md/configs.md) §6 (the GUI's settings and `/api/v1/settings`) · ao-wfen [configs](../../../ao-wfen/docs/md/configs.md) · ao-pacm [configs](../../../ao-pacm/docs/md/configs.md)*

## 1. What cfgs is

A setting of the estate lives in one of several places — an account's GUI
preferences, a family GUI daemon's configuration, an environment file of the
installation. cfgs gives all of them one description and one command
(user-ruled 2026-10-15: "i want to change the configs not only in the
browser but also on the command line (with an extensive help)"; "configs do
not only control the gui"):

- every family declares its settings in a **catalogue**,
  `specs/configs/settings.yaml`, installed with the family;
- the library **cfgs-lib** owns the catalogue format: it checks a
  catalogue, checks a value against its setting, and reads and writes the
  stores;
- the command **`aoex cfgs`** explains every setting, shows its value and
  changes it where it lives.

The fgui daemon's `/api/v1/settings` routes run the same code (the
daemon's `settings` module, which moves onto cfgs-lib once ao-cfgs carries a
cohort tag), so the browser and the command line never disagree on a rule.

## 2. The catalogue

One file per family, `specs/configs/settings.yaml`. `install host` copies a
family's `specs/` tree to `$AO_HOME/<family>/specs/` (the `specs` step), so
the catalogue travels with the family; `aoex cfgs` reads the installed ones.

```yaml
family: wfen
sections:
  - id: engine
    title: the engine
    help: The engine's mode, its caps in tiny mode, and the account it runs scheduled work as.
settings:
  - key: wfen.engine.service-account      # <family>.<section>.<name>
    section: engine
    scope: estate                         # user | instance | estate
    store: ao-env                         # where the value lives (§3)
    env: AO_WFEN_SERVICE_ACCOUNT          # the variable, for ao-env / env-file
    label: service account                # as a window shows it
    type: string                          # enum | int | bool | string | colour | path | count | map | url
    default: wfen
    help: >-
      The account a run no person started acts as — …
    examples:
      - { value: bs29, gives: "scheduled runs act as the person bs29" }
    applies: [next-command, "restart:ao-wfen.service"]
  - key: wfen.engine.mode
    section: engine
    scope: estate
    store: env-file
    file: config/wfen.env                 # relative to $AO_HOME
    env: AO_WFEN_MODE
    label: mode
    type: enum
    values:
      - { value: tiny, meaning: "the caps hold" }
      - { value: enterprise, meaning: "no caps" }
    default: tiny
    help: The mode of every aoex-wfen process.
    applies: [next-command, "restart:ao-wfen.service"]
```

| field | |
|---|---|
| `key` | `<family>.<section>.<name>` — the owning family first |
| `section` | one of the file's `sections` (`id`, `title`, `help`) |
| `scope` | `user` (each account its own value), `instance` (one value for every user of a family's GUI daemon, or of the estate's GUI policy), `estate` (one value for the host) |
| `store` | where the value lives — §3 |
| `field` | the name inside the store, where it differs from the key's last part |
| `env`, `file` | the variable (`ao-env`, `env-file`) and the file (`env-file`, relative to `$AO_HOME`) |
| `type` | `enum` (with `values`), `int` (with `min`, `max`), `bool`, `string`, `colour` (`#rrggbb`), `path`, `count` (a number or `all`), `map` (name → true/false), `url` (http(s), or empty = off) |
| `default` | the value when nothing is stored — itself checked against the type |
| `help`, `examples` | the help text and example values with what they give |
| `gui` | for a user setting: where the GUI keeps its browser copy |
| `applies` | when a change counts: `now`, `next-command`, `restart:<unit>` (any number); none is `now` |

The check (cfgs-lib `check`, run on every catalogue `aoex cfgs` reads) refuses
a key outside its family or section, a key twice, an unknown type or scope,
a user setting outside `user-prefs` or without its browser copy, an
estate setting outside an environment file (and one there that is not an
estate setting), an environment setting without its variable or file, an
`applies` it does not know, an enum without values, a setting without help,
and a default that is not a valid value. A catalogue that fails is named and
left out; the others stand.

## 3. The stores

| store | where | how cfgs writes it |
|---|---|---|
| `user-prefs` | `$AO_DATA/ao/fgui-prefs/<account>.json` (0600, directory 0700), one file per account, shared by every family's GUI | through any running GUI daemon |
| `fgui-config` | `$AO_DATA/<family>/fgui/config.json` | through each family's GUI daemon (`--family F`: F's only) |
| `fgui-settings` | `$AO_DATA/<family>/fgui/settings.json` | likewise; the daemon applies it at once |
| `fgui-auth` | `$AO_DATA/ao/fgui-auth.toml`, the estate's GUI authorization policy | through any one GUI daemon |
| `ao-env` | a `NAME=value` line of `$AO_HOME/config/ao.env` | directly |
| `env-file` | a `NAME=value` line of `$AO_HOME/<file>` (`config/wfen.env`) | directly |

**An environment file** keeps every other line and every comment: the first
active line of the variable is replaced, a later duplicate removed, a
missing one appended; a reset removes the line, so the default holds again.
The file is written whole (a temporary file renamed over it), mode 0644. A
value is written bare, in double quotes when a shell would split it; a value
with a double quote, a backslash, a `$`, a backtick or a control character
is refused — the `aoex` dispatcher (which hands ao.env's `AO_*` lines to
every command), systemd's `EnvironmentFile` and a shell sourcing the file
would each take it differently.

**A family's own directory** under `config/` (`config/pacm/` for
`pacm.runs.wl-launch` in `config/pacm/runs.env`) is made when `$AO_HOME/config`
is there (2026-10-21); without it — no installation — the write is refused.

**A value in the process environment wins** over `config/<family>.env`;
the dispatcher loads ao.env's `AO_*` lines into it. `set` says so when the
shell already carries the variable.

## 4. The command

```
aoex cfgs help [<family>|<family>.<section>|<key>]
aoex cfgs list [<family>] [--scope user|instance|estate] [--section S] [--family F] [--json]
aoex cfgs get <key> [--family F] [--json]
aoex cfgs set <key> <value> [--family F]
aoex cfgs reset <key> [--family F]
```

- **`help`** — with no topic: the command, the scopes, the stores, who may
  change what, when a change counts, then every family's settings (type,
  values, default). With a family, a section or a key: that part in full —
  the help text, every value with its meaning, the default, where it is
  stored, the permission, when it counts, the examples as commands, and the
  current value. `help` reads only the catalogues and the values; it needs
  no running daemon and writes nothing. (`help` is a subcommand, as in every
  family; `--help` is the parser's own usage.)
- **`list`**, **`get`** — the value in force and where it comes from: a GUI
  daemon's answer (`user`, `instance`, `start flag` or `default`, "via
  <family>'s daemon"), else the store's file (`file`), else the default. A
  per-family setting shows each family's value; `list` folds equal values
  into one cell.
- **`set`**, **`reset`** — the value is checked against the catalogue first;
  a refusal names the setting and what it may be. Then it is written where it
  lives (§3). A GUI setting reports per family `OK`, `refused (<status>) —
  <reason>`, or `not running, unchanged`; an environment setting names the
  file, when the change counts, and the service to restart.

**cfgs never restarts anything.** For a running service the command names the
unit (`restart ao-wfen.service`); the operator restarts it.

Exit status: 0 when the change was made everywhere it was asked for (a
family whose daemon is not running is named, not counted as a failure, as
long as one took it); 1 with `aoex cfgs: <reason>` otherwise.

The catalogues come from the installed families
(`$AO_HOME/*/specs/configs/settings.yaml`); `--catalogue-root <dir>`
(`AO_CFGS_CATALOGUE_ROOT`) reads a fleet of checkouts
(`<dir>/ao-*/specs/configs/settings.yaml`) instead — a development host. With
none installed, the fleet the installation records (`AO_FLEET_ROOT`) is read.

### Examples, one per scope

```
# user — your own GUI preference, every browser and every family's GUI
aoex cfgs set fgui.tables.max-length 30
aoex cfgs reset fgui.tables.max-length

# instance — one family's GUI for every user; without --family every family's
aoex cfgs set fgui.general.colour-mode slate
aoex cfgs set fgui.general.colour-mode forest --family pacm
aoex cfgs get fgui.general.colour-mode

# estate — a line of an environment file; the service is named, not restarted
aoex cfgs set wfen.engine.service-account bs29
#   wfen.engine.service-account = bs29   (AO_WFEN_SERVICE_ACCOUNT in /appl/ao/config/ao.env)
#     takes effect from the next command started; after a restart of ao-wfen.service
#     a running service reads it at its start — restart ao-wfen.service (cfgs never restarts a service)
aoex cfgs list wfen --scope estate
```

## 5. Who may change what

On an estate with accounts (`aoex user login` first):

| setting | needs | checked by |
|---|---|---|
| a user setting | your session — each account changes only its own | the GUI daemon |
| an instance setting | the `configure` permission | the GUI daemon (the same check as the setting's own route) |
| the GUI authorization policy (`fgui.general.auth-errors`) | `admin-users` | the GUI daemon |
| an estate setting | the `configure` permission | `aoex cfgs`, against the estate's account store and roles |

Without accounts (local mode) the files' own permissions are the gate; a user
setting belongs to the OS user.

## 6. Adding a family's settings

1. Write `specs/configs/settings.yaml` in the family's repo (§2). Take the
   meaning, the default and the range from the family's `docs/md/configs.md`
   — that document stays the reference; the catalogue makes it changeable.
2. Keep the family's `INSTALL_STEPS` with `specs` (`specs/deploy/host/
   repo.conf`) — the catalogue is installed with the specs tree.
3. Check it: `aoex cfgs --catalogue-root <fleet> help <family>` reads the
   checkout; a catalogue that fails the check is named on stderr.
4. A store of the family's own (a file only it reads) may be named in
   `store`; cfgs shows such a setting and refuses to change it — the store
   joins cfgs-lib's list when cfgs can write it.

The catalogues shipped so far: **fgui** (30 — the GUI's settings), **wfen**
(11 — the engine's mode, caps and service account, its runs, its lineage),
**pacm** (3 — the default engines and the worklist backend).
