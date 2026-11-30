# Goldfish Annotated Review Report

**Target:** `design_draft.md` (lines 1-131, full file)
**Round:** 1 · **Reviewers run:** `design_critic`, `structural`, `zoom_out`, `codebase_details` (all completed)
**Aggregate:** 8 blockers, 13 major, 12 nits (deduplicated from 4 reports)

## Reviewer Status

| Reviewer | Status |
| --- | --- |
| `design_critic` | completed |
| `structural` | completed |
| `zoom_out` | completed |
| `codebase_details` | completed |

## Prioritized Findings & AI Suggestions

## BLOCKERS

### 1. `DANGLING_WINDOW` describes two mechanisms and names no evaluator - [design_critic] - Severity: Blocker
*   **Affected Scope:** [Lines 90-94](design_draft.md#L90-L94) (Open Questions, `DANGLING_WINDOW`), with [L22](design_draft.md#L22) and [L117](design_draft.md#L117)
*   **Discrepancy Description:** L90-91 says requeue fires when the window lapses; L92-93 says the window "clears early on the next real action by the holder" - a timer versus a derived predicate. `zoom_out` (B1) and `codebase_details` (#3) raise the same defect from the other side: whatever state goes on the card has no write rule, no owner, and no statement of which writes are legal while it is on.
*   **Rationale:** The central recovery path is unimplementable as written, and the document's own headline failure ("a dead agent pins a card", L37) is re-introduced by the ambiguity.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Valid on all three readings. Pick the derived model (no sweeper job, matches the brief's `dangling_since`). "Real action" must be the heartbeat, not any write, or freeze means nothing.
*   ***Proposed Edit:***
    *   Location: replace the whole `DANGLING_WINDOW` bullet (L90-94).
    *   Change: define `dangling` as a derived predicate - `lease_expires_at < now() < dangling_since + 2 × TTL` while status is In-Progress; `dangling_since` is stamped by the server when it first observes the lapse; only `heartbeat` and `claim` clear it, and both additionally require a fresh live lease; every other write against a dangling card fails `LEASE_EXPIRED`; on window expiry the card requeues, owner and lease are cleared and the epoch bumps.

### 2. No `## Alternatives Considered` section - [structural #1], [design_critic #4], [codebase_details #4] - Severity: Blocker
*   **Affected Scope:** [Lines 27-83](design_draft.md#L27-L83) (gap after Non-Goals, L83)
*   **Discrepancy Description:** The feature-spec standard makes the alternatives evaluation mandatory and makes a single-path spec a failing condition. The draft is single-path throughout; the problem text narrates outcomes ("not last-write-wins", "not a root secret") without the rejected options. A separate finding: the standard also forbids unattributed "rejected by <person>", and `concepts_brief.md` uses exactly that with no PR or issue link.
*   **Rationale:** A fresh engineer cannot tell which parts of the design were chosen and which were merely found first.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Valid, and the draft inherits material from a brief that already weighed eleven alternatives. Attributions get a concrete technical rationale instead of a name.
*   ***Proposed Edit:***
    *   Location: new `## Alternatives Considered` inserted after `## Non-Goals`.
    *   Change: carry the brief's rejections forward with technical rationale: lease-less ownership, sprint-as-entity, Blocked-as-status, one action-enum tool, free-string ownership, global passphrase as standing auth, GPUI, React, Terraform owning DDL.

### 3. No `## Risks & Mitigations` section - [structural #2], [design_critic #5], [codebase_details #7] - Severity: Blocker
*   **Affected Scope:** whole file; nearest anchor [L98](design_draft.md#L98)
*   **Discrepancy Description:** The standard requires failure modes, security implications and scalability limits with mitigations. Named-but-unmitigated: sweeper liveness, clock skew against a 90s TTL, network-partition lapse of a healthy agent, the stale-holder write after a 409, poll cost, single-provider dependency, token leakage, ownership-history growth.
*   **Rationale:** Risks without a register cannot be audited for completeness.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Valid; and `codebase_details` is right that the lapsed-lease path is the exact case the document opens with.
*   ***Proposed Edit:***
    *   Location: new `## Risks & Mitigations` before `## Critical User Journeys`.
    *   Change: one row per risk above, each paired with a mitigation already in the design or an explicit accepted risk.

### 4. The state machine has no edge out of In-Progress - [design_critic #2], [codebase_details #3] - Severity: Blocker
*   **Affected Scope:** [Lines 55-56](design_draft.md#L55-L56) (Goals), [L62-63](design_draft.md#L62-L63), [L117](design_draft.md#L117)
*   **Discrepancy Description:** Only Todo → In-Progress → Done → Closed is ever stated. CUJ 2 requeues In-Progress → Todo, and steal rewrites any column, but neither edge is listed. Nothing says what the post-requeue `owner_user_id` is, or how that squares with an owner-implies-lease CHECK.
*   **Rationale:** Two of the four recovery journeys depend on unowned edges.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Valid. A transition matrix with actors is the missing artifact.
*   ***Proposed Edit:***
    *   Location: new `## State Machine` subsection (or a matrix in "Proposed Architecture").
    *   Change: enumerate every legal edge with permitted actor, including requeue-on-window-expiry and steal; state that requeue nulls owner and lease and bumps the epoch.

### 5. Lease TTL is fixed by fiat with no max-step arithmetic - [design_critic #3], [zoom_out B2], [codebase_details #2] - Severity: Blocker
*   **Affected Scope:** [Lines 89-90](design_draft.md#L89-L90), [L108-109](design_draft.md#L108-L109)
*   **Discrepancy Description:** 90s TTL, heartbeats "every step", and CUJ 1 asserting the lease "never lapses" - but a build, a test suite or a long model turn exceeds 90s routinely. The brief left "TTL vs max-step-time" open; the draft closes it without the arithmetic. `zoom_out` adds that heartbeat-per-step is a whole tool, route and obligation bought for a guarantee epoch plus sweep already provide.
*   **Rationale:** The document's own happy path is unachievable for any real task.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Valid. Keeping TTL but making renewal a side effect of every mutating write (zoom_out's option b) removes heartbeat as a per-step obligation while keeping a short lease; a background renewer covers long steps.
*   ***Proposed Edit:***
    *   Location: the `Lease TTL` bullet.
    *   Change: TTL stays short and server-set; every mutating tool renews implicitly; the MCP server also renews on a background timer so a long step cannot lapse; `heartbeat` remains as the explicit renew; state that the agent never computes an expiry.

### 6. `dangling` is a second ownership dimension with no permitted-write rule - [zoom_out B1], [codebase_details #3] - Severity: Blocker
*   **Affected Scope:** [Lines 91-94](design_draft.md#L91-L94)
*   **Discrepancy Description:** Same defect as behind the "Blocked-as-status" rejection (L62), yet accepted here without the argument.
*   **Rationale:** Every read path, badge and test must enumerate the matrix.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Merged into finding 1's fix: `dangling` stays a derived display state over `status`, no second timer, with an explicit permitted-write list so it is not decoration.
*   ***Proposed Edit:*** Same edit as finding 1.

### 7. `.stek/connection` is called "the enrollment", contradicting the decided token chain - [codebase_details #1] - Severity: Blocker
*   **Affected Scope:** [Line 68](design_draft.md#L68) (Goals), [L25](design_draft.md#L25)
*   **Discrepancy Description:** The file holds a single-use enrollment token that the MCP server exchanges and hides from the model, so it is the *input* to enrollment, spent after first use. The draft reads as though the file is a durable per-directory credential - the design the brief rejected. Also unstated: per-directory vs per-agent file, and what the server does with a consumed token.
*   **Rationale:** An implementer following L68 alone builds the rejected shape.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Valid, factual drift from the inherited decision.
*   ***Proposed Edit:***
    *   Location: L68 and CLJ 1's Given.
    *   Change: state the flow file → single-use exchange → scoped bearer held out of model context → token marked consumed; a second agent from the same directory calls `register_agent`; a consumed file token yields `ENROLLMENT_CONSUMED`.

### 8. `owner_epoch` is claimed as the fence but force-steal cannot carry one - [zoom_out B3] - Severity: Blocker
*   **Affected Scope:** [Lines 66-67](design_draft.md#L66-L67), [L121-122](design_draft.md#L121-L122)
*   **Discrepancy Description:** A human steals a card they do not hold, so there is no valid epoch to send; the draft still fences steal. CUJ 3's Given also lists "a card held by an agent" and "a re-ownable card held by another agent" as separate cases when the first already covers the second - the real split (human unconditional, agent gated by `agent_can_steal`) is never drawn.
*   **Rationale:** The tiering the `REOWN`/`NOT_STEALABLE` codes depend on is invisible.
*   ***AI Suggestion:*** **PROPOSE FIX**
*   ***Justification:*** Valid. State steal as unconditional and split the Given.
*   ***Proposed Edit:*** Rewrite CUJ 3's Given into human (unconditional, no epoch) vs agent (needs `agent_can_steal`, else `NOT_STEALABLE`); add one sentence to Goals that human steal takes no epoch.

## MAJOR

### 9. `## Open Questions` is entirely decided content - [structural #3], [design_critic #7], [zoom_out M4], [codebase_details #5] - Severity: Major
*   **Affected Scope:** [Lines 85-98](design_draft.md#L85-L98)
*   **Discrepancy Description:** The heading promises unresolved items; L87 says "now decided". It holds the TTL, the window and comment-epoch semantics - the most load-bearing constants in the draft - plus the only definition of `dangling`.
*   **Rationale:** Readers navigating by heading skip the section that carries the design.
*   ***AI Suggestion:*** **PROPOSE FIX** (rename to `## Ownership Constants` or `## Settled Dials`; add one-line justification per dial; leave an empty or short `## Open Questions` only if something is genuinely open).

### 10. Absent sections the brief documents: terminal-status release, `core` layering, Blocked-as-flag - [codebase_details #4] - Severity: Major
*   **Affected Scope:** [L62-63](design_draft.md#L62-L63), [L117](design_draft.md#L117), [L22](design_draft.md#L22), [L55-56](design_draft.md#L55-L56)
*   **Discrepancy Description:** The brief's rule that Done/Closed cards are notify-only on expiry does not appear, so CUJ 2 reads as re-introducing the review flip-flop the brief fixed. Also dropped: one-owner-of-behaviour with transports holding no DB handle, Blocked-as-flag-not-status, and the single migration owner.
*   **Rationale:** Lossy inheritance presented as settled design.
*   ***AI Suggestion:*** **PROPOSE FIX** (restore all four; state plainly if any was narrowed).

### 11. Goals promise the guarantees but no schema or error surface backs them - [codebase_details #6] - Severity: Major
*   **Affected Scope:** [Lines 71-72](design_draft.md#L71-L72)
*   **Discrepancy Description:** Optimistic concurrency, append-only history and idempotency are asserted with no epoch type, bump points, history append rule, idempotency key tuple or replay semantics, and no 409 code appears anywhere in the draft.
*   **Rationale:** A client cannot tell what a conflict looks like.
*   ***AI Suggestion:*** **PROPOSE FIX** (schema direction plus a client-visible error table; a duplicate idempotency key returns the stored response).

### 12. Blocked is orthogonal but the interaction with claim and with lease expiry is undefined - [design_critic #9], [codebase_details #9] - Severity: Major
*   **Affected Scope:** [Lines 55-56](design_draft.md#L55-L56), [L59-61](design_draft.md#L59-L61)
*   **Discrepancy Description:** Nothing says claim fails on a blocked card or with what code, who may set and clear the flag, whether an owned card can be blocked, or what a blocked card does when its lease lapses.
*   **Rationale:** The one stated behavioural consequence of Blocked is missing.
*   ***AI Suggestion:*** **PROPOSE FIX** (claim on a blocked card fails `BLOCKED`; holder or human may set; holder or human may clear; flag survives status change and is preserved through dangling).

### 13. `register_agent` fan-out is unbounded and its revoke behaviour unstated - [codebase_details #8] - Severity: Major
*   **Affected Scope:** [Lines 65-68](design_draft.md#L65-L68), [L82](design_draft.md#L82)
*   **Discrepancy Description:** "Any valid token on a project is allowed" plus self-service `register_agent` plus a "capped TTL" with no value means any token mints unlimited fully-privileged siblings. Nothing says whether registration is depth-limited, whether revoking a parent cascades - which CUJ 4 depends on - or what happens to orphans.
*   **Rationale:** CUJ 4's claim is unsupported as written.
*   ***AI Suggestion:*** **PROPOSE FIX** (state the cap, depth limit, and that parent revoke cascades to children).

### 14. The outbox has no named consumer and never reaches the human - [codebase_details #10] - Severity: Major
*   **Affected Scope:** [L63](design_draft.md#L63), [L116](design_draft.md#L116), [L124-125](design_draft.md#L124-L125)
*   **Discrepancy Description:** "Is told" appears four times via the outbox and realtime is a non-goal, so a human force-stealing (CUJ 3) apparently never learns the outcome. The outbox also does double duty as an exactly-once fence and a notification channel.
*   **Rationale:** The readability goal is unmet for the human.
*   ***AI Suggestion:*** **PROPOSE FIX** (name an in-app notification list as the human surface, separately from the fence role; state notice expiry for revoked targets).

### 15. Four CUJs, none covering the conflict actually being designed - [design_critic #8], [zoom_out M2] - Severity: Major
*   **Affected Scope:** [Lines 100-131](design_draft.md#L100-L131)
*   **Discrepancy Description:** All journeys are happy-path or single-actor; the epoch 409 loser has no journey, nor do two agents claiming one card, though those are the root problems. CUJ 4 duplicates the revoke prose.
*   **Rationale:** The fence cannot be tested from this document.
*   ***AI Suggestion:*** **PROPOSE FIX** (add CUJ 5 concurrent claim → `HELD` with `current_owner_epoch`, and CUJ 6 stale write → 409 → human chooses steal or abandon; keep CUJ 4).

### 16. Project scoping is taken free but never stated at the transports - [zoom_out M5] - Severity: Major
*   **Affected Scope:** [L9-11](design_draft.md#L9-L11), [L81-82](design_draft.md#L81-L82)
*   **Discrepancy Description:** A per-directory token chain whose benefit is scoping is presented alongside scoping policy as a non-issue.
*   **Rationale:** Every tool and route otherwise carries a project argument.
*   ***AI Suggestion:*** **PROPOSE FIX** (one goal line: the project is implied by the credential, never a tool argument).

### 17. 11-tool MCP surface with no split rule - [zoom_out M1] - Severity: Major
*   **Affected Scope:** [Lines 69-71](design_draft.md#L69-L71)
*   **Discrepancy Description:** `modify_desc_card` and `add_comment_in_card` are field-specializations that each cost a route, an idempotency case and an authz rule forever.
*   **Rationale:** Eleven branches on every cross-cutting concern.
*   ***AI Suggestion:*** **PROPOSE FIX** (state the rule: ownership actions are their own tools because they move the epoch; content edits collapse into `update_card`).

### 18. `assignee_display_name` denormalization is unjustified - [zoom_out M3] - Severity: Major
*   **Affected Scope:** [L67](design_draft.md#L67), [L124](design_draft.md#L124)
*   **Discrepancy Description:** "Tagged with the new owner" appears three times; with one human, the FK already answers display. It is a third ownership representation with its own write sites.
*   **Rationale:** Unjustified duplication whose authoritative role is ambiguous.
*   ***AI Suggestion:*** **PROPOSE FIX** (state which column is authoritative for display, fence and history; justify the snapshot for post-delete history readability).

### 19. `## The Problem` is hybridized with the solution - [structural #4] - Severity: Major
*   **Affected Scope:** [Lines 44-50](design_draft.md#L44-L50)
*   **Discrepancy Description:** L44-50 narrate answers, one per numbered point, and largely duplicate Overview L16-19.
*   **Rationale:** Front-loads implementation nouns before any architecture context.
*   ***AI Suggestion:*** **PROPOSE FIX** (delete L44-50; Overview already carries it).

### 20. Goals/Non-Goals are structurally asymmetric - [structural #5] - Severity: Major
*   **Affected Scope:** [L52-72](design_draft.md#L52-L72) vs [L74-83](design_draft.md#L74-L83)
*   **Discrepancy Description:** Nine compound two-line goals against six one-line exclusions written in a different register, so "we will" cannot be paired against "we will not".
*   **Rationale:** The pairing between sprint tagging and sprint entities is the only accidental one.
*   ***AI Suggestion:*** **PROPOSE FIX** (one deliverable per bullet, one line each).

## NITS

### 21. Bold used three incompatible ways in one subtree - [structural #6], Severity: Nit - `PROPOSE FIX`: unbold L87, keep bold for labels only.

### 22. Broad dual-attribute `Status: Draft` with no successor vocabulary - [structural #8], Severity: Nit - `PROPOSE FIX`: name permitted transitions inline (`Draft → In Review → Approved`).

### 23. Overview second paragraph leaks mechanism - [zoom_out N1], Severity: Nit - `DECLINE`: the paragraph is short and the reader is served; deferring to the next round.

### 24. Lifecycle arrow written three times - [zoom_out N2], Severity: Nit - `PROPOSE FIX`: state once in Goals, refer elsewhere.

### 25. Two exclusions fused in one bullet - [zoom_out N3], Severity: Nit - `PROPOSE FIX`: split "native/GPUI client" from "membership and roles".

### 26. "No agent-side TTL math" stated as a negation - [zoom_out N4], Severity: Nit - `PROPOSE FIX`: promote to a positive sentence owned by finding 5's edit.

### 27. Heartbeat has no cadence and no `LEASE_EXPIRED` failure path - [codebase_details #11], Severity: Nit - `PROPOSE FIX`: covered by finding 5.

### 28. Overview omits the status names - [codebase_details #12], Severity: Nit - `PROPOSE FIX`: covered by finding 24.

### 29. Overview's contention premise dangles - [structural #7], Severity: Nit - `DECLINE`: adding "several" at L10 is a one-word change, not worth a decision; the next round can re-raise it.

### 30. Metadata bullets are a pseudo-table - [structural #8], Severity: Nit - `DECLINE`: superseded by finding 22's inline vocabulary fix.

### 31. Status enum never carries a dangling display value - [zoom_out B1 sub-point], Severity: Nit - `PROPOSE FIX`: fold into finding 1.