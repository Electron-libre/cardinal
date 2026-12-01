---
priority: medium
why: 'in a terminal that is not full screen the state and the claim of an issue fall off the right border; the user has to go full screen to read the queue'
---
# Fit the issue rows of the queue to the width of the terminal

# Goal
An issue row of the queue (SUQ-3) is often 150 to 200 columns wide, and the screen cuts it at the border of the
panel: in a terminal that is not full screen the user does not see the state of an issue, what takes it nor its pull
request. The expected outcome is a queue that adapts to the width of the screen: the priority and the state always
shown, and what follows the state readable without going full screen, `--print` unchanged.

# Findings
* Reported by the user (2026-12-01): "Dans mon terminal actuel je ne vois pas la fin de la ligne", they have to go
  full screen.
* On this repository at 80 columns, every issue row is cut: the priority column starts after the widest stem
  (about 64 characters with its tree), then `claimed in <absolute worktree path>` repeats the stem in the path, and
  `merge pending (<branch>)  pr #4 open  ready to merge  tab` follows.
* `panels.rs` builds the lines once, without the width (the reader thread, also used by `--print`); `screen.rs`
  `draw_panel` renders them in a `Paragraph` with no wrap, which cuts them. The selection (STU-14), the scroll and
  the summary layout (SUQ-7, `layout`) count one row per line.
* The OSC 8 links of SUQ-9 are found by scanning the drawn buffer for `pr #<n>` (`link.rs`), so they survive a
  relayout as long as `pr #<n>` stays on one row.
* A prototype exists in `git stash` (`wip: fit the queue rows to the width of the screen (SUQ-11)`): a draft
  SUQ-11, the byte ranges of the cells of each issue row kept on `Panel`, a `fit` module applied at draw time and in
  `layout`, and tests. It was rendered against this repository at 80 columns: every state shown, claims on the row
  under the stem.

# Approach
Candidates, can be combined:
1. Fit at draw time (the prototype): when an issue row is wider than the panel, narrow the stem column (stems cut
   with `…`, the full title stays in the summary of SUQ-6), keep the priority and the state aligned, put what
   follows the state after it while it fits, else on rows under the stem that continue the tree (`│  `), broken at
   the two-space separators, a word wider than a row broken at its spaces; the selection highlights every row of
   the issue; rows that fit and `--print` unchanged.
2. Shorten the words themselves (amends STU-1): the worktree of a claim by the name of its directory, or relative
   to the parent of the main worktree, instead of its absolute path.
3. Use a Ratatui `Table` with column constraints instead of padded strings: a larger change of the panel model
   (marks, spinner, links), for less control over the continuation rows.

# Specs
* `specs/steering-ui-queue.md`: a new SUQ-11 (the fitting), SUQ-3 untouched; `specs/steering-ui.md` STU-1 if
  candidate 2 is kept.

# Milestone
A steering UI to command

# Resources
* `crates/cardinal-ui/src/panels.rs` (`queue`, `cells`), `screen.rs` (`draw_panel`, `layout`), `summary.rs`
  (`panels`), `spinner.rs`, `link.rs`, `print.rs`.
* The stash above, `git stash show -p --include-untracked`.

# Hints
* The spinner of SUQ-4 rewrites the mark in place with the same byte length: byte ranges recorded at build time
  stay valid; text rebuilt at build time for a width would not know the width.
* The worktrees panel is cut the same way; out of scope here, worth its own issue if it bothers.
* `clippy::struct_field_names` refuses a field `cells` on a struct `Cells`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
Fit the issue rows of the queue to the inner width of their panel at draw time (candidate 1, the prototype of the
stash): narrower stems, priority and state always shown, what follows on continuation rows that carry the tree on.
Out of scope: the worktrees panel, `--print`, shortening the words themselves (candidate 2), a Ratatui `Table` (3).

## Plan
1. [x] Fit the queue rows: the byte ranges of the cells of each issue row and the hang of its continuation rows kept
   on `Panel` (`panels.rs`), a `fit` module applied in `draw_panel` and `layout` (`screen.rs`), the selection on every
   row of the issue; from the prototype of the stash, rebased on HEAD; verified by the unit tests of `fit.rs`,
   `panels.rs` and `screen.rs` and a render at 80 columns against this repository; makes true SUQ-11. (autonomous)
2. [x] Move the tests of `panels.rs` to `panels/tests.rs`, no change of behaviour: deliverable 1 brings `panels.rs`
   to 892 lines, over the limit of 800, and a move counts twice, so it gets a deliverable of its own; verified by
   `just check`, `file-size` listing no file. (autonomous)
