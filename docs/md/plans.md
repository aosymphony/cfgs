---
kind: reference
topic: plans
---

# CFGS plans

*What the configuration family cfgs will run, and when — as the workflow engine plans it. cfgs ships no plan: a configuration change is made when it is asked for, and a scheduled one stands in the engine's plan with every other family's ([`../../../wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## The plan

- `aoex wfen plan`, what a planned run shows and the Plans windows: [the plan](../../../ao/docs/md/plans.md#the-plan).

## Planning a change

- Before a change: `aoex cfgs get key --key <key> --family <family>` shows the value in force, every layer, and what a reset to inherited gives.
- `aoex cfgs list keys --family F --for P` shows F's configuration as it holds in a run of P.
- A change that is part of a larger piece of work — a cut-over, a rollout — belongs to a project in `ao-proj` ([`../../../proj/docs/md/commands.md`](../../../proj/docs/md/commands.md)).
