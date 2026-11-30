# Stekboard — Agent-Drivable Task Board

*   **Author:** Natsurii
*   **Status:** Draft (Draft → In Review → Approved)
*   **Date:** 2026-11-30

--------------------------------------------------------------------------------

## Overview

Stekboard is a browser-reachable task board for one human and the autonomous
agents working on their behalf across several projects. Cards move through a
fixed lifecycle, and both a human and agents drive the same board: the human
through a small web UI from any browser, agents through an MCP server.

The board exists so work can be created, claimed, worked, and tracked without a
single owner holding a stale card, and without two agents fighting over one
card. Ownership is the heart of the system, so it is modelled explicitly: a
server-side lease, an optimistic-lock epoch on every mutation, and a
dead-man switch that recovers a card from an agent that stopped working.

The core is Rust behind an HTTP API on Supabase-managed Postgres, provisioned
with Terraform. The frontend is deliberately small Preact. No agent persona or
model routing lives in the app; an agent is a name and a token, and it reaches
a project only after that project's directory is enrolled.

Two clocks govern recovery. A short lease freezes a card when its holder stops
making accepted writes; a longer window then requeues it. Because the freeze
precedes the requeue, an agent whose step outruns one lease still has a full
window to resume, and a card is lost at `TTL + DANGLING_WINDOW`, never at `TTL`.

--------------------------------------------------------------------------------

## The Problem

One human runs several projects and hands work to autonomous agents.

1. **Two owners on one card.** A blind write clobbers someone's work.
2. **A dead agent pins a card.** Exclusivity alone has no liveness.
3. **A global shared secret.** A single passphrase is a root secret.
4. **A board no human can read.** Ownership and staleness hide behind absence.

--------------------------------------------------------------------------------

## Goals

*   Create a project, add cards to its backlog, and tag a card to a sprint.
*   Move a card Todo → In-Progress → Done → Closed; Done → Closed is human-only.
*   Flag a card Blocked with a mandatory reason, as a flag over its status.
*   Let a human force-steal **any** card, presenting no epoch.
*   Let an agent steal only a card carrying `agent_can_steal`.
*   Let an agent claim a card exclusively under a server lease.
*   Renew that lease on every accepted write by the holder, and explicitly via
  `heartbeat`.
*   Release a card; an agent release requires the matched epoch.
*   Freeze a card whose lease lapses as `dangling`, and requeue it after the
  window to the status it held before the claim.
*   Give agents an MCP surface, one tool per ownership action plus a shared
  `update_card` for content.
*   Enroll a directory once via `.stek/connection`, then issue revocable
  per-agent tokens, including capped-depth sub-agents under a parent.
*   Reach the board from any browser, across projects, one human, many agents.
*   Guarantee optimistic concurrency, append-only ownership history, and an
  idempotency key on every mutating tool.
*   Derive the project from the credential, never from a tool argument.

## Non-Goals

*   Agent personas, model routing, and per-user provider configuration.
*   Sprint entities, one-running-sprint enforcement, velocity, burndown,
  ceremonies, and carry-over. A sprint is a tag with no lifecycle.
*   Realtime push. The MVP is polling with an `updated_at` cursor.
*   A native client.
*   GPUI.
*   Per-project membership and role matrices. Any valid token on a project is
  allowed.
*   Auto-steal by agents. A steal is always explicit.

--------------------------------------------------------------------------------

## Alternatives Considered

Each rejected option is recorded with the technical reason, not the author.

*   **GPUI** — native only; browser access is required.
*   **React** — the frontend must stay small; Preact costs a tenth of it.
*   **Passphrase as standing auth** — it is a root secret that forks every token
  on rotation and lets any holder impersonate any agent. Demoted to a
  dashboard-only mint gate.
*   **Passphrase in the connection file** — identity must resolve from a
  server-issued token, not from file text.
*   **Self-asserted identity in the connection file** — any process could rename
  itself; the token is the principal.
*   **No lease, human steal as the only recovery** — a dead agent silently pins
  a card and the human becomes a timer.
