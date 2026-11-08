---
kind: reference
topic: plans
---

# CFGS plans

*What the configuration family cfgs will run, and when — as the workflow engine plans it. cfgs ships no plan: a configuration change is made when it is asked for, and a scheduled one stands in the engine's plan with every other family's ([`../../../ao-wfen/docs/md/plans.md`](../../../ao-wfen/docs/md/plans.md)).*

## The plan

```sh
aoex wfen plan --hours 24              # what runs in the next 24 hours, with its expected end
```

- GUI: Plans → Definitions (the Gantt), Plans → Schedule map, Plans → Projects, Plans → Work.

## Planning a change

- Before a change: `aoex cfgs get <family> <key>` shows the value in force, every layer, and what a reset to inherited gives.
- `aoex cfgs list --family F --for P` shows F's configuration as it holds in a run of P.
- A change that is part of a larger piece of work — a cut-over, a rollout — belongs to a project in `ao-proj` ([`../../../ao-proj/docs/md/commands.md`](../../../ao-proj/docs/md/commands.md)).
