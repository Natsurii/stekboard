# Pull request

## What changed


## Layer

- [ ] `core` (state machine, ownership, authz)
- [ ] transport (`/v1`, MCP)
- [ ] migration / RLS
- [ ] web
- [ ] infra / terraform
- [ ] docs only

## Racing behaviour

- [ ] Affected claims, leases, sweep, or outbox
- [ ] Test added that fails without this change

## Checks

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] No `core` rule re-implemented in a transport, RLS policy, or Terraform file
- [ ] New `409` code? Migration note added and `docs/conflicts.md` updated