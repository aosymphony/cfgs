---
kind: reference
topic: results
---

# CFGS results

*What a run of the configuration family cfgs leaves behind for a person, in the three classes of results: outputs, statuses and events. cfgs declares no results of its own: it has no `specs/run/results.yaml`, and its cards carry no `results:`; what its commands leave is listed here.*

## Outputs

| Command | Result | Where |
|---|---|---|
| `help`, `list keys`, `get key` | **the explanation, the list, the value** with its source — printed (`--output json` for `list keys` and `get key`) | stdout |
| `set key`, `reset key` | **the changed value** in its store | the key-value's store ([`configuration.md`](configuration.md) §3) |
| `force key` | **the force** (or, with `--clear true`, its removal) | family ao's layer, `$AO_DATA/ao/cfgs/layer.json` |
| `set policy` | **the policy's next version** | `$AO_DATA/cfgs/policies/` |

- A changed value is not a recorded output: the store holds it; `aoex cfgs get key` shows it with its source.

## Statuses

- A change: exit 0 when it was made everywhere it was asked for, 1 otherwise, with `aoex cfgs: <reason>`.
- A refused value names the key-value and what it may be.
- A key-value that counts only after a restart names the unit (`restart ao-wfen.service`).
- A catalogue that fails its check is named on stderr and left out; the others stand.

## Events

- Every run's messages (Results → Messages), each with its message id `CFGS<NNNN><I|W|E>` (catalogue `specs/msgs/messages.yaml`): the policy command (CFGS8001E–8004E) and the dry run (CFGS8120I–8122E).
