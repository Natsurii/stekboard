# Stekboard

A browser-reachable task board for **one human and the autonomous agents working
on their behalf**. Cards move through `todo → in_progress → done → closed`, and a
card can be flagged **Blocked** with a mandatory reason. The human drives a small
web board from any browser; agents drive the same board over MCP, one tool per
action.

Agents are a name and a token. No personas, no model routing. An agent reaches a
project only once that project's directory has been enrolled.

**Status:** planning. The layout is stubbed; there is no working build yet.
Read [design_draft.md](./docs/plan/design_draft.md) for the design, and
[docs/plan/](./docs/plan/) for the reasoning behind it.

## How it works

Ownership is modelled explicitly rather than as a last-write-wins assignee.
Every mutation carries an `owner_epoch`; a stale one is a `409`, never a silent
overwrite. An agent claim takes a 90 s server-side lease renewed by `heartbeat`,
so a dead agent cannot pin a card — the lapse flags it `dangling`, notifies the
owner, and requeues it. Access is a per-directory enrollment token, one revocable
row each, so no global passphrase is ever presented per request.

`done` and `closed` absorb release: an expiring terminal card is notify-only and
never requeues, so review does not flip-flop. Revoking a token releases at once
instead of waiting out the TTL.

```text
 browser (Preact)              agent (MCP client)
        │                              │
        ▼                              ▼
   HTTP /v1 API   ─────────────►   MCP tool layer      ← transports: no DB handle
        │                              │
        └──────────►  core (Rust)  ◄───┘                 ← the only owner of behaviour
                          │
                          ▼
              Postgres (Supabase)                       ← RLS = row visibility
                                                           DDL = value constraints
```

`core` holds the state machine, ownership rules, and authz. Transports translate
requests into intent verbs and call `core`; they never touch the database. RLS
does row visibility only, and the schema does structural constraints only —
otherwise the same rule drifts across three layers.

## Build order

1. **Identity spine** — enrollment → token chain.
2. **Migration ownership** + local Supabase parity.
3. **DB-enforced invariants** and the epoch outbox.
4. **`/v1` API.**
5. **Preact board.**
6. **MCP tools**, wired onto the spine.

The auth and claim races are proven in `cargo test` before any board UI exists.

## Layout

| Path | Role | State |
| --- | --- | --- |
| `crates/core` | State machine, ownership, authz. The only owner of behaviour. | stub |
| `crates/api` | `/v1` transport. | stub |
| `crates/mcp` | MCP tool layer, one tool per action. | stub |
| `web/` | Preact board. | stub |
| `supabase/migrations` | The single owner of DDL. | empty |
| `terraform/` | Supabase project, db, bucket, app. References schema, never redefines it. | empty |
| `docs/` | Connection file, conflict vocabulary, contributing, UI guidelines. | populated |
| `docs/plan/` | Brief, design, review report, fix plan. | populated |

## Getting started

```bash
git clone <repo> stekboard && cd stekboard
cp .env.example .env                                  # fill SUPABASE_URL, DATABASE_URL, DASHBOARD_PASSPHRASE
cp .stek/connection.example .stek/connection          # gitignored; enroll to fill it
supabase start                                        # local Postgres + storage parity
```

Then:

```bash
cargo test                                            # workspace builds green
cargo run -p stekboard-api                           # http://localhost:8080/v1
pnpm -C web install && pnpm -C web dev
```

## Contributing

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
pnpm -C web lint && pnpm -C web test
```

Keep a change inside its layer: a rule that belongs to `core` does not get
re-implemented in a transport, RLS policy, or Terraform file. See
[docs/CONTRIBUTING.md](./docs/CONTRIBUTING.md) and the closed `409` vocabulary in
[docs/conflicts.md](./docs/conflicts.md).

## License

Apache-2.0 — see [LICENSE](./LICENSE).