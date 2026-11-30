# Stekboard — Agent-Drivable Task Board

* **Author:** Natsurii
* **Date:** 2026-11-30

## Overview

Stekboard is a browser-reachable task board for one human and the autonomous agents working for them across several projects. Cards move through Todo → In-Progress → Done → Closed, and a card can be flagged Blocked with a mandatory reason. Agents act through an MCP server; a human uses a small web board. The board exists so work can be created, claimed, worked, and tracked from any browser, while agents pick up and carry tasks to completion without anyone holding a stale card or two owners fighting over one.

The core is Rust behind an HTTP API on Supabase-managed Postgres, provisioned with Terraform (db, storage bucket, app). The frontend is Preact kept deliberately small. Nothing about agent personas or model routing lives in the app: an agent is a name and a token, and it only reaches a project once that project's directory has been enrolled to the project.

## Analysis

The idea survives scrutiny only after four corrections. Each came from the reviewers, and each is now in scope.

**Ownership is the whole system, and it needs a concurrency primitive and a dead-man switch.**
Three ownership modes (human force-steal, agent exclusive claim, re-ownable cards) plus "dangling ownership allowed" is unworkable without a lease: it is exclusivity with no liveness, and it turns the human into a timer. The agreed model:

- Every mutating call carries an `owner_epoch` (optimistic lock). Mismatch is a 409, not a silent overwrite.
- An agent claim sets a server-side `lease_expires_at`. A `heartbeat` tool renews it. When the lease lapses, the card moves to `dangling`, an outbox event notifies the owner, and the card is requeued to Todo. Force-steal stays, but now as the manual override of the timer, not the only recovery.
- **Terminal statuses absorb release.** A Done or Closed card that expires is notify-only; it never requeues, regardless of epoch. Otherwise a card under human review flip-flops.
- **Revoke implies immediate release.** Revoking an agent token fires the release at once instead of waiting out the TTL, so a revoked sub-agent cannot leave a live lease behind.
- The epoch is the fence everywhere: heartbeat, sweep, claim, steal, and outbox consume are all epoch-conditional writes. A zero-row result is the conflict signal. The state write and its outbox insert happen in one transaction, and the outbox is `UNIQUE(card, epoch, kind)` consumed under `FOR UPDATE SKIP LOCKED`, so a release fires exactly once.

**One owner of behaviour.** The state machine, ownership rules, and authz live only in the Rust `core` crate. RLS does row visibility only, DDL does structural value constraints only, and the HTTP and MCP transports hold no DB handle — they translate to intent verbs and call `core`. Otherwise the same rule drifts across three layers.

**Auth is a per-directory enrollment token chain, not a global shared secret.** The passphrase is a dashboard-only gate that mints enrollment tokens; it is never in a project directory and never presented per request. A human enrolls a directory once from an authenticated session. The server mints an agent subject (name, owner, `agent_can_steal`, scopes, capped TTL) plus a single-use enrollment token, hashed. Agents exchange that token for a scoped bearer; a spawned sub-agent calls `register_agent` for its own token under an `owner_parent` and a capped TTL. Revoking one token is one row.

**The board must be readable by a human when bots own most of it.** Two consequences are in scope: an ownership badge and a steal control on each card, and staleness shown as a visible age, not a hidden absence. The `dangling` badge is derived from a `dangling_since` timestamp and a short window, so it clears on the next real action or on the window lapsing — no cleanup job.

**Sprints are a tag, with no lifecycle.** You asked for timeboxing, but a sprints-as-entity model drags in a one-running constraint, start/close sweeps, and carry-over, none of which the agent consumer needs. Instead: a single indexed `sprint_tag` column, one per card, cleared by `close_card`. "Close sprint" is one statement that clears the tag on the sprint's leftovers. The column stays because it is the only filterable, migratable sprint datum; nothing enforces one running sprint.

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Create a project; create cards in the product backlog; tag a card to a sprint; move cards through Todo → In-Progress → Done → Closed with Blocked+reason.
  * Human force-steal (owner reassigned, card tagged, previous owner told); agent exclusive claim with lease; re-ownable flag set at creation and enforced on agent steal.
  * Agent access over MCP as one tool per action, with `read_card`, `modify_desc_card`, `add_comment_in_card`, claim, heartbeat, release, steal, move, close, block, and `register_agent`.
  * Per-directory enrollment via `.stek/connection` and revocable per-agent tokens.
  * Browser access from anywhere the app is deployed; multi-project; a human plus many agent accounts.
  * Optimistic concurrency, an append-only ownership history, and an idempotency key on every mutating tool.
