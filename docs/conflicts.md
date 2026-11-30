# Conflict vocabulary

Every refused mutation is a `409` with a machine-readable `kind` and the card's
current `current_owner_epoch`, so a client rebases instead of guessing.

The list is **closed**. A new code is a contract change.

| Code | Meaning | Client action |
| --- | --- | --- |
| `OWN_EPOCH` | Caller's `owner_epoch` is stale | Re-read the card, retry with the new epoch |
| `HELD` | Another owner holds the card | Wait, or steal if allowed |
| `LEASE_EXPIRED` | The caller's lease already lapsed | Claim again |
| `REOWN` | Agent stole a card that is not reownable | Ask a human, or find another card |
| `NOT_STEALABLE` | Card is reownable but unreachable to this caller | Ask a human |
| `NOT_OWNER` | Caller is not the owner | Re-read, claim if free |
| `ENROLLMENT_CONSUMED` | Enrollment token already exchanged | Mint a fresh enrollment |

## Body

```json
{ "kind": "OWN_EPOCH", "current_owner_epoch": 7 }
```

`current_owner_epoch` is always present, including on refusals that are not about
epochs — retrying blind is never correct.

## Not on this list

- **`403`** — revoked token, missing scope, or wrong project. The identity is the
  problem, not a race, so retrying unchanged will not help.
- **`409` on `done`/`closed` release** — terminal statuses absorb release; an
  expiring terminal card is notify-only and never requeues.