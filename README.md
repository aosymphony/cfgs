# ao-cfgs — configuration

**Every family's settings, changed in the GUI or on the command line, by
the same rules.** Each family declares its settings in a catalogue of its
own; `cfgs` reads the catalogues of the installed families, explains every
setting, checks a new value, writes it where it lives and says when it
takes effect. The fgui daemon uses the same library, so the browser and
the command line never disagree on a rule. (User-ruled 2026-10-15:
"configs do not only control the gui" — a family of its own, `aoex cfgs`.)

> **substrate · shared** · surfaces: **CLI** (`aoex-cfgs`) + **library** (`cfgs-lib`)

## The catalogue

Every family ships `specs/configs/settings.yaml`; `install host` puts it
beside the family. One entry per setting:

| field | |
|---|---|
| `key` | the family first, then the section: `fgui.tables.max-length`, `wfen.service-account` |
| `scope` | `user` (each account its own), `instance` (one family's daemon, every user), `estate` (the whole host) |
| `store` | where the value lives: `user-prefs` (`$AO_DATA/ao/fgui-prefs/<user>.json`), a family daemon's file, `ao-env` (`$AO_HOME/config/ao.env`), … |
| `type`, `values`, `default` | what may be set, each value with its meaning |
| `help` | what the setting does, its effect, examples |
| `applies` | at once, or after a restart of a named service |

## The command

```
aoex cfgs help [<family>|<section>|<key>]   # every setting: scope, values, default, where stored, permission
aoex cfgs list [<family>] [--scope user|instance|estate] [--json]
aoex cfgs get <key>
aoex cfgs set <key> <value>
aoex cfgs reset <key>
```

`help` reads the catalogues only, so it works without a running daemon.
A user setting needs a session; an instance setting the family's
`configure` permission; an estate setting an admin. A setting kept in
`ao.env` is written there and the command names the service to restart —
restarting stays with the operator.

## Status

Created 2026-10-15. Order: the catalogue format and the per-account store
(taken over from the fgui daemon, where the first catalogue — the GUI's
settings — is being built), then `aoex cfgs`, then the catalogues of the
other families (wfen and pacm first, from their `docs/md/configs.md`).
