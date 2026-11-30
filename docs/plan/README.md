# Plan

The planning artifacts behind Stekboard, in the order they were written. They
record the reasoning; [design_draft.md](./design_draft.md) is the one that
counts, and later documents only narrow or correct it.

| Document | Role |
| --- | --- |
| [concepts_brief.md](./concepts_brief.md) | Original brief: goals, non-goals, the problem. |
| [design_draft.md](./design_draft.md) | **The design.** Sources of truth: state machine, ownership, auth, schema. |
| [goldfish_review_report.md](./goldfish_review_report.md) | Adversarial review of the draft. Findings are numbered `F1`–`F31`. |
| [fix_plan.md](./fix_plan.md) | Disposition of each finding: applied, duplicate, or rejected, with the reason. |

## Status

Design is settled and the build order is in [../../README.md](../../README.md).
The repository is stubbed: no crate sources, no migrations, no web app yet.

When the design changes, edit `design_draft.md` in the same PR and add the
disposition to `fix_plan.md` if it comes from a review. Do not add a fifth
document for a delta.