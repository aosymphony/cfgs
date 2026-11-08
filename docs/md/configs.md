---
kind: reference
topic: configs
---

# CFGS configs

*What configures the configuration family cfgs itself. cfgs owns the fleet's settings format, the groups and the stores, and its own settings catalogue holds one setting, where the catalogues are read from; besides, it is configured by the estate's roots, a few environment variables and its group vocabulary. Every other family's settings, and how cfgs reads and writes them, are in [`configuration.md`](configuration.md).*

## Its own files

| File | What it holds |
|---|---|
| `specs/configs/groups.yaml` | the fleet's 13 setting groups, in the order of the Configuration window, `list` and `help`: engines · runs · resources · storage · connections · security · ai · documents · integration · appearance · tables · messages · gates; embedded in cfgs-lib |
| `specs/msgs/messages.yaml` | the CFGS message catalogue (`CFGS<NNNN><severity>`): the shared policy command (8001–8004) and the dry run (8120–8122) |
| `specs/deploy/host/repo.conf` | `FAMILY=cfgs`, `BINS="aoex-cfgs"`, `INSTALL_STEPS="bin man docs"`, `CLASS=substrate` |

- `specs/configs/settings.yaml` holds `cfgs.catalogue.root` (store `ao-env`, `AO_CFGS_CATALOGUE_ROOT`): `aoex cfgs help cfgs` explains it, the Configuration window shows it.

## Environment

| Variable | Meaning |
|---|---|
| `AO_HOME` | the installation: the installed catalogues `$AO_HOME/*/specs/configs/settings.yaml`, the environment files under `$AO_HOME/config/`, the roles file (default `/appl/ao`) |
| `AO_DATA` | the state: the layered values, the GUI preferences and daemon stores, the account store; never guessed — without it nothing stored there is read or written |
| `AO_CFGS_CATALOGUE_ROOT` | `--catalogue-root`: read the catalogues of a fleet of checkouts (`<dir>/ao-*/specs/configs/settings.yaml`) instead of the installed ones |
| `AO_FLEET_ROOT` | with no catalogue installed, the fleet of checkouts the installation records |
| `AO_RUN_FAMILY` | `--for`: the family whose command is running; wfen sets it for every run |
| `AO_ROLES_FILE` | the roles file for the permission check (default `$AO_HOME/config/roles.yaml`) |

- The `aoex` dispatcher sets `AO_HOME` and `AO_DATA` from `$AO_HOME/config/ao.env`.
- The account store is `$AO_DATA/ao/users.toml`; without it (local mode) the files' own permissions are the gate.

## What it reads and writes

- The catalogues of every installed family (36 in the fleet's checkouts).
- The stores of the values: `user-prefs`, `fgui-config`, `fgui-settings`, `fgui-auth`, `ao-env`, `env-file`, `cfgs` — each with its path in [`configuration.md`](configuration.md) §3.
- Its own store `cfgs`: `$AO_DATA/<family>/cfgs/layer.json`, the layered values of a family; family ao's file also holds what is forced.
- The install closure `ao-ao/specs/deploy/family-deps.yaml` (installed, else the fleet's): which family's run gives a substrate its values.