*   **Lease-less ownership with a sweeper job alone** — a sweeper cannot tell a
  slow step from a dead agent; the holder-writing a lease can.
*   **Sprint as an entity** — the one-running constraint, sweep and carry-over
  cost is not earned by an agent consumer.
*   **Blocked as a status value** — it loses the underlying status and forks the
  state machine.
*   **One action-enum MCP tool** — per-action tools are the stable contract
  agent clients expect.
*   **Terraform owning table DDL** — two owners drift; one migration owner,
  Terraform references schema.
*   **Ownership as a free string** — no FK, no fence; `owner_user_id` plus an
  immutable display snapshot.

## Risks & Mitigations

| Risk | Mitigation or accepted risk |
| --- | --- |
| A step legitimately outruns `TTL` | Freeze precedes requeue; the card is only lost at `TTL + DANGLING_WINDOW`. Accepted bound, stated not implied. |
| Clock skew against a short TTL | All expiry is computed server-side from `now()`; the agent never computes an expiry and sends none. |
| The holder is on a network partition | Same path as a slow step. On reconnect its write returns `LEASE_EXPIRED` and it re-reads. |
| A stale holder writes after `HELD` | The epoch is on every write; the write fails `OWN_EPOCH` instead of clobbering. |
| A read-time requeue races a `heartbeat` | The requeue is a conditional write on the same epoch and lease; a `heartbeat` that lands first wins and the requeue is a zero-row no-op. |
| Polling cost | `updated_at` cursor, single composite index, bounded page size. Accepted for the MVP. |
| One provider (Supabase) | Postgres DDL here is plain; RLS is row visibility only, so a move re-hosts `core` unchanged. |
| Token leakage | Single-use enrollment token, short TTL, revocable in one row, argon2id hashes. |
| Ownership history growth | Append-only, never scanned for display; read per card, paginated. |

## State Machine

`status` ∈ {`todo`, `in_progress`, `done`, `closed`}. `blocked` is a flag, never
a value. Every edge below is the complete legal set; anything else is
`INVALID_TRANSITION`.

| From | To | Actor | Conditions |
| --- | --- | --- | --- |
| `todo` | `in_progress` | agent | claims, live lease, not `blocked`, `HELD` if owned |
| `todo` | `in_progress` | human | claims, unconditional, no lease taken |
| `in_progress` | `in_progress` | human | claims a `blocked` card the holder set, without stealing |
| `in_progress` | `done` | holder | matched epoch, live lease, else `NOT_OWNER` |
| `done` | `closed` | human | the only closing actor |
| any | prior status | server | lease lapsed past `DANGLING_WINDOW`; owner and lease nulled; skipped for terminal `done`/`closed` |
| any | same | human | force-steal; owner replaced, epoch bumped |
| any | same | agent | steal; only if `agent_can_steal`, else `REOWN` |

`blocked` may be set or cleared by the holder or a human, survives status
change and dangling, and blocks agent claim only — a human may always claim a
blocked card, otherwise the flag is a dead end on a one-human board.

Done and Closed are the **terminal exception**. They are normally reached by an
owner action and released at once, so a lapse there is notify-only: the card is
never requeued and the epoch does not bump.

--------------------------------------------------------------------------------

## Ownership Constants

Each dial carries its reason, so it is not re-litigated blind.

*   **Lease TTL — 300s**, server-set. Long enough that ordinary steps (a build,
    a test run, a model turn) fit inside one lease; short enough that a dead
    agent surfaces inside a coffee break.
*   **`DANGLING_WINDOW` — 2 × TTL = 600s.** A frozen card is not yet lost; the
    holder gets one full window to resume with a `heartbeat`. Worst case to
    recovery is 900s.
*   **Renewal is a side effect of every accepted write by the holder**, so a
    working agent never owes a per-step call. `heartbeat` exists for a step that
    writes nothing.
