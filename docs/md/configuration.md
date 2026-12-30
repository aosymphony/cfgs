---
kind: operations
---

# Configuration

## Every family's key-values — explained, checked and changed by the same rules in the GUI and on the command line

*Consumers: operators changing a key-value, family maintainers adding their key-values*

**aomation GmbH**

*Guide*

*Companion documents: [README](../../README.md) · family ao [configuration](../../../ao/docs/md/configuration.md) (the precedence, for the fleet) · guip [configs](../../../guip/docs/md/configs.md) §6 (the Configuration window and `/api/v1/settings`) · wfen [configs](../../../wfen/docs/md/configs.md) · pkgm [configs](../../../pkgm/docs/md/configs.md)*

## 1. What cfgs is

A key-value of the estate lives in one of several places — an account's GUI
preferences, a family GUI daemon's configuration, an environment file of the
installation. cfgs gives all of them one description and one command — in
the browser and on the command line, with an extensive help; configs do not
only control the GUI:

- every family declares its key-values in a **catalogue**,
  `specs/configs/settings.yaml`, installed with the family;
- the library **cfgs-lib** owns the catalogue format: it checks a
  catalogue, checks a value against its key-value, and reads and writes the
  stores;
- the command **`aoex cfgs`** explains every key-value, shows its value and
  changes it where it lives.

The guip daemon's `/api/v1/settings` routes run the same code (the
daemon's `settings` module is built on cfgs-lib), so the browser and the
command line never disagree on a rule.

## 2. The catalogue

One file per family, `specs/configs/settings.yaml`. `install host` copies a
family's `specs/` tree to `$AO_HOME/<family>/specs/` (the `specs` step), so
the catalogue travels with the family; `aoex cfgs` reads the installed ones.

