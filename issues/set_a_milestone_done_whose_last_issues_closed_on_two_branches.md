---
priority: medium
depends_on: [keep_two_closes_of_one_milestone_from_conflicting]
why: 'Once the closes of one milestone merge with no conflict, a milestone whose last issues close in parallel never reaches done, so release never archives it; the user notices only by reading the roadmap.'
---
# Set a milestone done whose last issues closed on two branches

# Goal
`close-issue` sets a milestone `done` when the issue it closes is the last open one of its `Issues:` list (CLS-8). When
two branches each close one of the last two open issues of a milestone, each sees the other still open: neither sets
`done`, and since the loose list (RMP-9) the two closes merge with no conflict, so nothing draws the eye to it. The
milestone keeps `in issues` for good, every issue closed, and `release` never archives it. The expected outcome: once
both closes are merged, the milestone reads `done`, or a tool reports it.

# Findings
* Raised by the high review of `keep_two_closes_of_one_milestone_from_conflicting` (2026-12-06), from CLS-8: a later
  close only looks at the milestones that link the issue it closes, `--relink` sets no state, and `release` only takes
  `done` milestones. Not yet seen on a real roadmap.
* Before the loose list, the same case conflicted on the roadmap; the conflict settled by hand kept both links and
  left the state `in issues` too.

# Approach
1. `close-issue` (and `--relink`) sets `done` on every `in issues` milestone whose listed issues are all closed, not
   only those that list the closed issue.
2. Or `roadmap` (and `cardinal-ui`) marks an `in issues` milestone whose issues are all closed, and the merge skills
   (`merge-pull-request`, the "Merge back" of `issue-workflow`) propose to set it `done`.
3. Measure first: two `close-issue` runs on two branches, merged, then the state read by `roadmap`.

# Specs
* `specs/close-issue.md` (CLS-8), maybe `specs/roadmap.md`.

# Resources
* `crates/cardinal/src/tools/close_issue/milestones.rs`, `crates/cardinal/src/tools/roadmap_state.rs`.
* `issues/done/set_the_milestone_done_when_its_last_issue_closes.md`.
