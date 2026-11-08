---
kind: reference
topic: scripts
---

# CFGS scripts

*The shell entry point of the configuration family cfgs and the shell forms of its cards. The commands themselves are in [`commands.md`](commands.md).*

## The entry point

- `scripts/aoex.sh` — the family's one shell entry point over every developer verb: `run`, `install`, `uninstall`, `verify`, `generate`, `list`, `example`, `test`.
- It delegates to the shared fleet driver in `ao-ao/scripts` ([`../../../ao-ao/docs/md/scripts.md`](../../../ao-ao/docs/md/scripts.md)); every argument passes through (`--help` for the surface).

```sh
scripts/aoex.sh cfgs install host      # install the family on this host
scripts/aoex.sh cfgs verify host       # every installed file as written
```

- The install steps are `bin man docs` (`specs/deploy/host/repo.conf`): cfgs ships the binary `aoex-cfgs`, its man pages and its documents.

## The shell forms of the cards

- `scripts/wf/atomic/<command>.sh` — one standalone shell form per atomic card of `specs/run/wf/atomic/` (8 of them): `help.sh`, `list.sh`, `get.sh`, `set.sh`, `reset.sh`, `force.sh`, `policy.set.sh`, `policy.get.sh`.
- Each runs the compiled command as plain shell, for a host without the workflow engine; the card's variables are given as environment variables.
- They are written by `ao-ao/scripts/build/gen-wf-scripts.py` from the cards and are never edited by hand; the card is the source.

## No provisioning scripts

- cfgs has no `specs/provision/`: it provisions no provider ([`providers.md`](providers.md)).