```yaml
family: wfen
settings:
  - key: wfen.engine.service-account      # <family>.<part>.<name>
    group: security                       # one of the fleet's sixteen groups (§7)
    scope: estate                         # user | instance | estate
    store: ao-env                         # where the value lives (§3)
    env: AO_WFEN_ENGINE_SERVICE_ACCOUNT          # the variable, for ao-env / env-file
    label: service account                # as a window shows it
    type: string                          # enum | int | bool | string | text | colour | path | count | map | url | secret-ref
    default: wfen
    help: >-
      The account a run no person started acts as — …
    examples:
      - { value: bs29, gives: "scheduled runs act as the person bs29" }
    applies: [next-command, "restart:ao-wfen.service"]
  - key: wfen.engine.mode
    group: engines
    scope: estate
    store: env-file
    file: config/wfen.env                 # relative to $AO_HOME
    env: AO_WFEN_ENGINE_MODE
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
| `key` | `<family>.<part>.<name>` — the owning family first; the key is the value's name in every store, so it is never renamed |
| `group` | one of the fleet's **sixteen groups** (§7.1) — exactly one; an unknown group or none is a catalogue error (a `section` still written is read and must be declared) |
| `scope` | `user` (each account its own value), `instance` (one value for every user of a family's GUI daemon, or of the estate's GUI policy), `estate` (one value for the host) |
| `store` | where the value lives — §3 |
| `field` | the name inside the store, where it differs from the key's last part |
| `env`, `file` | the variable (`ao-env`, `env-file`) and the file (`env-file`, relative to `$AO_HOME`); the variable is derived from the key when `env` is left out — `<family>.<group>.<key>` → `AO_<FAMILY>_<GROUP>_<KEY>` (upper case, `.` and `-` → `_`; the family `ao` is the prefix itself: `ao.ceph.fs.name` → `AO_CEPH_FS_NAME`); a written `env` is the derived name, a fleet variable the parameter registry declares (`AO_WL`, `AO_WF`), or a name the registry still lists as pending (op/ao `specs/params/envs.yaml`, check-params E13) |
| `env_legacy` | a renamed variable's former name and the release from which it is refused (`{name: REN_LISTEN, until: v1.2.0}`): until then every reader takes the variable first, the former name after; `set key` and `reset key` write the variable and take a former line out; `aoex cfgs migrate envs` renames what a node still holds |
| `env_retired` | the former name once its release has come (`{name: CTPL_LISTEN, until: v1.1.37}`, the `env_legacy` moved here): no reader takes it; `get key` refuses a key-value whose file still holds it, naming the variable; `set key` and `reset key` take its line out; `aoex cfgs migrate envs` renames it, and the install runs that and stops an activation while one remains |
| `parameter` | the registry id of the parameter this key-value is the default of (`workload`, `bench-cephfs-size`): a command not given `--<id>` (or the card variable `<ID>`) takes the key-value; `help` names the parameter (check-params E15: the parameter exists and reads this variable) |
| `type` | `enum` (with `values`), `int` (with `min`, `max`), `number` (any finite number, with `min`, `max`), `bool`, `string` (not empty), `text` (a text, or empty), `colour` (`#rrggbb`), `path`, `count` (a number or `all`), `map` (name → true/false), `url` (http(s), or empty = off), `secret-ref` (a secret by reference, never the secret: `env:NAME`, `file:/abs/path`, `vault:<connection>/<path>#<field>`, `credential:<name>`, `safe://<backend>/<path>#<field>`, or empty = none; a plain value is refused without being repeated, and cfgs never resolves a reference) |
| `default` | the value when nothing is stored — itself checked against the type |
| `help`, `examples` | the help text and example values with what they give |
| `gui` | for a user key-value: where the GUI keeps its browser copy |
| `applies` | when a change counts: `now`, `next-command`, `restart:<unit>` (any number); none is `now` |
| `nodes` | store `estate-records` only: the value may differ per node of the estate (`set key … --node N` writes that node's override beside the estate-wide value) |
| `host_only` | an environment key-value with one value for the host: no family and no account layer (§7.2.1) |
| `accounts` | an environment key-value an account may have its own value of, over the family's (§7.2.1) |
| `aliases` | the former keys of a renamed key-value, accepted by `get key`, `set key`, `reset key`, `force key` and `help` for one release (a note names the new key); the stored value does not move |

A renamed family's catalogue names its former names beside `family:`, for one release after the rename (`formerly: [<old name>]`):

- a key under a former name (`<old name>.<part>.<name>`) answers as the key of today (`<family>.<part>.<name>`) in `get key`, `set key`, `reset key`, `force key` and `help`;
- the catalogue is found by a former name as by the name of today;
- a former key (`aliases`) may start with a former name.

When that release is over, the name moves from `formerly` to `retired` (`retired: [<old name>]`): a key, a catalogue or a `--family` named by it is refused, and the refusal says the name of today.

The check (cfgs-lib `check`, run on every catalogue `aoex cfgs` reads) refuses:

- a key outside its family, or a key of fewer than three parts;
- a key-value without a group or with one not in the vocabulary;
- a key twice;
- a former key (`aliases`) outside its family and its former names, or one that names another key-value too;
- a former name (`formerly`, `retired`) that is no family name (lower-case letters and digits), or a retired one that is still read;
- an unknown type or scope;
- a user key-value outside `user-prefs` or without its browser copy;
- an estate key-value outside an environment file or the estate's records (and one there that is not an estate key-value);
- a record key (`<family>.<part>.<name>.<field>` with one placeholder `<name>`) outside the estate's records, or with its placeholder first or last;
- a key-value of the estate's records without its file, and `nodes: true` outside them;
- an environment key-value without its file, or a record key in one (it derives no variable);
- a former variable (`env_legacy`, `env_retired`) on a key-value outside an environment file, equal to the variable, or without a release `vX.Y.Z`;
- a `parameter` that is not a registry id (the flag as typed, without dashes);
- an `applies` it does not know;
- an enum without values;
- a key-value without help;
- a default that is not a valid value.

A catalogue that fails is named and left out; the others stand.

## 3. The stores

| store | where | how cfgs writes it |
|---|---|---|
| `user-prefs` | `$AO_DATA/ao/guip-prefs/<account>.json` (0600, directory 0700), one file per account, shared by every family's GUI | through any running GUI daemon |
| `guip-config` | `$AO_DATA/<family>/guip/config.json` | through each family's GUI daemon (`--family F`: F's only) |
| `guip-settings` | `$AO_DATA/<family>/guip/settings.json` | likewise; the daemon applies it at once |
| `guip-auth` | `$AO_DATA/ao/guip-auth.toml`, the estate's GUI authorization policy | through any one GUI daemon |
| `ao-env` | a `NAME=value` line of `$AO_HOME/config/ao.env` | directly |
| `env-file` | a `NAME=value` line of `$AO_HOME/<file>` (`config/wfen.env`) | directly |
| — a family's value of an environment key-value | `$AO_DATA/<family>/cfgs/env.json` (§7.2.1) | directly |
| `cfgs` | `$AO_DATA/<family>/cfgs/layer.json` — a layered value only cfgs-lib reads (§7) | directly |
| `estate-records` | `<estate store>/<file>` — a family's YAML file of records in the shared filesystem every node mounts (else `$AO_HOME/config/<file>`); one source for every node (§3.1) | directly |

