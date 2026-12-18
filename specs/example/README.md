# CFGS examples

What ships under `specs/example`: one runnable workflow per example (`wf/`) and the fixtures they use (`fixtures/`). This page is what the GUI's examples documents window shows for the cfgs family.

- Every example runs in its own sandbox: `AO_HOME`, `AO_DATA` and `HOME` are directories of the run, and nothing is read from or written to an installation.
- The scratch estate (`fixtures/scratch-estate.sh`) holds cfgs's own catalogue and the catalogue of a fictitious family `demo` (`fixtures/demo-settings.yaml`); no account file, so the estate is open and every change is allowed.
- Addresses are fictitious: `hooks.example.org`.

## Run them

```sh
aoex sdlc run example --family cfgs --list-only true        # the examples by name
aoex sdlc run example --family cfgs           # every example, as a smoke test
aoex sdlc run example --family cfgs --name force-key
```

## Reading the key-values — group `execute`

| Example | Command | What it shows |
|---|---|---|
| `help` | `help` | the whole text, one family, one group, one key in full; an unknown topic refused |
| `list-keys` | `list keys` | every key-value by group with its layer; one catalogue, one group, one scope, one family's view, the JSON |
| `get-key` | `get key` | one key-value's value in force: the default, a global value, one family's own value, the JSON; an unknown key refused |
| `list-changes` | `list changes` | the audit of every change: all, one key since a date, the JSON with the chain verdict; a removed line breaks the chain (exit 1) |
| `migrate-units` | `migrate units` | a node's size value written without its unit: named by `--check true` (exit 1), listed by `--dry-run true`, converted and audited, the check then passes |

## Changing the key-values — group `execute`

| Example | Command | What it shows |
|---|---|---|
| `set-key` | `set key` | a dry run; an estate key-value into `ao.env` and its own environment file, the service to restart named; a layered one globally and per family; a wrong value refused |
| `reset-key` | `reset key` | reset to inherited: family → global → default, an estate key-value out of `ao.env`, a whole group |
| `force-key` | `force key` | a forced global value overrules a family's override, a set below it refused, `--clear true` lifts it; a group; an estate key-value refused |

## Policies — group `govern`

| Example | Command | What it shows |
|---|---|---|
| `set-policy-get-policy` | `set policy`, `get policy` | a parameter policy of `list keys` set, shown, used with `--policy`, set again as version 2; the default policies |
