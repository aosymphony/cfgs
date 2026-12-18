---
kind: reference
topic: policies
---

# CFGS policies

*The stored, named parameters of the configuration family cfgs's commands. They are the fleet policy (ao-clap `policy-lib`), the same model, store and precedence as in [every family](../../../ao/docs/md/policies.md#parameter-policies-in-every-family); cfgs has no entry policies. A key-value is not a policy: key-values are what cfgs changes ([`configuration.md`](configuration.md)).*

## Parameter policies

- The commands a policy may be set for, by their path: `list keys`, `list changes`, `get key`, `set key`, `reset key`, `force key`.
- `list keys`' `--scope` is never stored in a policy: it clashes with the policy's own scope.

```sh
# list pkmg's configuration, storage group, as JSON — under a name
aoex cfgs set policy --command "list keys" --name pkmg-storage --family pkmg --group storage --output json
aoex cfgs list keys --policy pkmg-storage

aoex cfgs get policy --name pkmg-storage     # one, as yaml
```

- A set writes the policy's next version; every version is kept.
- Store: `$AO_DATA/cfgs/policies/`.
- The messages of the policy command: CFGS8001E (none stored), CFGS8002E (a needed parameter missing), CFGS8003W (a policy value overridden), CFGS8004E (`policy define` is gone).

## What decides a key-value's value instead

- The layers: the catalogue's default, the global value (family ao), the running product's, the family's own, the account's ([`configuration.md`](configuration.md) §7.2).
- A **force**: family ao's value held over every family and account, for one key-value or a whole group (`aoex cfgs force key`).
- Who may change which value: [`configuration.md`](configuration.md) §5.
