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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-06

## Understanding
Two branches that each close one of the last two open issues of a milestone leave it `in issues` after the merge. Means:
approach 1 (every close and `--relink` set `done` each `in issues` milestone whose list is all closed, listed or not)
plus a warning of `release` for such a milestone, and a `--relink` in the "Merge back" after a rebase. Out: `cardinal-ui`.

## Plan
1. [x] Close a completed milestone whatever issue closes: `close-issue` and `--relink` set `done` every `in issues`
   milestone whose non-empty `Issues:` list is all closed; the commit gate replays the same set; verified by an end-to-end
   test of two branches each closing one issue, merged, then a close of an unrelated issue and `--relink`, and by the
   gate test of `review_gate_close`; makes true CLS-8, CLS-11, REV-20. (autonomous)
2. [x] Warn at release: `release` prints on stderr each `in issues` milestone whose issues are all closed, with the
   `--relink` that settles it; verified by a test of `tests/release.rs`; makes true REL-17. (autonomous)
3. [x] "Merge back" of `issue-workflow`: after `rebase-issue` rebased, run `close-issue --relink` and commit the
   milestones it set `done`; verified by `just check-cardinal` and a reread; no requirement (a skill text). (autonomous)

4. [x] Fixes of the `high` review: the gate takes each milestone state on its own, a staged close reads the closed
   issues in the index, `--relink` with no stem, the release warning on the rewritten links, once per document and
   with `--tag`, doc comments; verified by the new cases of `close_issue`, `review_gate_close`, `release_milestones`;
   makes true CLS-8, CLS-11, REV-20, REL-17. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 4bdc9327
- Milestones set `done`: every `in issues` one whose listed issues are all closed, listed by the closed issue or not (1 a).
- "Merge back" runs `close-issue --relink` after a rebase (2 a).

## Deliverable 1

done: `milestones_done` drops the closed stems: every `in issues` milestone with a non-empty list all closed is set
`done`, by a close and by `--relink`; the gate replays the same set; the measure confirmed the bug (two closes merged
keep `in issues`).

| check | result |
|---|---|
| tests | `close_issue`, `review_gate_close` pass |
| lint | clean |
| specs | CLS-8, CLS-11, REV-20 traced; `release.md` draft (REL-17, deliverable 2) |
| docs | `docs/workflow.md`, `files/cardinal/issues.just` |
| code review | see below |

red: CLS-8, CLS-11: `FAIL - only the milestones whose issues are all closed are set done, listing the closed one or not`, `FAIL - --relink sets done …`, `FAIL - the next close on the merge sets the milestone done`
Code review: no findings

not verified: none. decisions needed: none.

## Deliverable 2

done: `release` (every mode) warns on stderr of an `in issues` milestone whose issues are all closed, naming
`close-issue --relink`, with the rule of CLS-8 (`milestones_done`); the test sits in `tests/release_milestones.rs`,
`tests/release.rs` being near its 800-line limit.

| check | result |
|---|---|
| tests | `release_milestones`, `release` pass |
| lint | clean |
| specs | REL-17 traced, `release.md` accepted |
| docs | `docs/usage.md`; the release skill already shows the stderr warnings |
| code review | see below |

red: REL-17: `assertion failed: stderr(&proposed).contains(warning)`
Code review: 1 finding: a `roadmap` key the warning cannot read failed the bare proposal: now printed on stderr, the
proposal goes on (fixed).

not verified: none. decisions needed: none.

## Deliverable 3

done: "Merge back" runs `close-issue --relink` after `rebase-issue` rebased (both modes) and commits the milestones it
sets `done`; "Close" says a close also sets `done` a milestone completed by a merged branch.

| check | result |
|---|---|
| tests | none (a skill text); `just check-cardinal` passes |
| lint | n/a |
| specs | none |
| docs | `files/.claude/skills/issue-workflow/details.md` and its copy |
| code review | see below |

red: none
Code review: no findings

not verified: a real two-branch merge back driven by an agent. decisions needed: none.

## Deliverable 4

done: the 8 findings of the `high` review fixed: the gate accepts any of the milestone states put back (line by line);
a close it stages reads the closed issues in the index, as the gate (an untracked `issues/done/` file sets no
milestone `done`); `--relink` sets milestones `done` with no stem; the release warning reads the links as `--relink`
rewrites them, once per document, in every form (`--tag` included), silent on a configuration a form reports itself;
module docs updated.

| check | result |
|---|---|
| tests | `close_issue`, `review_gate_close`, `release_milestones`, `release` pass |
| lint | clean |
| specs | CLS-8, REV-20, REL-17 amended and traced |
| docs | `docs/gates.md`, doc comments |
| code review | see below |

red: CLS-8, CLS-11, REV-20, REL-17: not observed: the new cases were written with the fixes, from the failure scenarios
of the review
Code review: no findings

not verified: none. decisions needed: none.
