---
kind: reference
topic: scripts
---

# CFGS scripts

*The shell entry point of the configuration family cfgs and the shell forms of its cards. The commands themselves are in [`commands.md`](commands.md).*

## The entry point

- `scripts/aoex.sh` delegates every command to the fleet driver: [the entry point](../../../ao/docs/md/scripts.md#the-entry-point).
- The install steps are `bin man docs` (`specs/deploy/host/repo.conf`): cfgs ships the binary `aoex-cfgs`, its man pages and its documents.

## The shell forms of the cards

- `scripts/wf/atomic/<command>.sh` — one standalone shell form per atomic card of `specs/run/wf/atomic/` (9 of them): `help.sh`, `list.keys.sh`, `list.changes.sh`, `get.key.sh`, `set.key.sh`, `reset.key.sh`, `force.key.sh`, `policy.set.sh`, `policy.get.sh`.
- Each runs the compiled command as plain shell, for a host without the workflow engine; the card's variables are given as environment variables.
- They are written by `ao/scripts/build/gen-wf-scripts.py` from the cards and are never edited by hand; the card is the source.

## No provisioning scripts

- Generators and provisioning scripts, the same in every family: [the fleet's rule](../../../ao/docs/md/scripts.md#generators-and-provisioning-scripts-in-every-family).
