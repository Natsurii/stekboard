# Contributing to Stekboard

## Layering rules

The build has one owner of behaviour. Keep a change inside the layer that owns
it:

| Layer | Owns | Must not |
| --- | --- | --- |
| `crates/core` | State machine, ownership, authz | Touch HTTP or SQL |
| `crates/api`, `crates/mcp` | Parsing, translation | Hold a DB handle, re-implement a `core` rule |
| `supabase/migrations` | DDL, structural constraints | Encode authz |
| RLS policies | Row visibility | Decode business rules |
| `terraform/` | Project, db, bucket, app | Define table DDL |

If a rule would be written twice, it belongs in `core`.

## Before you open a PR

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
pnpm -C web lint && pnpm -C web test
```

State racing behaviour is proven in tests before the UI lands; a change to
claims, leases, or the sweep ships with a test that fails without it.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/):
`feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`. One layer per commit
where practical.

## Scope

Read [design_draft.md](./plan/design_draft.md) first. Non-goals are enforced: no
agent personas, no sprint entities, no realtime push, no per-project role
matrices. A PR that reintroduces one needs an explicit argument.

## Conflict vocabulary

The `409` codes are a closed, fixed list — see [conflicts.md](./conflicts.md).
Adding a code is a contract change and needs a migration note.