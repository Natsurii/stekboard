# Fix Plan — `goldfish_review_report.md` against `design_draft.md`

Line numbers are the report's, which match the current draft (131 lines).

## Verdict on the report

Twenty of thirty-one findings are valid and should be applied. Three findings are
wrong or would damage the document. Six are duplicates of other findings. Two
DECLINEs are accepted. The report's aggregate counts are padded by re-raising
the same defect in different words, which makes the severity look higher than it
is.

## Rejected findings

### F5's specific fix — wrong

The report wants "every mutating tool renews implicitly" plus a background
renewer inside the MCP server. The diagnostic is right; the repair fights the
brief's auth model. In the brief an agent is a bearer token, not a long-lived
process, so "the MCP server renews on a timer" only holds while the MCP server
is the caller's process. A token used by a short-lived process has no timer.

Correct repair: keep a short TTL, renew on **every accepted epoch write**
(write-path renew, which is CUJ 1's "never lapses" made true without a
per-step client obligation), and add **two** strides — a server sweep from
`dangling` to requeue, and `dangling` itself — so the arithmetic works: a step
longer than `1 × TTL` freezes the card but does not lose it. A step longer than
`1 × TTL + DANGLING_WINDOW` loses it, and that bound gets written down instead of
claimed.

### F8's fix — half wrong

`owner_epoch` is a *card*-scoped fence that bumps on any owner change, not a
token the stealer must present. That is already what the draft means
(`current_owner_epoch` comes back on 409, L121-122). So "force-steal cannot
carry an epoch" is a non-problem stated as a blocker. The real defect is the
unwritten transition matrix. Keep the fix, drop the framing.

### F15's CUJ 6 — partly misplaced

CUJ 6 ends with "human chooses steal or abandon." That couples an epoch conflict
to a permission decision. The conflict is resolvable without a human: re-read,
retry. Only *steal* goes through the human. Fix the wording.

### F20 — lowest leverage blocker

Nine goals → fifteen one-line bullets inflates the document for no
implementable information. Apply it last, and only if the other edits leave the
Goals short.

## Findings the report misses

Stronger than several of the ones it ranks above them:

* **Steal is unowned for agents.** Goals allow an agent to steal a re-ownable
  card; nothing limits *which* card. F8's split is incomplete.
* **Requeue target is unconditional.** Always "requeued to Todo" loses the
  In-Progress step, and nothing says what `card_ownership_history` rows an
  abandoned episode gets. An append-only history with no aborted-episode row is
  unreadable after the fact.
* **No actor-vs-assignee split.** The report never distinguishes "actor" from
  "assignee". Without it, `NOT_OWNER`, the history rows and the snapshot column
  stay ambiguous.
* **Terminal statuses plus lease.** The brief says Done/Closed expire
  notify-only, but Done and Closed are also created unowned. Nothing says a card
  becomes terminal *by* an owner action, so the rule cannot be read. Reword as
  the lifecycle exception, not a carve-out from a universal rule.
* **Sprint tag should not survive loss of ownership.** One writer per key for
  `close_card`, or two holders collide on the same column.

## Apply

**Blockers**

* F1 + F6 + F31 — one rewrite of the dangling bullet: derived predicate,
  permits only `heartbeat`, `claim` and status write under a live lease,
  everything else `LEASE_EXPIRED`, no sweeper job inside the predicate.
* F2 — new `## Alternatives Considered` after `## Non-Goals`, carrying the
  brief's eleven rejections with technical rationale instead of "rejected by
  author".
* F3 — new `## Risks & Mitigations` before `## Critical User Journeys`, one row
  per named risk, each with a mitigation or a stated accepted risk.
* F4 — new `## State Machine` with a full edge × actor matrix, including
  requeue and steal; requeue nulls owner and lease, bumps the epoch.
* F5 — TTL bullet rewritten per the rejection above.
* F7 — `.stek/connection` restated as enrollment *input*, with
  `ENROLLMENT_CONSUMED` on reuse.
* F8 — Goals allow human steal of any card and agent steal of a re-ownable card
  only; card-level fence explained in the matrix.

**Majors**

* F9 → rename to `## Ownership Constants`, give each dial one line of
  justification, add the guard ABI, cross-reference F1.
* F10 → restore terminal-status notify-only, `core` as sole behaviour owner,
  Blocked as flag (not status), Terraform-not-DDL.
* F11 → epoch type, bump points, history append rule, idempotency tuple and
  stored-replay, `409` code table.
* F11 → actor-vs-assignee split, argument card on epoch writes.
* F11 → requeue target is prior status, not always Todo; abandoned episode gets
  an explicit history row.
* F11 → sprint tag cleared on requeue and on steal.
* F12 → blocked card refuses claim with `BLOCKED`; holder or human may set and
  clear; flag survives dangling.
* F13 → registration cap, depth limit, cascade on parent revoke, orphan
  revocation.
* F14 → in-app notification list as the human surface, separate from outbox
  fence; alarm on drops; notice expiry for revoked targets.
* F15 → CUJ 5 (concurrent claim → `HELD`) and CUJ 6 (stale write → 409 →
  re-read), decoupled from steal.
* F16 → project is implied by the credential, never a tool argument.
* F17 → 11-tool split rule.
* F18 → authority: `owner_user_id` authoritative, snapshot read-only display.
* F19 → trim `## The Problem` to what Overview does not say.
* F20 → one deliverable per goal bullet.

**Nits**

* F21, F22, F24, F25, F26 — apply as written.
* F23, F29, F30 — accepted DECLINEs, no action.

## Order

F1/F6/F31 → F5 → F7 → F8 → F4/F11 → F12 → F13 → F14 → F2/F3 → F9/F10 →
F15–F20 → nits.

## Open author decisions

* **Blocked invariant (F12).** Recommendation "holder or human may set, blocked
  refuses claim" means a human can hand a blocked card to an agent and the agent
  cannot touch it without a human intervening. Alternative: human may claim a
  blocked card. Not decided here.
* **`DANGLING_WINDOW` = `2 × TTL` (F1).** Preserved from the draft, but F5's
  arithmetic bounds a lost card at 270s. Shorten the window or state 270s as the
  accepted worst case.
* **Depth limit (F13).** A fixed depth costs the nested-subagent case. State one
  or accept depth-first unwinding.