### 3.1 The estate's records

A family keeps records every node reads from ONE file — the moni rule set's rules (`moni.rules.<rule>.<field>`, moni docs/md/monitoring-rules.md):

- the estate store: `AO_ESTATE_STORE` (`none` = none), else the store the node was written into (`$AO_DATA/estm/estate-store`), else `$AO_DATA/cephfs/estate` where it is there — the estate inventory's rule; without one `$AO_HOME/config/<file>`;
- a RECORD KEY has one placeholder: `moni.rules.<rule>.interval-secs` is the key-value `interval-secs` of every rule — `aoex cfgs set key --key moni.rules.host.interval-secs --value 30` writes `rules: {host: {interval-secs: 30}}`;
- `--node N` (a key-value with `nodes: true`) writes that node's override beside it: `rules: {host: {nodes: {N: {interval-secs: 30}}}}`;
- a plain key of the store is a top-level field (`moni.ruleset.evaluator` → `evaluator:`);
- a reset removes the field, and the record and map it leaves empty — the family's own value holds again;
- the file is written whole (a temporary file renamed over it; a new one 0644), every other record kept, under a head that says cfgs writes it;
- one value for the estate: no family layer (`--family` is refused), never forced;
- the GUI writes the same (PUT `/api/v1/settings?node=N`, guip configs.md §6).

**The layers of a layered key-value** (§7):

- `guip-config` keeps a family's own value in its `config.json` (family ao's is the global one; a field absent is inherited).
- `user-prefs` and `cfgs` keep a family's (and the global) value in `$AO_DATA/<family>/cfgs/layer.json` (`values`).
- Family ao's file also holds what is forced (`forced`, `forced_groups`).
- An account's own value stays in its preferences file.
- Layered values are written by cfgs-lib directly — `aoex cfgs` needs no running daemon for them, and an open GUI takes the change at its next read.