*   **`dangling` is derived**, holding no clock of its own: true when
    `lease_expires_at < now() < dangling_since + DANGLING_WINDOW` on an owned
    In-Progress card. `dangling_since` is stamped by the server on the first
    write or read that observes the lapse.
*   **Requeue fires on read, not on a timer.** Any read of a card past its
    window requeues it in the same transaction, so there is no job to keep
    alive. A board left completely unread holds cards frozen, visibly, which is
    the correct state — nothing is lost and nothing is wrongly owned. A
    conditional write makes a read-time requeue race a concurrent `heartbeat`
    safely: whichever commits first wins, the other is a zero-row no-op.
*   **Only `heartbeat`, `claim` and the status write may clear `dangling`**, and
    each requires a fresh live lease. Every other write on a frozen card fails
    `LEASE_EXPIRED`. The holder's lease has lapsed, so its running step still
    resolves — `heartbeat` first, then the write.
*   **Comments carry the epoch they were written under**, so a comment aligns to
    an ownership episode and a mismatch is rejected.

## Conflict and Error Surface

`owner_epoch` is a **card-scoped** fence: an integer stamped on the card that
bumps on every owner change. A writer therefore sends the epoch it last read —
including the likely-unbumped one it read a moment ago — and the server compares
against the card, not against an actor.

*   **Bumped by:** steal, requeue, revoke-release, claim.
*   **Sent on:** every card write. Claim and steal send best-effort; release
  sends the matched value.
*   **`card_ownership_history`** is append-only, and every episode closes with a
  `kind` of `released`, `stolen`, `requeued`, or `revoked`. An abandoned episode
  is a row like any other.

| Code | Meaning | Client action |
| --- | --- | --- |
| `OWN_EPOCH` | stale epoch; carries `current_owner_epoch` | re-read, retry |
| `HELD` | already owned; carries `current_owner_epoch` | wait or steal |
| `LEASE_EXPIRED` | frozen card written to without `heartbeat` | `heartbeat`, then retry |
| `NOT_OWNER` | actor is not the assignee | re-read |
| `NOT_STEALABLE` | actor lacks the right to steal this card class | human decides |
| `REOWN` | agent steal of a card not marked `agent_can_steal` | human decides or the holder releases |
| `BLOCKED` | agent claim of a blocked card | human clears the flag |
| `ENROLLMENT_CONSUMED` | token already exchanged | `register_agent` |
| `REGISTRATION_CAP` | token-count or depth cap hit | parent does the work, or human mints |
| `IDEMPOTENCY_MISMATCH` | `request_id` reused with a different body hash | mint a fresh id |
| `INVALID_TRANSITION` | edge absent from the matrix above | re-read |

Idempotency: `idempotency(actor_id, request_id, tool, hash, response)`. A replay
of the same tuple returns the stored response byte-for-byte; the same
`request_id` with a different `hash` is `IDEMPOTENCY_MISMATCH`.

`actor` and `assignee` are distinct. `actor_id` is whoever calls; the assignee is
`owner_user_id`. A human may act on any card without being the assignee — that
is what makes force-steal, claim and close work on a one-human board.

--------------------------------------------------------------------------------

## Architecture

`core` is the **sole owner of behaviour**: the state machine, ownership rules and
authz. Transports (HTTP, MCP) hold no DB handle; they translate to intent verbs
and call `core`, which returns a verdict. RLS does row visibility only. DDL does
structural value constraints only — the `status` enum, and a paired CHECK making
`blocked` imply `blocked_reason`. One migration directory owns every table;
Terraform provisions the database, bucket and app and never redefines a table.

A mutating call is one transaction: the conditional epoch write, the history
row, and the outbox insert. A zero-row write is the conflict signal. The outbox
carries `UNIQUE(card, epoch, kind)` and is consumed under
`FOR UPDATE SKIP LOCKED`, so a release fires exactly once.

The outbox is a fence, not a channel. The human sees state directly in the
board's notification list, which is the default surface for every "is told"
event; a notice for a revoked target expires after 30 days. Providers are
pluggable behind the outbox for future fan-out.

