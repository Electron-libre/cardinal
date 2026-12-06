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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-06

## Understanding
Approach 1: a blank line between the items of an `Issues:` list (measured: two neighbouring closes then merge clean,
the `State:` line too, the `- Issues:` line separating it). The readers today stop at the first blank line, so they
learn the loose list first (RMP-9), then the writers produce it. Out of scope: two branches appending to the same list
(same insertion point, conflicts whatever the format).

## Plan
1. [ ] Read a loose `Issues:` list: `Milestone::issues` of `roadmap.rs` runs past blank lines up to the first
   non-indented line, so `roadmap`, `close-issue` and `delivered-quality` read it; verified by `roadmap --json` and
   `close-issue` binary tests on a loose list; makes true RMP-9, CLS-8 (loose scenario).
2. [x] Write loose lists: `create-issue` step 5 adds the link after a blank line and loosens a tight list it edits,
   the seeded `ROADMAP.md` template and this repository's `ROADMAP.md` loosened, `FORMAT` raised to 12 so that an
   older `cardinal` (which would read the first item only, and could set a milestone `done` early) refuses the
   new files; verified by `just check` (format tests) and `cardinal run roadmap` unchanged counts before/after. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 50b2dc8186f17490973b54dd29d9b167e3559446
- Means: a blank line between the items (approach 1), not stable targets.
- Existing roadmaps: `create-issue` loosens the list it edits; no check or rewrite command.
- Format: raised to 12.

## Deliverable 1
done: `Milestone::issues` reads a loose `Issues:` list up to its first non-blank line not indented (RMP-9), for
`roadmap`, `close-issue` and `delivered-quality`; `docs/usage.md` says so.

| check | result |
|---|---|
| tests | `roadmap`, `close_issue` pass |
| lint | project-check |
| specs | RMP-9 added, CLS-8 amended, both `accepted` |
| docs | `docs/usage.md` |
| code review | low |

red: RMP-9, CLS-8: `roadmap --json` listed `["a"]` instead of `["a", "c", "b"]`; `close-issue` set the milestone
`done` at the first close of a loose list.

## Deliverable 2
done: `create-issue` step 5 writes the new link after a blank line and loosens a list it edits; the seeded and this
repository's `ROADMAP.md` loose; format raised to 12; `docs/usage.md` says why.

| check | result |
|---|---|
| tests | `just check` |
| lint | project-check |
| specs | n/a: RMP-9 traced in deliverable 1 |
| docs | `docs/usage.md`, roadmap preambles |
| code review | low |

red: none (no new behaviour test: the format tests follow `FORMAT`; `roadmap` prints the same counts before and
after the loosening of `ROADMAP.md`).

Code review: no findings

Not verified: a branch open on the trunk that edits `ROADMAP.md` conflicts once with this loosening.
No migration: the seeded template line is in a comment, and an edited roadmap is loosened by `create-issue`.
Decision: the test of the migration of the format 11 pinned the source at exactly 11; it now asserts 11 or later.

## Review of the issue (high) (autonomous)
done: RMP-9 moved after RMP-8 in `specs/roadmap.md` (order only).

| check | result |
|---|---|
| tests | `just check` |
| specs | `check-specs` passes |
| code review | low |

red: none (spec order).

Code review (high): 5 findings
- Two branches closing the last two open issues of a milestone both merge clean, and neither sets it `done`: not
  fixed, outside the requirements of the issue (the hand-settled conflict did not set it either); not filed: no real
  case seen yet, a decision of the user.
- A list that ends the file still conflicts when its last item closes on one branch and an item is appended on
  another (measured): not fixed, rare, and a trailing blank line at the end of a file is stripped by editors.
- An indented paragraph after a blank line under the list counts as part of it: not fixed, as RMP-9 states
  (CommonMark reads it inside the `Issues:` item too).
- No `migrations/12.toml`: not fixed, no seeded text is replaced (the new template lines are in a comment and a
  sentence was added); recorded in deliverable 2.
- RMP-9 out of order in the spec: fixed.

Code review (low): no findings