**A change of any of these files** (an account's values, a layer, an environment file, the records, the user exits):

- is made under the file's lock (`<file>.lock` beside it), on what the change before wrote: two at the same moment are both kept, from two windows, the GUI and the command line, or two nodes on a shared directory;
- is synced to the disk before it takes the file's place;
- is refused when the file is there and cannot be read or understood — the message names the file, and nothing is changed; an empty file counts as one that holds nothing.

**An environment file** keeps every other line and every comment:

- the first active line of the variable is replaced, a later duplicate removed, a missing one appended;
- a reset removes the line, so the default holds again;
- a renamed key-value's former line (`env_legacy`, `env_retired`) is taken out by a set and a reset — the value stands under the derived name;
- the file is written whole (a temporary file renamed over it); it keeps its mode, a new one is 0644;
- a value is written bare, in double quotes when a shell would split it;
- a value with a double quote, a backslash, a `$`, a backtick or a control character is refused — the `aoex` dispatcher (which hands ao.env's `AO_*` lines to every command), systemd's `EnvironmentFile` and a shell sourcing the file would each take it differently.

**A family's own directory** under `config/` (`config/pkgm/` for
`pkgm.runs.wl-launch` in `config/pkgm/runs.env`) is made when `$AO_HOME/config`
is there; without it — no installation — the write is refused.

**A value in the process environment wins** over `config/<family>.env`;
the dispatcher loads ao.env's `AO_*` lines into it. `set key` says so when the
shell already carries the variable.

## 4. The command

```
aoex cfgs help [<family>|<group>|<family>.<group>|<key>]
aoex cfgs list keys [--catalogue-family F] [--family F] [--group G] [--scope user|instance|estate] [--for P] [--suite S] [--output json]
aoex cfgs get key --key <key> [--family F] [--account A] [--node N] [--for P] [--suite S] [--output json]
aoex cfgs set key --key <key> --value <value> [--family F | --account A | --node N]
aoex cfgs reset key --key <key> [--family F | --account A | --node N]
aoex cfgs reset key --group G [--family F]
aoex cfgs force key --key <key> | --group <group> [--clear true]
aoex cfgs export keys --file F [--catalogue-family F] [--group G]
aoex cfgs import keys --file F [--dry-run true]
aoex cfgs list versions [--key K] [--output json]
aoex cfgs rollback change --to N [--key K] [--dry-run true]
aoex cfgs watch changes [--after G] [--timeout-secs S] [--output json]
aoex cfgs rollout key --key K --value V --nodes A,B,… [--bake-secs S] [--health-command C] [--allow-warn true] [--dry-run true]
```

- **`help`** — with no topic: the command, the layers, the scopes, who may
  change what, when a change counts, the sixteen groups, then every family's
  key-values by group (scope, values, default). With a family, a group, a
  family's group or a key: that part in full — the help text, every value
  with its meaning, the default, the group and scope, the layers, where it is
  stored, the permission, when it counts, the examples as commands, and the
  current value. `help` reads only the catalogues and the values; it needs no
  running daemon and writes nothing.
- **`list keys`** — the key-values BY GROUP, in the groups' order, with the value in
  force, the scope tag and the source: without `--family` the global
  configuration (family ao: every key-value), with `--family F` F's (its own
  catalogue's key-values, every layered one, its GUI daemon's switches). A
  family that runs F and holds a value is named as a candidate (`; in a run
  of prot=zip`); `--for P` (default `AO_RUN_FAMILY`) resolves as in P's run,
  `--suite S` (default `AO_RUN_SUITE`) as in a call through the suite S.
