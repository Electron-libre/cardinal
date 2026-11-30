---
priority: high
depends_on: [write_a_skill_to_review_and_merge_a_pull_request, show_the_pull_request_of_an_issue_in_the_ui]
why: 'the start the milestone promises from the command line and a key of the UI'
---
# Review and merge a pull request from the UI

# Goal
Once the pull request of an issue is open, the user starts its review and merge by opening a terminal in the
worktree of the branch and typing the skill. The expected outcome: a key of `cardinal-ui` on a `merge pending` issue
whose pull request is open, and `cardinal-ui --review <stem>` on the command line, start in a new zellij tab, in the
worktree that has the branch checked out, an interactive `claude` whose first message runs the skill of
`write_a_skill_to_review_and_merge_a_pull_request` on that issue.

# Findings
* The UI already starts sessions in a zellij tab with a first message: an issue (SUA-1, SUA-10), the release
  (SUA-4), the priorities (SUA-16), a cut (SUA-19), the audit (SUA-23); `crates/cardinal-ui/src/skill_tab.rs`
  holds the shared part of the last four, which run in the main worktree.
* Keys taken: `s`, `f`, `e`, `c`, `p`, `a`, `v`, `n`, `i`, `m`, `r`, `q`; the command palette (SUP) lists them.
* SUM-4 ends a session that waits for the user in the worktree before a rebase; SUE-4 reads the tab of an issue
  from `list-panes`.

# Approach
1. `cardinal-ui --review <stem>`: refuse, saying why, outside zellij, an issue that is not `merge pending`, a pull
   request that is not open (the read of `show_the_pull_request_of_an_issue_in_the_ui`), no linked worktree with
   the branch checked out, a live session holding its lock; then open the tab (`--cwd <worktree> --name <name> --
   claude "/<skill> <stem>"`).
2. The key in the screen, the help line (SUA-15) and the palette; choose the key and the tab name.
3. Decide what to do with the session of the issue still in that worktree (end it as SUM-4 does, or refuse), and
   whether the end of SUE-4 also closes the review tab.

# Specs
* `specs/steering-ui-actions.md`: new requirements for the key, `--review` and the tab; amends STU-3 and SUA-15.

# Milestone
Review and merge a pull request by the agent

# Resources
* `specs/steering-ui-actions.md`, `specs/steering-ui-merge.md` (SUM-4), `specs/steering-ui-end.md` (SUE-4),
  `specs/steering-ui-palette.md`
* `crates/cardinal-ui/src/skill_tab.rs`, `crates/cardinal-ui/src/start.rs`, `crates/cardinal-ui/src/keys.rs`
* `issues/done/cut_a_milestone_into_issues_from_the_ui.md` (the last skill started from a key)

# Hints
* Unlike the skills of `skill_tab.rs`, this one runs in a linked worktree, not in the main one.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
`cardinal-ui --review <stem>` and a key `w` start `/review-pull-request <stem>` in a tab `review-<stem>` of the linked
worktree of a `merge pending` issue whose pull request is open, ending first the issue session that waits there; the
merge stays a message the user types in that tab (the skill was split in two). The specs: new `steering-ui-review.md`
(SUR), as SUA outgrows its 25,000 bytes; amends SUA-6, SUA-15, SUP-1, SUE-4, STU-3.

## Plan
1. [x] `--review <stem>` in a module `review.rs`: the refusals, the end of the waiting session (shared with SUM-4),
   the tab; verified by `tests/review.rs` with fake `gh` and `zellij`; makes true SUR-2, SUR-3, SUR-4. (autonomous)
2. [x] The key `w`, its help line and palette entry, run as a task; verified by the tests of `keys.rs`, `help.rs` and
   a `--print` of the help line; makes true SUR-1, SUA-6, SUA-15, SUP-1, STU-3. (autonomous)
3. [x] The end of SUE-4 also closes the tab `review-<stem>`; verified by `tests/end.rs`; makes true SUE-4. (autonomous)
4. [x] The fixes of the `high` review: the waiting session decided once, by the end; a worktree directory gone and a
   failing `git status` named; `--review` in the usage line; verified by `tests/review.rs`; makes true SUR-2, SUR-3. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: d5377ef131777ae2d037b545c852887fd924bc0d
- The key starts `/review-pull-request` alone; the user types `/merge-pull-request` in the same tab (1 a).
- Key `w` (2 a); tab `review-<stem>` (3 a).
- The waiting issue session is ended as SUM-4 does, else refused (4 a).
- SUE-4 closes the tab `review-<stem>` too (5 a).
- The requirements go to a new spec SUR (6 a).