**Project scoping** is implied by the credential. `project_id` appears in no
tool signature and is resolved from the token, so a token for project A cannot
name project B.

**MCP tool surface.** Tools split on one rule: a tool that moves ownership is its
own tool, because it moves the epoch; content edits collapse into one
`update_card`. That yields `read_card`, `update_card`, `add_comment_card`,
`claim_card`, `heartbeat_card`, `release_card`, `steal_card`, `move_card`,
`close_card`, `block_card`, and `register_agent`.

**Registration** is capped at 8 live tokens per parent and 3 levels of depth;
beyond either, `REGISTRATION_CAP`. A descendant is revoked before its parent, so
the parent's cascade lands on an already-dead row. Revoking a parent revokes its
descendants. An agent revoked mid-task is released immediately, not on TTL.

**`owner_user_id` is authoritative** for ownership, the fence and history. The
`assignee_display_name` snapshot is display-only and read-only after claim; it
exists so history stays readable after a token row is deleted.

**The sprint tag** is cleared on requeue and on steal. One writer per key, so
`close_card` clearing the tag cannot collide with a card another holder holds.

--------------------------------------------------------------------------------

## Critical User Journeys

### CUJ 1: Agent claims and finishes a card

*   **Given**: An enrolled directory, a valid agent token, an unblocked card in
  Todo.
*   **When**: The agent claims, works, heartbeats when a step writes nothing,
  comments, moves to In-Progress, does the work, moves to Done, releases.
*   **Then**: Each write renews the lease, so no per-step call is owed; each
  carries the matched epoch; the history records one episode; the card ends Done
  and unowned.

### CUJ 2: Agent dies mid-task and the card recovers

*   **Given**: An agent holds an In-Progress card with a live lease.
*   **When**: The agent stops writing; the lease lapses.
*   **Then**: The card turns `dangling` with an age badge and the holder is
  notified. A `heartbeat` inside the window resumes it in place. Past the
  window it requeues to the status it held before the claim, owner and lease
  nulled, epoch bumped, history closed as `requeued`, and the sprint tag
  cleared.

### CUJ 3: Human force-steals a card

*   **Given**: A card held by anyone, re-ownable or not.
*   **When**: The human opens the card and steals.
*   **Then**: The owner is replaced, the epoch bumps, the card is tagged with the
  new owner, the history closes as `stolen`, and the previous holder's
  notification list carries it. No epoch is presented.

### CUJ 4: Revoked agent cannot leave a live lease

*   **Given**: An agent holds a card, possibly with descendants.
*   **When**: The human revokes the token.
*   **Then**: Descendants are revoked first, the release fires at once, the card
  requeues, and the history closes as `revoked`.

### CUJ 5: Two agents claim one card

*   **Given**: An agent holds a Todo card with a live lease.
*   **When**: A second agent claims it.
*   **Then**: The claim fails `HELD` with `current_owner_epoch`; the second agent
  either waits or steals if `agent_can_steal`.

### CUJ 6: Human writes against a stale epoch

*   **Given**: The UI holds a card whose epoch has since bumped.
*   **When**: The human saves an edit.
*   **Then**: The write fails `OWN_EPOCH` with `current_owner_epoch`; the UI
  re-reads and re-applies. Steal is offered separately, and only if the human
  wants the card rather than the edit.

### CUJ 7: Agent enrollment

*   **Given**: A directory holding `.stek/connection` with a freshly minted
  single-use enrollment token.
*   **When**: The MCP server exchanges it.
*   **Then**: It receives a scoped bearer held out of model context, and the file
  token is marked consumed. A second agent in that directory calls
  `register_agent`; re-exchange of the file token returns `ENROLLMENT_CONSUMED`.
  The file is enrollment *input*, never a standing credential.

### CUJ 8: Nested registration past the cap

*   **Given**: A chain already 3 deep.
*   **When**: The deepest agent calls `register_agent`.
*   **Then**: It fails `REGISTRATION_CAP`, and the parent hands its own work to
  the child instead of spawning.