- **`get key`** — one key-value for one family (`get key --key <key> --family <family>`, without a
  family the global one): `pkct: <key> = <value>   [<source>]`, then every
  layer — `global` (FORCED when it is), `suite <family>`, the running family, `own`, `account`,
  the candidates — and what **reset to inherited** gives. A key-value that is
  not layered says `one value, not inherited` and its source (`host`, the
  daemon's, `default`).
- **`set key`**, **`reset key`** — the value is checked against the catalogue first;
  a refusal names the key-value and what it may be. A **layered** key-value is
  written at a layer: `--family F` F's own value (`--family ao` the global
  one); without `--family` your account's value (a per-account key-value) or
  the global one. A set below a forced global is refused, naming the force.
  `reset key` removes the value of that layer — the next weaker one holds again
  (**reset to inherited**); `reset key --group G` does it for every key-value of
  the group. A key-value that is **not layered** is written where it lives
  (§3): a GUI daemon's switch through the daemon (`--family F` names it), an
  environment key-value in its file (the global value; `--family F` writes F's own, §7.2.1),
  naming when the change counts and the service to restart.
- **`--account A`** — a per-account key-value's own value of the account A (not only of your own): `set key` and `reset key` write and remove it, `get key` shows the value in force for A.
  - It holds for that account alone, in every family, over the family values: it is refused with `--family`, and for a key-value that has one value for all accounts.
  - Your own account needs your session, another account `configure` on ao.
  - Another account must exist: on an estate with accounts usrm is asked (`aoex usrm list local-accounts --output json`), and an account it does not name is refused — `--account A: no such account`; so is the call when usrm gives no answer (it is not installed, or the session may not list the accounts: `admin-users`). Nothing is read or written then.
  - `reset key --group G` takes no `--account`: one key-value at a time.
  - `get key --output json` names who holds a value of its own: `families_own` (family, value), and with `configure` on ao `accounts_own` (account, value).
- **For whom a value holds** — the two columns `families` and `accounts` of the Configuration table, as commands:
  - families `all`: `set key --key K --value V --family ao` (the global value).
  - families `current` or a list: `set key --key K --value V --family F`, once per family.
  - accounts `all`: no account's value — the family's value holds for every account.
  - accounts `current`: `set key --key K --value V` (your own account, a per-account key-value).
  - accounts a list: `set key --key K --value V --account A`, once per account.
  - an account's value is not kept per family: with accounts other than `all` the families are `all`.
- **`--node N`** — a key-value of the estate's records (§3.1) that may differ per node: `set key` and `reset key` write and remove that node's override; `get key` shows the value in force on that node (its override, else the estate's).
- **`force key`** — force the global value of a layered key-value, or of every
  layered key-value of a group, over every family and every account;
  `--clear true` lifts it.

- **`export keys`** — the configuration as a file to carry to another estate (`kind: cfgs-keys`, `version: 1`, written 0600): every value stored at the global, family, host, estate-record and node layers and every force, for one catalogue family (`--catalogue-family`), one group or all. Account values and a GUI daemon's switches are not carried; a secret is never in it (a secret is stored as a reference, `secret-ref`).
- **`import keys`** — the file of `export keys` put into this estate. Every entry is checked against this estate's catalogue first; one that does not validate refuses the whole file, naming each (`entry N: …`), and nothing is written. A value already equal is skipped; the rest is written layer by layer, the forces last, each change in the audit with `via import <file>`. `--dry-run true` lists what would change.
- **`list versions`** — the versions of the configuration: the audit's changes numbered from 1. Versions are read from an unbroken chain only: a broken chain refuses.
- **`rollback change --to N`** — the values put back as they were at version N: for every key changed after N (one key with `--key`) the value before its first later change, at its layer. Forces are lifted first and set again last. A change that cannot be put back — `migrate units`, `migrate envs`, a GUI daemon's own value — refuses the whole rollback, nothing written. Each change is in the audit with `via rollback to N`; `--dry-run true` lists them.
- **`watch changes`** — waits for the next change of a key-value and names it: the generation, the key, the layer, the family, the action — never the value. Every change through cfgs bumps the generation in `$AO_DATA/state/cfgs/changed.json` (inotify, no polling); a reader passes the last generation it saw with `--after`, so no change is lost between two calls. With `cfgs.changes.ntfr-event` true, a change that applies at once is also sent as the ntfr event `cfgs.key.changed` (fields key, action, layer, family, account).
- **`rollout key`** — a key-value of the estate's records that may differ per node (`nodes: true`) rolled out node by node: on each node of `--nodes` in turn its override is set, the bake time passes (`--bake-secs`, default 30), then the health gate runs — `aoex hlth status --scope ao --node true --url http://{node}:7899` by default, `--health-command` or `cfgs.rollout.health-command` otherwise (`{node}` replaced); exit 0 passes, exit 1 (warn) passes with `--allow-warn true`. A failed gate puts the nodes done back in reverse order and stops, naming the node and the gate's output. When every node passed, the estate's value is set and the overrides are removed. `--dry-run true` shows the plan.

**cfgs never restarts anything.** For a running service the command names the
unit (`restart ao-wfen.service`); the operator restarts it.

Exit status:

- 0 when the change was made everywhere it was asked for (a family whose daemon is not running is named, not counted as a failure, as long as one took it);
- 1 with `aoex cfgs: <reason>` otherwise.

Where the catalogues come from:

- the installed families (`$AO_HOME/*/specs/configs/settings.yaml`);
- `--catalogue-root <dir>` (`AO_CFGS_CATALOGUE_ROOT`) reads a fleet of checkouts (`<dir>/ao-*/specs/configs/settings.yaml`) instead — a development host;
- with none installed, the fleet the installation records (`AO_FLEET_ROOT`) is read.

### Examples, one per scope

```
# user — your own GUI preference, every browser and every family's GUI
aoex cfgs set key --key guip.tables.max-length --value 30
aoex cfgs reset key --key guip.tables.max-length

# instance — one family's GUI for every user; without --family every family's
aoex cfgs set key --key guip.general.colour-mode --value slate
aoex cfgs set key --key guip.general.colour-mode --value forest --family pkgm
aoex cfgs get key --key guip.general.colour-mode

# estate — a line of an environment file; the service is named, not restarted
aoex cfgs set key --key wfen.engine.service-account --value bs29
#   wfen.engine.service-account = bs29   (AO_WFEN_ENGINE_SERVICE_ACCOUNT in /appl/ao/config/ao.env)
#     takes effect from the next command started; after a restart of ao-wfen.service
#     a running service reads it at its start — restart ao-wfen.service (cfgs never restarts a service)
aoex cfgs list keys --catalogue-family wfen --scope estate
```

## 5. Who may change what

On an estate with accounts (`aoex usrm login` first):

| key-value | needs | checked by |
|---|---|---|
| your account's value of a user key-value | your session — each account changes only its own | `aoex cfgs`, the GUI daemon |
| a global value (family ao), a force | `configure` on `ao` | `aoex cfgs`, the GUI daemon — the rights table, per object |
| a family's own value | `configure` on that family (`ao:<family>`) | likewise |
| a GUI daemon's switch | the `configure` permission | the GUI daemon (the same check as the key-value's own route) |
| the GUI authorization policy (`guip.general.auth-errors`) | `admin-users` | the GUI daemon |
| an estate key-value | the `configure` permission | `aoex cfgs`, against the estate's account store and roles |
| a value of the estate's records (estate-wide or a node's override) | `configure` on `ao` | `aoex cfgs`, the GUI daemon |

