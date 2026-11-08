---
kind: reference
topic: policies
---

# CFGS policies

*The stored, named parameters of the configuration family cfgs's commands. They are the fleet policy (ao-clap `policy-lib`), the same model, store and precedence as [pkmg's](../../../ao-pkmg/docs/md/policies.md); cfgs has no entry policies. A setting is not a policy: settings are what cfgs changes ([`configuration.md`](configuration.md)).*

## Parameter policies

A parameter policy is one command's parameters with their values, under a name.

- A policy is keyed by command and name.
- The commands a policy may be set for: `list`, `get`, `set`, `reset`, `force`.
- `aoex cfgs policy set --help --command C` lists every parameter a policy of C may hold.
- Every command has its **default policy**, named like the command; `default` is an alias of it.
- Every call takes its command's default policy unless it names another (`--policy P`) or none (`--policy none`).
- A parameter given on the call overrides the policy's value, with a warning (CFGS8003W).
- `list`'s `--scope` is never stored in a policy: it clashes with the policy's own scope.

```sh
# list pkmg's configuration, storage group, as JSON — under a name
aoex cfgs policy set --command list --name pkmg-storage --family pkmg --group storage --json true
aoex cfgs list --policy pkmg-storage

aoex cfgs policy get                         # every stored policy
aoex cfgs policy get --name pkmg-storage     # one, as yaml
```

- A set writes the policy's next version; every version is kept.
- Store: `$AO_DATA/cfgs/policies/`.
- The messages of the policy command: CFGS8001E (none stored), CFGS8002E (a needed parameter missing), CFGS8003W (a policy value overridden), CFGS8004E (`policy define` is gone).

## What decides a setting's value instead

- The layers: the catalogue's default, the global value (family ao), the running product's, the family's own, the account's ([`configuration.md`](configuration.md) §7.2).
- A **force**: family ao's value held over every family and account, for one setting or a whole group (`aoex cfgs force`).
- Who may change which value: [`configuration.md`](configuration.md) §5.
