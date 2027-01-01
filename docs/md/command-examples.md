---
kind: reference
title: CFGS — examples of every command
---

# CFGS: examples of every command

14 commands, 47 examples. Find the task in the list, copy the call, change the names.

Names, paths and addresses are examples (`example.com`, `192.0.2.x`, `/srv/demo`). A secret is always a reference (`safe://…`, `file:…`, `env:…`), never a value.

What stands behind an example:

- **tested in** a scenario: the test suite runs a call with these parameters; names and paths are replaced here. *Needs the real system* means the scenario runs only where that system is present.
- **checked against the command's parameters**: every name and value is accepted, but nobody ran this call in a test.

Every parameter of a command: `aoex cfgs <command> --help`. The tests: [`tests.md`](tests.md).

## Find a task

**Look** (see, changing nothing)

| You want to | Command |
|---|---|
| The changes of the key-values | [`list changes`](#cfgs-list-changes) |
| Wait for the next change of a key-value and say it | [`watch changes`](#cfgs-watch-changes) |
| List the keys by group with their values in force and where each comes from | [`list keys`](#cfgs-list-keys) |
| The versions: every change of the audit numbered, the value before and after | [`list versions`](#cfgs-list-versions) |

**Run** (start or steer work)

| You want to | Command |
|---|---|
| FORCE a global value over every family and account | [`force key`](#cfgs-force-key) |
| Roll a new value out node by node | [`rollout key`](#cfgs-rollout-key) |

**Change** (change something that exists)

| You want to | Command |
|---|---|
| Reset to inherited | [`reset key`](#cfgs-reset-key) |

**Move data** (content in or out)

| You want to | Command |
|---|---|
| Rename the former variables this node's environment files still hold to the names derived from the settings' | [`migrate envs`](#cfgs-migrate-envs) |
| Write the configuration as one YAML file | [`export keys`](#cfgs-export-keys) |
| Write the values of a file `export keys` wrote | [`import keys`](#cfgs-import-keys) |
| Convert every size value of this node to an explicit unit | [`migrate units`](#cfgs-migrate-units) |

**Install** (put software in place or take it away)

| You want to | Command |
|---|---|
| Put back the values of a version | [`rollback change`](#cfgs-rollback-change) |

**Settings & reference** (read or set the setup)

| You want to | Command |
|---|---|
| Show the value of one key-value in force and where it comes from | [`get key`](#cfgs-get-key) |
| Change the value of one key where it lives | [`set key`](#cfgs-set-key) |

## Look

### cfgs list changes

**The changes of the key-values**

```sh
aoex cfgs list changes
```

Result: The text `(via import `. Tested in [`export-import`](../../specs/test/cli/wf/export-import.yaml).

**Only the changes of this key**

```sh
aoex cfgs list changes --key demo.nope
```

Shows: `--key`. Result: The text `no change recorded of demo.nope`. Tested in [`set-reset`](../../specs/test/cli/wf/set-reset.yaml).

**Only what happened since a day**

```sh
aoex cfgs list changes --since 2099-01-01
```

Shows: `--since`. Result: The text `no change recorded`. Tested in [`set-reset`](../../specs/test/cli/wf/set-reset.yaml).

**The answer as JSON, for a script**

```sh
aoex cfgs list changes --output json
```

Shows: `--output json`. Tested in [`estate-records`](../../specs/test/cli/wf/estate-records.yaml).

### cfgs watch changes

**Wait for the next change of a key-value and say it**

```sh
aoex cfgs watch changes
```

Result: This waits — woken by the file system, not by polling the values — until a generation after --after (default: the one now, so the next change) and prints it; a service or a script reloads what it needs. Checked against the command's parameters.

**Answer the first change after this generation; how long to wait, in seconds**

```sh
aoex cfgs watch changes --after 0 --timeout-secs 5
```

Shows: `--after`, `--timeout-secs`. Tested in [`watch-changes`](../../specs/test/cli/wf/watch-changes.yaml).

**The answer as JSON, for a script**

```sh
aoex cfgs watch changes --timeout-secs 60 --output json
```

Shows: `--output json`. Tested in [`watch-changes`](../../specs/test/cli/wf/watch-changes.yaml).

**A call that ends with an error**

```sh
aoex cfgs watch changes --timeout-secs 1
```

Shows: a call that fails. Result: The text `no change after generation 1 within 1 s`. Tested in [`watch-changes`](../../specs/test/cli/wf/watch-changes.yaml).

### cfgs list keys

**List the keys by group with their values in force and where each comes from**

```sh
aoex cfgs list keys
```

Result: The text `demo.engine.account` and `[default]`. Tested in [`help-list-get`](../../specs/test/cli/wf/help-list-get.yaml).

**Only the keys of this family's catalogue; only one scope**

```sh
aoex cfgs list keys --catalogue-family wfen --scope estate
```

Shows: `--catalogue-family`, `--scope`. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex cfgs list keys --output json
```

Shows: `--output json`. Checked against the command's parameters.

### cfgs list versions

**The versions: every change of the audit numbered, the value before and after**

```sh
aoex cfgs list versions
```

Result: The chain is checked first: a broken chain is refused (exit 1). Tested in [`versions-rollback`](../../specs/test/cli/wf/versions-rollback.yaml).

**The answer as JSON, for a script; only the changes of this key**

```sh
aoex cfgs list versions --key demo.engine.account --output json
```

Shows: `--key`, `--output json`. Tested in [`versions-rollback`](../../specs/test/cli/wf/versions-rollback.yaml).

## Run

### cfgs force key

**FORCE a global value over every family and account**

```sh
aoex cfgs force key --key region
```

Shows: `--key`. Checked against the command's parameters.

**Every key of this group**

```sh
aoex cfgs force key --group storage
```

Shows: `--group`. Result: The text `group storage: forced`. Tested in [`force-clear`](../../specs/test/cli/wf/force-clear.yaml).

**Clear: lift the force**

```sh
aoex cfgs force key --group storage --clear true
```

Shows: `--clear true`. Checked against the command's parameters.

**A call that ends with an error**

```sh
aoex cfgs force key --key demo.engine.mode
```

Shows: a call that fails. Result: The text `not layered`. Tested in [`force-clear`](../../specs/test/cli/wf/force-clear.yaml).

### cfgs rollout key

**Roll a new value out node by node**

```sh
aoex cfgs rollout key --key region --value 30 --nodes node01,node02,node03
```

Result: A gate that fails (a warn too with --allow-warn false) puts every node done back to its override before (or none), in reverse order, and ends with exit 1 naming the node and the gate's answer; the estate value is not touched. Checked against the command's parameters.

**See what would happen, and change nothing**

```sh
aoex cfgs rollout key --key region --value 30 --nodes node01,node02,node03 --dry-run true
```

Shows: `--dry-run true`. Result: The text `for the estate`. Checked against the command's parameters.

**How long each node runs with the new value before its gate, in seconds**

```sh
aoex cfgs rollout key --key region --value 30 --nodes node01,node02,node03 --bake-secs 0
```

Shows: `--bake-secs`. Checked against the command's parameters.

**A call that ends with an error**

```sh
aoex cfgs rollout key --key rec.ruleset.evaluator --value x --nodes node01
```

Shows: a call that fails. Result: The text `may differ per node`. Tested in [`rollout-key`](../../specs/test/cli/wf/rollout-key.yaml).

## Change

### cfgs reset key

**Reset to inherited**

```sh
aoex cfgs reset key --key region
```

Shows: `--key`. Checked against the command's parameters.

**With the family whose value is removed**

```sh
aoex cfgs reset key --key demo.storage.archiver --family pkct
```

Shows: `--family`. Tested in [`set-reset`](../../specs/test/cli/wf/set-reset.yaml).

**For one node**

```sh
aoex cfgs reset key --key demo.rules.host.interval-secs --node n2
```

Shows: `--node`. Tested in [`estate-records`](../../specs/test/cli/wf/estate-records.yaml).

**Read the catalogues of a fleet of checkouts**

```sh
aoex cfgs --catalogue-root /srv/demo/fleet reset key --key ao.gate.check-bad.severity --family ao
```

Shows: `--catalogue-root`. Tested in `sdlc:gates`.

## Move data

### cfgs migrate envs

**Rename the former variables this node's environment files still hold to the names derived from the settings'**

```sh
aoex cfgs migrate envs
```

Result: The text `renamed 3 former variable(s) in 1 file(s)`. Tested in [`migrate-envs`](../../specs/test/cli/wf/migrate-envs.yaml).

**Exit 1 while a former variable remains**

```sh
aoex cfgs migrate envs --check true
```

Shows: `--check true`. Result: The text `nothing to rename`. Tested in [`migrate-envs`](../../specs/test/cli/wf/migrate-envs.yaml).

**See what would happen, and change nothing**

```sh
aoex cfgs migrate envs --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Tested in [`migrate-envs`](../../specs/test/cli/wf/migrate-envs.yaml).

### cfgs export keys

**Write the configuration as one YAML file**

```sh
aoex cfgs export keys --catalogue-family rec
```

Shows: `--catalogue-family`. Result: The text `rec.rules.host.interval-secs`. Tested in [`export-import`](../../specs/test/cli/wf/export-import.yaml).

**Take the definition from a file**

```sh
aoex cfgs export keys --file /srv/demo/keys.yaml
```

Shows: `--file`. Result: The text `exported 5 value(s) and 1 forced key(s)`. Tested in [`export-import`](../../specs/test/cli/wf/export-import.yaml).

### cfgs import keys

**Write the values of a file `export keys` wrote**

```sh
aoex cfgs import keys --file /srv/demo/keys.yaml
```

Result: The text `imported 5 value(s) and 1 force(s)`. Tested in [`export-import`](../../specs/test/cli/wf/export-import.yaml).

**See what would happen, and change nothing**

```sh
aoex cfgs import keys --file /srv/demo/keys.yaml --dry-run true
```

Shows: `--dry-run true`. Result: The text `DRY RUN — 5 value(s) and 1 force(s) would be written`. Tested in [`export-import`](../../specs/test/cli/wf/export-import.yaml).

**A call that ends with an error**

```sh
aoex cfgs import keys --file /srv/demo/bad.yaml
```

Shows: a call that fails. Result: The text `nothing written`. Tested in [`export-import`](../../specs/test/cli/wf/export-import.yaml).

### cfgs migrate units

**Convert every size value of this node to an explicit unit**

```sh
aoex cfgs migrate units
```

Result: The text `converted 5 size value(s) in 5 file(s)`. Tested in [`migrate-units`](../../specs/test/cli/wf/migrate-units.yaml).

**The ACTIVATION CHECK**

```sh
aoex cfgs migrate units --check true
```

Shows: `--check true`. Result: The text `every size value of this node carries its unit`. Tested in [`migrate-units`](../../specs/test/cli/wf/migrate-units.yaml).

**See what would happen, and change nothing**

```sh
aoex cfgs migrate units --dry-run true
```

Shows: `--dry-run true`. Result: The text `vvft.class.lab.caps cpus=8,memory=32G → cpus=8,memory=32GiB` and `libraries.yaml:4 capacity 96K → 96KiB`. Tested in [`migrate-units`](../../specs/test/cli/wf/migrate-units.yaml).

## Install

### cfgs rollback change

**Put back the values of a version**

```sh
aoex cfgs rollback change --to 2
```

Result: The text `to version 2`. Tested in [`versions-rollback`](../../specs/test/cli/wf/versions-rollback.yaml).

**See what would happen, and change nothing**

```sh
aoex cfgs rollback change --to 2 --key demo.engine.account --dry-run true
```

Shows: `--key`, `--dry-run true`. Result: The text `demo.engine.account back to anna`. Tested in [`versions-rollback`](../../specs/test/cli/wf/versions-rollback.yaml).

**A call that ends with an error**

```sh
aoex cfgs rollback change --to 999
```

Shows: a call that fails. Result: The text `the audit holds`. Tested in [`versions-rollback`](../../specs/test/cli/wf/versions-rollback.yaml).

## Settings & reference

### cfgs get key

**Show the value of one key-value in force and where it comes from**

```sh
aoex cfgs get key --key demo.engine.account
```

Result: The text `demo.engine.account = demo`. Tested in [`help-list-get`](../../specs/test/cli/wf/help-list-get.yaml).

**Only one family**

```sh
aoex cfgs get key --family pkct --key demo.storage.archiver
```

Shows: `--family`. Result: The text `= tar [forced]`. Tested in [`export-import`](../../specs/test/cli/wf/export-import.yaml).

**For one node**

```sh
aoex cfgs get key --key rec.rules.host.interval-secs --node node01
```

Shows: `--node`. Result: The text `= 60 [estate`. Tested in [`rollout-key`](../../specs/test/cli/wf/rollout-key.yaml).

### cfgs set key

**Change the value of one key where it lives**

```sh
aoex cfgs set key --key demo.engine.account --value anna
```

Result: The text `restart ao-demo.service`. Tested in [`set-reset`](../../specs/test/cli/wf/set-reset.yaml).

**For one node**

```sh
aoex cfgs set key --key demo.rules.host.interval-secs --value 10 --node n2
```

Shows: `--node`. Tested in [`estate-records`](../../specs/test/cli/wf/estate-records.yaml).

**With the family whose value is written**

```sh
aoex cfgs set key --key guip.general.colour-mode --value forest --family pkgm
```

Shows: `--family`. Checked against the command's parameters.

**See what would happen, and change nothing**

```sh
aoex cfgs set key --key demo.rules.host.interval-secs --value 90 --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Tested in [`estate-records`](../../specs/test/cli/wf/estate-records.yaml).

**A call that ends with an error**

```sh
aoex cfgs set key --key demo.engine.mode --value turbo
```

Shows: a call that fails. Result: The text `is not one of its values`. Tested in [`set-reset`](../../specs/test/cli/wf/set-reset.yaml).

## Without an example

- `delete policy`, `get policy`, `set policy`: the same in every family