Without accounts (local mode) the files' own permissions are the gate; a user
key-value belongs to the OS user.

## 5.1 The audit of every change

- Every change made through cfgs — `set key`, `reset key`, `reset key --group`, `force key`, `force key --clear true`, and those of `import keys`, `rollback change` and `rollout key` — is one line of `$AO_DATA/state/cfgs/audit.jsonl` (0600).
- A line holds the time, the account (the session's, else the OS user), the action, the key (or group), the layer (`global`, `family`, `account`, `host` for an environment file, `daemon` for a GUI daemon's store, `estate` or `node` for the estate's records — the node in the family field), the family and the values before and after.
- A change made by `import keys` or `rollback change` names it in `via` (`import <file>`, `rollback to N`); `list changes` shows it.
- Each line carries the SHA-256 of the line before it: a removed or edited line breaks the chain.
- `aoex cfgs list changes [--key K | --group G] [--since DATE] [--output json]` shows the changes and checks the chain; a broken chain is reported with exit 1.

## 6. Adding a family's key-values

1. Write `specs/configs/settings.yaml` in the family's repo (§2), every key-value with its `group` (§7.1). Take the
   meaning, the default and the range from the family's `docs/md/configs.md`
   — that document stays the reference; the catalogue makes it changeable.
2. Keep the family's `INSTALL_STEPS` with `specs` (`specs/deploy/host/
   repo.conf`) — the catalogue is installed with the specs tree.
3. Check it: `aoex cfgs --catalogue-root <fleet> help <family>` reads the
   checkout; a catalogue that fails the check is named on stderr.
4. A store of the family's own (a file only it reads) may be named in
   `store`; cfgs shows such a key-value and refuses to change it — the store
   joins cfgs-lib's list when cfgs can write it.

The catalogues shipped: more than 60, with more than 1600 key-values, in 16 groups.

- ao (the most: the estate's install key-values, the Ceph cluster's desired state (group ceph) and the gates' `ao.gate.*`);
- bnch (the benchmarks' parameters, the bench store and the named variants, group bench — `bnch.bench.*` in `config/bnch/bench.env`);
- guip (the GUI's), wfen and wlen (the engines');
- moni (the watch, the SLA, the rule set's record keys `moni.rules.<rule>.<field>`, `moni.nodes.<node>.<field>`, `moni.ruleset.evaluator`);
- pkgm, usrm (the accounts; its keys start with `user.`);
- prot (the correlation, the storage, the scan and the notices, the benchmark prot's thresholds and variants);
- migr, obsv, prvd;
- acse (the price catalogue of the sales enablement, group sales — `acse.*` in `config/acse/acse.env`; internal);
- every other family its `<family>.runs.wl-launch` and `wl-fast`;
- every key-value names its group; the gate family ao `gate/check-config-groups.py` checks the fleet's.

## 7. Global and family configuration

There is a global configuration in family ao and a specific one in each
family. A substrate config overrides a product or suite config, which
overrides the global; the global can be forced to override all, per config
item. The config items are grouped.

### 7.1 The groups

ONE vocabulary for the fleet, owned here: `specs/configs/groups.yaml`, embedded
in cfgs-lib (`groups`). Every key-value names exactly one; the order is the order
of the Configuration window's windows, of `list keys` and of `help`:

| group | holds |
|---|---|
| engines | which workflow, workload, document and GUI engine runs a command; the engines' modes |
| runs | runs and scheduling — wl-launch (daemon · spawn), wl-fast, queues and worklists, polls |
| resources | workers, pools, threads, parallel steps, caps, the overload thresholds, timeouts |
| storage | chain roots, stores and state directories, archivers, compression, container size, copies, record retention |
| ceph | the estate's Ceph cluster as desired state: the pools' placement groups, bulk and autoscaler, the OSD memory target and scheduler profile, the MDS cache (`ao.ceph.*`; compared and applied by `ceph-desired.py` of the family bnch's `scripts/nodes`) |
| connections | endpoints, URLs, ports, TLS, the firewall, the Collabora and docp addresses, connection directories |
| security | access, the login options, authorization errors, roles, service accounts, key references |
| ai | the AI providers, their keys (by reference), the provider manifests |
| documents | the document engine, the document types, the translation engine, the message catalogue |
| integration | migration, the BPMN renderer, external systems (SAP, other schedulers) |
| appearance | firm name and accent colour, colour mode, borders, fonts, forms, workflow boxes, display modes |
| tables | the column rule, the ↔ / ↕ defaults, the shortening rule, the rows for the average, the lengths |
| messages | message mode, file and rows, traces, the refresh interval, lineage events, the estate watch |
| gates | the fleet gates: each gate's severity (fail · warn · off), the families it counts, its thresholds (`ao.gate.<name>.*`; waivers: `aoex sdlc gate waiver`) |
| bench | the benchmarks: thresholds, nodes, sizes, jobs, durations, the fill, the watchdog, the quiet nodes, the benchmark lock, the bench store, and the named variants (`<family>.bench.*`; a run's own parameters override them) |
| sales | the price catalogue of the sales enablement (internal): list prices per unit and edition, edition factors, the positioning band, bundle, term and partner discounts, appliance, support and credit terms — every quote is computed from it |

### 7.2 The layers

A **layered** key-value — store `user-prefs`, `guip-config` or `cfgs` — has a
value per layer. For a family (the TARGET: the family whose GUI shows it, or
whose code reads it) the value in force is, from the weakest to the strongest:

| | layer | where |
|---|---|---|
| 1 | the catalogue's default | the catalogue |
| 2 | **global** — family ao's value | ao's layer |
| 3 | **the suite** the command was started through (`aoex <suite> …`, the suite's GUI; `AO_RUN_SUITE`): the defaults it gives everything that runs under it | the suite's layer |
| 4 | **the running product** — the family whose command is running (`AO_RUN_FAMILY`, which wfen sets for every run), when its install closure (family ao `specs/deploy/family-deps.yaml`, `require-all`) holds the target: the default it gives the substrates it runs | that family's layer |
| 5 | **own** — the target's own value: a substrate's own value beats the product's and the suite's | the target's layer |
| 6 | **account** — an account's own value, for a per-account key-value (appearance, tables, messages) | the account's preferences |

and over all of them a **forced global**: family ao forces a key-value, or a
whole group, and its value holds for every family and every account; below it
the item is read-only ("forced by global") and a set is refused, naming the
forcing layer (`… forced by global (family ao, its group tables) — only the
global value counts; lifting it needs configure on ao`). A reset below a force
is allowed: it removes a value that does not count while the force holds.

**The suite of a call** (`AO_RUN_SUITE`):

- It is set when a command is started through a suite, on the command line or in the suite's GUI. Without a suite nothing changes.
- The outermost suite counts: a suite that calls another suite keeps its own settings in force for everything below.
- It holds for the products and the substrates of the call, in nested workflows, for a queued run, on another node and after a resume. The run's record names it (`suite`).
- A command, a schedule or a trigger stored through a suite keeps it in its record and runs with the same settings later. A change made without a suite leaves it as it is.
- It only chooses defaults and is never a right: anybody can set a variable. A key-value that guards something (rights, sign-in, secrets, gates, the audit trail) never takes a suite's value, and a forced global value stays in force.
- A name that is no suite, or a suite that is not installed, is ignored with a warning.
- User exits take no suite: a suite cannot switch off an exit of the estate.

**A substrate run by two products** takes the value of the one whose command is
running: pkct in a pkgm run takes pkgm's value, in a prot run prot's. **Outside
a run** the families that could be the caller and hold a value are shown as
**candidates** and none is used — `get key --key <key> --family pkct` prints `candidates  prot =
zip (in a run of that family; outside a run none is used)`. The caller layer is
any family whose closure holds the target, whatever its class (pkgm is
`CLASS=substrate` in its repo.conf and still gives pkct its value in a pkgm
run); the global family ao is never a caller.

**Every value says its source**: `default` · `global` · `suite <family>` · `<family>` (the running
one) · `own` · `account` · `forced` — and, for a key-value that is not layered,
`host` (an environment file), `estate`, the daemon's `own` or `start flag`.
**Reset to inherited** removes one layer's value: the account's (back to the
family's value), a family's own (back to the running product's, else global,
else the default), the global one (back to the default).

**Not layered** — one value, not inherited, never forced:

- an environment key-value with one value for the host (§7.2.1);
- the estate's authorization policy (`guip-auth`);
- a GUI daemon's running switches (`guip-settings`: the document engine).

#### 7.2.1 The layers of an environment key-value

An environment key-value (store `ao-env`, `env-file`) has the same layers, in the same order:

| | layer | where |
|---|---|---|
| 1 | the catalogue's default | the catalogue |
| 2 | **global** — the host's line | its environment file, as always |
| 3 | **the suite** the command was started through | that suite's `$AO_DATA/<suite>/cfgs/env.json` |
| 4 | **the running product** | that family's `$AO_DATA/<family>/cfgs/env.json` |
| 5 | **own** | the target family's `$AO_DATA/<family>/cfgs/env.json` |
| 6 | **account** — only for a key-value with `accounts: true` | `$AO_DATA/ao/cfgs/env-accounts/<account>.json` (0600) |

- `aoex cfgs set key --key <key> --value <value> --family F` writes F's own value; without `--family`, or with `--family ao`, the host's line is written.
- `aoex cfgs force key --key <key> | --group <group>` makes the host's value hold over every family and account.
- Where no family and no account holds a value, the value is the host's line, else the default; the source is then `host` or `default`.
- A family's own value needs `configure` on `ao`, as the host's line does: these key-values name programs, directories and addresses.

How a command takes it:

- `aoex <family> …` sets the variables whose value in force comes from a layer over the host's line, for the command it starts.
- `AO_CFGS_LAYERED` names them, so a nested `aoex` resolves them again for its own family.
- A variable given to the call wins over every layer, as it wins over the file.
- A variable that repeats the host's line counts as the host's line.
- A running service keeps the host's value from its start; the workflow engine asks per family for what it decides per family (the processing period, wfen [schedule-algebra](../../../wfen/docs/md/schedule-algebra.md) §5).

One value for the host, never layered and never forced:

- a key-value of the group security, ceph or gates;
- a key-value of the family ao (the installation itself);
- a key-value only a service reads at its start (`applies` names nothing but `restart:<unit>`);
- a key-value whose catalogue says `host_only: true`.

### 7.3 The views

**Family ao's GUI shows the GLOBAL configuration** — every key-value of every
installed catalogue (the host's, the estate's, the accounts' and the values
every family inherits); `aoex cfgs list keys` without `--family` is the same view.
**Every other family's GUI shows that family's configuration** — its own
catalogue's key-values, every layered key-value and its daemon's switches, each
value with its source; `aoex cfgs list keys --family F` is the same view. The GUI and
the command line resolve with the same code (cfgs-lib `layers`), so they cannot
disagree.

The GUI's window shows the key-values under two items. Which one is decided
here, by `view_item` (cfgs-lib `layers`):

| item | holds |
|---|---|
| common | in a family: every layered key-value of another family's catalogue; in ao: every layered key-value |
| family | in a family: its own catalogue and what is not layered; in ao: what is not layered — one value for the host, the estate or ao itself |

- A change under *common* in family F is F's own value, as `aoex cfgs set key --key <key> --value <value> --family F`; its reset is `aoex cfgs reset key --key <key> --family F`.
- `keep_own` names, for a global value, the families with a value of their own: a change of the global value does not reach them; none is named while the value is forced.
- An environment key-value (stores `ao-env`, `env-file`) stands under *family*; its layers are those of §7.2.1.

