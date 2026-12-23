---
kind: reference
topic: plans
translated_from: {source: md/plans.md, sha256: 655711b8908217faebd91c0a11626f3796a14cec67ddde0674ae43d03dd8ec71, lang: de}
---

# CFGS-Pläne

*Was die Konfigurationsfamilie cfgs ausführen wird und wann — so, wie die Workflow-Engine es plant. cfgs liefert keinen Plan mit: Eine Konfigurationsänderung wird vorgenommen, wenn sie angefordert wird, und eine geplante steht mit denen aller anderen Familien im Plan der Engine ([`../../../wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## Der Plan

- `aoex wfen plan`, was ein geplanter Lauf zeigt, und die Plans-Fenster: [der Plan](../../../ao/docs/md/plans.md#the-plan).

## Eine Änderung planen

- Vor einer Änderung: `aoex cfgs get key --key <key> --family <family>` zeigt den geltenden Wert, jede Ebene und was ein Zurücksetzen auf den geerbten Wert ergibt.
- `aoex cfgs list keys --family F --for P` zeigt die Konfiguration von F, wie sie in einem Lauf von P gilt.
- Eine Änderung, die Teil einer größeren Arbeit ist — einer Umstellung, eines Rollouts —, gehört zu einem Projekt in `ao-proj` ([`proj/docs/md/commands.md`](../../../../cl/proj/docs/md/commands.md)).