## Deliverable 1: `--review <stem>`
- done: `cardinal-ui --review <stem>` (`review.rs`) refuses as SUR-2 says, ends the waiting issue session
  (`end::end_waiting`, shared with SUM-4), opens `review-<stem>` in the linked worktree (`skill_tab::open`, now taking
  any directory); docs: `docs/steering-ui.md`, `docs/architecture.md`, `README.md`, the docs map.

| check | result |
|---|---|
| tests | `tests/review.rs` 11 pass |
| lint, project check | pass |
| specs | `check-specs`: no line on the specs changed; SUR draft until SUR-1 is traced |
| docs | updated |
| code review | see below |

- red: SUR-H1, SUR-2, SUR-3, SUR-4: the 11 tests of `tests/review.rs` failed with exit `Some(2)` (the usage line:
  `--review` unknown).
- Code review: no findings.
- not verified: a real zellij and `gh` (fakes only).
- decisions needed: none.

## Deliverable 2: the key `w`
- done: `w` on a `merge pending` issue whose pull request is open (in zellij) runs the start of deliverable 1 as a
  task; `w review` on the help line after `f merge` and in the palette; `w` off an issue of the queue says `w acts on
  an issue of the queue: select one` (added to SUR-1); SUR, SUA and SUP `accepted`; docs: the keys and the merge
  back tables of `docs/steering-ui.md`.

| check | result |
|---|---|
| tests | `cardinal-ui` 131 unit pass (the `w` job test in `review.rs`, keeping `keys.rs` at 796 lines); `tests/pulls.rs` new binary test passes |
| lint, project check | pass |
| specs | `check-specs`: no line on the specs changed |
| docs | updated |
| code review | see below |

- red: SUR-1, SUA-15, SUP-1: the unit tests did not build (`Action::Review`, `Keys::review` missing); the `--print`
  test found no `w review` on the help line.
- Code review: no findings.
- not verified: the key in a real zellij session.
- decisions needed: none.

## Deliverable 3: the end closes the review tab
- done: the end of SUE-4 closes the tab (or the pane) of the issue session and that of `review-<stem>` running
  `claude "/review-pull-request <stem>"`, each named in what it did; SUE `accepted`; docs: `docs/steering-ui.md`,
  `docs/architecture.md`.

| check | result |
|---|---|
| tests | `tests/end.rs` new test passes, the others unchanged |
| lint, project check | pass |
| specs | `check-specs`: no line on the specs changed |
| docs | updated |
| code review | see below |

- red: SUE-4: the end listed the panes and closed no `review-foo` tab (no `close-tab-by-id 5` in the log).
- Code review: 1 finding. `end.rs`: a closed review tab counts as the session's pane, so a lock session that is not
  the process of that pane gets no direct `SIGHUP`: not fixed, as the lock admits one session per worktree and the
  start of the review ends the issue session first, so the pane closed is the lock's; were it another, the wait of
  10 s refuses (`session <id> still runs after 10 s`) and nothing is removed.
- not verified: a real zellij session.
- decisions needed: none.

## Deliverable 4: the fixes of the `high` review
- done: `--review` runs `git status` in the worktree (a failure is named), lets `end::end_waiting` alone decide
  whether the session only waits and refuses `session <id> works in <path>` when it did not end it, names a worktree
  directory gone (added to SUR-2); `--review <stem>` in the usage line.

| check | result |
|---|---|
| tests | `tests/review.rs` 14 pass (3 new) |
| lint, project check | pass |
| specs | `check-specs`: no line on the specs changed |
| docs | `docs/steering-ui.md` |
| code review | see below |

- red: SUR-2, SUR-3: `the skill review-pull-request is turned off` for a directory gone; exit 0 with a git that fails
  in the worktree; the usage line without `--review <stem>`.
- `high` review: 5 findings. Fixed here: the race of a session back at work between the check and the end, the
  usage line, the directory gone, the failing `git status`. Not fixed: a closed review tab counted as the signal of
  the lock's session (`end.rs`): with the race fixed, the review tab's `claude` is the lock's session; were it not,
  the end refuses after 10 s and removes nothing.
- not verified: the race itself (no deterministic test: the fix makes one place decide).
- Code review (`low`): no findings (its doubt on a dirty worktree: `end_waiting` ends no session there, the test
  of a dirty worktree passes).
- decisions needed: none.