3. [x] Fix the findings of the `high` review in SUQ-11: a word broken at its spaces keeps the roles of its parts, the
   first word after the state keeps its column on the rows where it fits, a selected issue taller than the panel
   keeps its first row shown; SUQ-11 worded to match; verified by three new unit tests of `fit.rs` and
   `screen.rs`; makes true SUQ-11. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 1d5ab1dd1e5fe945bd7cc54d1b6dc269717fad7e
- Candidate 2 (shorter worktree paths in the claims) out of scope: the fitting alone shows every state at 80 columns.
- The stash `wip: fit the queue rows to the width of the screen (SUQ-11)` is dropped at the close, with the user's
  agreement.

## Summary of deliverable 1
done: the queue rows fitted to the inner width of the panel at draw time (`fit.rs`), the cells of each issue row and
the hang of its rows kept on `Panel`, `draw_panel` and `layout` drawing and counting the fitted rows, the selection
on every row of the issue; SUQ-11 under Behaviour with the happy path SUQ-H6; `docs/steering-ui.md` and
`docs/architecture.md`.

| check | result |
|---|---|
| tests | pass (`just check`) |
| lint | pass |
| specs | pass, `steering-ui-queue` back to `accepted`, SUQ-11 traced |
| docs | `docs/steering-ui.md` (Queue), `docs/architecture.md` (`fit.rs`) |
| code review | no findings |

red: SUQ-11, SUQ-H6: with the fitting off, `what_follows_the_state_goes_under_the_stem_when_it_does_not_fit` got rows
`[0..1, 1..2]` for `[0..2, 2..3]`, `a_long_stem_is_cut_so_its_priority_and_state_stay_shown` a row 89 columns wide
for 60, and `every_row_of_a_fitted_issue_is_highlighted` failed.

not verified: a live render at 80 columns in this session (no terminal emulator to capture it here); the prototype
was rendered against this repository at 80 columns before it was stashed, and the test of SUQ-H6 renders the queue
built by `panels.rs` at 60 columns.

file size: `panels.rs` reaches 892 lines; its tests move to `panels/tests.rs` in deliverable 2 (a move counts twice).

Code review: no findings.

## Summary of deliverable 2
done: the tests of `panels.rs` moved to `panels/tests.rs`, unchanged but for their indent; `panels.rs` back to 474
lines.

| check | result |
|---|---|
| tests | pass (`just check`) |
| lint | pass |
| specs | pass, citations unchanged |
| docs | n/a, no document names the tests of `panels.rs` |
| code review | no findings |

red: none (a move, no test).

Code review: no findings.

## Summary of deliverable 3
done: the fixes of the `high` review of the issue in `fit.rs` and `screen.rs`, and SUQ-11 worded to match (the
column of the first word after the state, the first row of a selected issue taller than the panel).

| check | result |
|---|---|
| tests | pass (`just check`) |
| lint | pass |
| specs | pass, `steering-ui-queue` `accepted` |
| docs | n/a, `docs/steering-ui.md` already says it at its level |
| code review | `high` on the issue: 7 findings, below; `low` on this deliverable: no findings |

red: SUQ-11: `a_word_broken_at_its_spaces_keeps_its_role` found no `muted` word for `sessionended`,
`what_follows_the_state_keeps_its_column_on_the_rows_that_fit` found `tab` at columns 18 and 20, and
`a_selected_issue_taller_than_the_panel_keeps_its_first_row_shown` did not show `a  high  ready`.

Code review (`high`, whole issue): 7 findings.
- fixed: a mark across the parts of a broken word was dropped (`session ended`, `merge pending` lost their role).
- fixed: a selected issue taller than the panel showed its last row only.
- fixed: what follows the state lost its column on the rows that fit once another row did not.
- not filed: `pr #<n>` broken across rows loses its OSC 8 link; it takes a room under the stem narrower than
  `pr #<n> open` (about 12 columns), no real terminal is that narrow.
- not filed: `fit` runs several times per frame and clones the panel; no cost measured.
- not filed: `cut` to 0 columns writes `…`, a mark across the cut of a stem is dropped; the stem keeps half the
  inner width, and the only mark of a stem (the spinner) is before it.
- not filed: two spaces inside a worktree path or a branch split it as a word; no such path seen.

The issue is done: SUQ-11 holds on the screen, `--print` unchanged.
