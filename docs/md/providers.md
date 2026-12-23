---
kind: reference
topic: providers
---

# CFGS providers

*The outside systems the configuration family cfgs works with. cfgs keeps no provider catalogue (no `specs/provision/providers.yaml`) and provisions nothing: it reads the families' catalogues and writes the values into the estate's own stores.*

## What cfgs writes to

| Store | Reached how |
|---|---|
| `ao-env`, `env-file` — lines of `$AO_HOME/config/ao.env` and `$AO_HOME/config/<file>` | written directly; a running service is named, never restarted |
| `cfgs` — `$AO_DATA/<family>/cfgs/layer.json` | written directly |
| `user-prefs`, the layered part | written directly; the account's own value through a running GUI daemon |
| `guip-config`, `guip-settings`, `guip-auth` | through the family's GUI daemon (ao-guip), which checks the value and the permission itself |

- A GUI daemon not running is named, not counted as a failure, as long as one took the change.
- The stores and their paths: [`configuration.md`](configuration.md) §3.

## What it reads

- The key-value catalogues of the installed families, or of a fleet of checkouts (`--catalogue-root`).
- The account store and the roles (`$AO_DATA/ao/users.toml`, `$AO_HOME/config/roles.yaml`) for the permission check — family user's ([`../../../usrm/docs/md/configs.md`](../../../usrm/docs/md/configs.md)).

## Where providers are configured

- A family's providers are declared and controlled by that family (`specs/provision/providers.yaml`, `aoex <family> prvd …`).
- Their key-values, where a family has made them changeable, are key-values like any other and are changed with `aoex cfgs set key`.