* **Out-of-Scope Non-Goals:**
  * Agent personas, model routing, and per-user provider configuration (agents are a name and a token).
  * Sprint entities, one-running-sprint enforcement, velocity, burndown, ceremonies, and sprint carry-over.
  * Realtime push (MVP is polling with an `updated_at` cursor).
  * Native/GPUI client; per-project membership and role matrices (any valid token on a project is allowed); auto-steal by agents (a steal is explicit, always).

## Alternatives Weighed

* **GPUI as the UI** — rejected by author: GPUI is native-only and browser access is required.
* **React for the frontend** — rejected by author: the frontend must stay small; Preact.
* **Passphrase as standing auth** — rejected by author after review: it is a root secret that forks every token on rotation and lets any holder impersonate an agent. Demoted to a dashboard mint gate behind enrollment tokens.
* **Passphrase stored in the connection file** — rejected: identity must resolve from a server-issued token, not from file text.
* **Self-asserted agent identity in the file** — rejected: any process could rename itself; the token is the principal.
* **No lease, human steal as the only recovery** — rejected: a dead agent silently pins a card; the human becomes a timer.
* **Sprint as an entity with a one-running constraint** — rejected: the lifecycle, sweep, and carry-over cost is not earned by an agent consumer. Chosen: a bare tag.
* **Blocked as a status value** — rejected: it loses the underlying status and forks the state machine. Chosen: flag + reason, rendered as a derived lane.
* **One action-enum MCP tool** — rejected: per-action tools are the stable contract agent clients expect.
* **Terraform owning table DDL alongside migrations** — rejected as a first-class owner; one migration owner, Terraform references schema, does not redefine it.
* **Ownership/assignee as a free string** — rejected: `owner_user_id` FK plus an immutable `assignee_display_name` snapshot.

## Key Decisions & Staging for Next Steps

* **Schema (direction, not final):** `projects`, `cards` (status enum todo/in_progress/done/closed; `blocked`+`blocked_reason` with a paired CHECK; `owner_user_id`, `last_owner_id`, `owner_epoch`, `agent_can_steal`, `reowned`, `lease_expires_at` with owner-implies-lease CHECK; `sprint_tag`; `assignee_display_name`), `card_tags`, `card_ownership_history`, `comments`, `outbox` (`UNIQUE(card,epoch,kind)`), `enrollment_tokens` (single-use `consumed_at`, `ttl_cap`, `owner_parent_id`, `scopes`), `auth_mints` (hashed, `revoked_at`), `idempotency(actor_id, request_id, tool, hash, response)`. Token hashes argon2id.
* **Transition matrix:** Todo → In-Progress on claim; In-Progress → Done by holder; Done → Closed by human only; steal is a human override across every column. Blocked is orthogonal and blocks claim.
* **409 vocabulary (fixed):** `OWN_EPOCH`, `HELD`, `LEASE_EXPIRED`, `REOWN`, `NOT_STEALABLE`, `NOT_OWNER`, `ENROLLMENT_CONSUMED`, each with `current_owner_epoch`.
* **Connection file** `.stek/connection` (gitignored; example committed): `server_url`, `project_id`, `enrollment_token`; the MCP server resolves the token, keeps it from the model.
* **Build order:** identity spine (enrollment → token) → migration ownership + local Supabase parity → DB-enforced invariants and the epoch outbox → `/v1` API → Preact board → MCP tools wired onto the spine. Prove the auth+claim races before any board UI.
* **Open dials for `/egm-draft`:** lease TTL vs max-step-time, `DANGLING_WINDOW`, and where `comment` rows hang (card vs history).