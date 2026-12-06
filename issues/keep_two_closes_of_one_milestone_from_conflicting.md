---
priority: high
why: 'The cause of most of the rebases a user runs by hand when several pull requests of one milestone merge in a row; a format rule removes them on the host too, where no tool of Cardinal runs.'
---
# Keep two closes of one milestone from conflicting

# Goal
`close-issue` rewrites the link of a closed issue in the `Issues:` list of its milestone (`issues/<stem>.md` becomes
`issues/done/<stem>.md`, CLS-2). Two issues listed on neighbouring lines, closed on two branches, change two adjacent
lines: git, and the host that merges the pull requests, see a conflict, though the two changes never touch the same
line. The expected outcome: two issues of the same milestone close on two branches and both merge with no conflict, on
the host as locally.

# Findings
* A consumer project merging back by pull request, 2026-11-30 to 2026-12-06: the user asked the issue session to
  rebase its pull request 13 times; in 8 of the 12 rebases observed, `ROADMAP.md` conflicted, each side having moved one
  neighbouring link to `issues/done/`; the agent settled each by hand with a regex keeping both.
* Measured in a scratch repository: the same two changes merge cleanly when a blank line separates the list items, and
  conflict when the items are adjacent.
* The `State:` line a close sets to `done` (CLS-8) can conflict the same way, when it neighbours a changed line.

# Approach
1. A blank line between the items of an `Issues:` list: the grammar of the roadmap (RMP-1) accepts the loose list,
   `create-issue` writes an item with it, and a check (`cardinal check` or `check-issue`) or a one-shot rewrite brings
   the existing roadmaps to it; measure that the `State:` line is separated from the list too.
2. Or links that a close does not rewrite: the roadmap names the issue by a stable target (its stem, resolved by the
   tools), so the list line never changes at a close.
3. Compare both on the rendering of the roadmap on the host and on the readers of `roadmap`, `next-issue` and
   `cardinal-ui`.

# Specs
* `specs/roadmap.md` (RMP-1, RMP-2: the list read), `specs/close-issue.md` (CLS-2, CLS-8), maybe a migration of the
  seeded roadmap (ADR 0017).

# Resources
* `crates/cardinal/src/tools/close_issue/`, `crates/cardinal/src/tools/roadmap.rs`, `roadmap_state.rs`.
* `issues/done/share_one_roadmap_grammar_between_the_tools.md`.
* `.claude/skills/create-issue/SKILL.md` step 5 (the link added under a milestone).

# Hints
* The host computes the mergeability with its own merge: no `.gitattributes` merge driver runs there.
