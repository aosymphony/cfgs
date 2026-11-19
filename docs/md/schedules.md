---
kind: reference
topic: schedules
---

# CFGS schedules

*When the configuration family cfgs's commands run. cfgs ships no schedule and nothing in it runs on its own: a key-value is changed when a person changes it. The workflow engine's schedules, calendars and triggers can still run a cfgs card at a set time ([`../../../wfen/docs/md/schedules.md`](../../../wfen/docs/md/schedules.md)).*

## Scheduling a change

A key-value changed at a set time — a mode for the night, a switch for a blackout — is cfgs's `set kv` card stored on the engine with a schedule and its values:

```sh
# from a cfgs checkout: the card, its values, its schedule
aoex wfen workflow store specs/run/wf/atomic/set.kv.yaml --name night-colour \
  --schedule 'daily 22:00' -p KEY=fgui.general.colour-mode -p VALUE=slate
aoex wfen night-colour        # run it by hand
```

- The call must carry every value it needs (`KEY`, `VALUE`): nobody answers at the scheduled time.
- A parameter policy cannot hold them: `set kv`'s key and value are positional and are never stored in a policy ([`policies.md`](policies.md)).
- cfgs installs no cards on a host (its install steps are `bin man docs`): the card is stored from a checkout.
- `aoex cfgs` has no `--save-command` or `--schedule` of its own: it does not go through the shared router.
- A change that needs a service restart is not completed by cfgs: it names the unit, and the restart is a step of its own.

## The key-values about schedules

- The key-values of other families' runs and scheduling are in the group **runs** (`aoex cfgs list kvs --group runs`).
- The engine's own key-values are wfen's: `aoex cfgs help wfen`.

## In the GUI

- Schedules → Time → Schedule list, Calendars, Events → Triggers: the engine's objects.
- Plans → Schedule map: which command runs on which schedule.
