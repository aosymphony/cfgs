# ao-cfgs — configuration

**Every family's key-values, changed in the GUI or on the command line, by
the same rules.**

- Each family declares its key-values in a catalogue of its own.
- `cfgs` reads the catalogues of the installed families, explains every key-value, checks a new value, writes it where it lives and says when it takes effect.
- The fgui daemon uses the same library, so the browser and the command line never disagree on a rule.
- Configs do not only control the GUI, so configuration is a family of its own, `aoex cfgs`.

> **substrate · shared** · surfaces: **CLI** (`aoex-cfgs`) + **library** (`cfgs-lib`)

## The catalogue

Every family ships `specs/configs/settings.yaml`; `install host` puts it
beside the family. One entry per key-value:

| field | |
|---|---|
| `key` | the family first: `fgui.tables.max-length`, `wfen.engine.service-account` |
| `group` | one of the fleet's fifteen groups (`specs/configs/groups.yaml`: engines · runs · resources · storage · ceph · connections · security · ai · documents · integration · appearance · tables · messages · gates · bench) |
| `scope` | `user` (each account its own), `instance` (one family's daemon, every user), `estate` (the whole host) |
| `store` | where the value lives: `user-prefs` (`$AO_DATA/ao/fgui-prefs/<user>.json`), a family daemon's file, `ao-env` (`$AO_HOME/config/ao.env`), … |
| `type`, `values`, `default` | what may be set, each value with its meaning |
| `help` | what the key-value does, its effect, examples |
| `applies` | at once, or after a restart of a named service |

## The command

```
aoex cfgs help [<family>|<group>|<key>]     # every setting: group, scope, values, default, layers, permission
aoex cfgs list kvs [<family>] [--family F] [--group G] [--json]   # by group; --family F: F's configuration
aoex cfgs get key [<family>] <key>              # the value, its source, every layer
aoex cfgs set kv <key> <value> [--family F]    # F's own value (ao = global); without: your account / global
aoex cfgs set kv moni.rules.host.interval-secs 30 [--node N]   # the estate's records: one source, a node's override
aoex cfgs reset key <key> [--family F]          # reset to inherited; reset key --group G
aoex cfgs force key <key|group> [--clear]       # the global value over every family and account
```

**Global and family configuration** (docs/md/configuration.md §7):

- a layered key-value resolves global (family ao) < the product running the family < the family's own < the account;
- a forced global holds over all.

The rules of the command:

- `help` reads the catalogues only, so it works without a running daemon.
- A user key-value needs a session; an instance key-value the family's `configure` permission; an estate key-value an admin.
- A key-value kept in `ao.env` is written there and the command names the service to restart — restarting stays with the operator.

## Status

The guide is [docs/md/configuration.md](docs/md/configuration.md).

**Built:**

- the library `cfgs-lib`: the catalogue format, its check, value validation, the stores, the `estate` scope, the `env-file` store, the `url` type and `applies`;
- the command `aoex cfgs`: help · list · get · set · reset · force;
- the catalogues of every family that ships `specs/configs/settings.yaml` (the guide's §6);
- the fgui daemon's `settings` module runs on `cfgs-lib` (a git dependency on its cohort tag).
