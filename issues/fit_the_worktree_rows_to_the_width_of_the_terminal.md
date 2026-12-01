---
priority: low
depends_on: [fit_the_issue_rows_of_the_queue_to_the_width_of_the_terminal]
why: 'the state of a worktree falls off the right border of a terminal that is not full screen; the queue already names the claimed worktrees, so this is a comfort; reuses the fitting of the queue'
---
# Fit the worktree rows to the width of the terminal

# Goal
A row of the worktrees panel (STU-7, STU-13) reads `<absolute path>  <branch>  [merged]  <session>` and is often
wider than the terminal: the screen cuts it at the border of the panel, so in a terminal that is not full screen the
user sees the path and part of the branch but not whether the worktree is free, its session ended or it waits for
them. The expected outcome is a worktrees panel that adapts to the width of the screen, its state always readable,
`--print` unchanged.

# Findings
* Observed on this repository at 80 columns (2026-12-01), after the user reported the same problem for the queue:
  every linked worktree row is cut inside its branch; `free`, `merged`, `session <id> ended` and
  `waiting since <HH:MM>: <reason>` are never shown.
* The path of a linked worktree opened by `just open-worktree` is `<parent of main>/<project>-<branch>`, so the
  branch is written twice on the row; the session id is a 36-character UUID.
* `panels.rs` `worktree` builds one line per worktree with no width; `screen.rs` `draw_panel` cuts it. The selection
  of SUE-1 counts one row per worktree.

# Approach
Candidates, can be combined:
1. Reuse the draw-time fitting of the queue issue: record the cells of a worktree row (path, branch, merged, session,
   waiting) and, when the row does not fit, put what follows the branch on rows of their own under the path, the
   selection highlighting every row of the worktree.
2. Shorten the words (amends STU-7): the path relative to the parent of the main worktree, or its directory name;
   the branch left out when the directory name already reads `<project>-<branch>`; the session id cut to its first
   8 characters.
3. Reorder the row so the state comes first (`free`, `ended`, `waiting since …`, then the branch and the path), so
   a cut row still shows it.

# Specs
* `specs/steering-ui.md`: STU-7 and STU-13 if the words or their order change, else a new requirement next to
  SUQ-11 of `specs/steering-ui-queue.md` for the fitting.

# Milestone
A steering UI to command

# Resources
* `issues/done/fit_the_issue_rows_of_the_queue_to_the_width_of_the_terminal.md` and the module it adds.
* `crates/cardinal-ui/src/panels.rs` (`worktree`), `screen.rs` (`draw_panel`, `layout`), `limits.rs` (the limits on
  the top border of this panel, STU-37).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
Fit the worktree rows to the inner width of their panel at draw time (candidate 1), reusing the fitting of the queue:
the path cut with `…`, the branch and what follows after it while they fit, else on rows under the path.
Out of scope: shorter words (candidate 2), a reordered row (candidate 3), `--print`. SUS-9 goes in
`steering-ui-screen.md`: `steering-ui.md` would pass its `spec_max_bytes`.

## Plan
1. [x] Fit the worktree rows: the cells of each worktree row (path, then the branch and what follows it) kept on
   `Panel` by `panels.rs` `worktree`, `fit.rs` generalised so a row without priority nor state keeps no column for
   them and shares the word wrapping of the queue; `draw_panel`, `layout` and the selection unchanged (already per
   fitted row); verified by unit tests of `fit.rs` (rows, cut path, roles) and of `panels/tests.rs` (the worktrees
   panel at 80 columns: `waiting since` and `free` shown); makes true SUS-9. (autonomous)

2. [x] Fix the findings of the `high` review: the branch of a worktree row at the column after the widest path it
   fits after, so one path as wide as the panel leaves the other rows whole; the doc of `Cells`; the `--print`
   clause of SUS-H4 checked through `print.rs`; SUS-9 worded to match; verified by a new unit test of `fit.rs` and
   the test of SUS-H4; makes true SUS-9. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: c6d04257d46adec7d39d8d6a854660b5a7cbc6fe
- The branch of a worktree row that does not fit goes under the path with the rest (1 a).
- A path too long is cut at its end with `…`, as the stems of the queue (2 a).

## Summary of deliverable 1
done: the worktree rows fitted to the inner width of their panel at draw time: `worktrees_panel` (`panels.rs`) keeps
the cells of each row (path, then the branch and what follows it, hang of two spaces), `fit.rs` gives no column to a
priority or a state no row has; SUS-9 and SUS-H4 in `specs/steering-ui-screen.md`, back to `accepted`;
`docs/steering-ui.md` (The panels) and `docs/architecture.md` (`fit.rs`).

| check | result |
|---|---|
| tests | pass (`just check`) |
| lint | pass |
| specs | pass, `steering-ui-screen` `accepted`, SUS-9 and SUS-H4 traced |
| docs | `docs/steering-ui.md`, `docs/architecture.md`; `README.md` n/a (no detail of a panel) |
| code review | no findings |

red: SUS-H4, SUS-9: with no cells on the worktrees panel, `a_worktree_row_too_wide_for_the_screen_goes_under_its_path`
read the path row `/www…  bbbbbbbbbbbbbbbb`, cut inside its branch, for the path alone.

file size: `screen.rs` stays at 808 lines, over the limit before this issue and not touched by it.

Code review: no findings.

## Summary of deliverable 2
done: the fixes of the `high` review of the issue in `fit.rs` (the column of the branch, a path past it sending the
branch under), `panels.rs` (the doc of `Cells`) and `panels/tests.rs` (`--print` read through `print.rs`); SUS-9
worded to match.

| check | result |
|---|---|
| tests | pass (`just check`) |
| lint | pass |
| specs | pass, `steering-ui-screen` `accepted` |
| docs | n/a, `docs/steering-ui.md` already says it at its level |
| code review | `high` on the issue: 4 findings, below; `low` on this deliverable: no findings |

red: SUS-9: `a_path_as_wide_as_the_panel_leaves_the_short_rows_on_one_row` got the rows `[0..2, 2..4, 4..6]` for
`[0..1, 1..2, 2..4]`: the path of 79 columns sent the branch of `/home/u/Code/proj` and `/a` under their path.

Code review (`high`, whole issue): 4 findings.
- fixed: one path as wide as the panel sent the branch of every worktree under its path (this repository at 80
  columns: its path is 79 characters).
- fixed: the doc of `Panel::cells` and `Cells` named the queue alone.
- fixed: the `--print` clause of SUS-H4 was checked on the panel, not on the text `print.rs` writes.
- not filed: a wait reason holding two spaces is broken there across rows; no such reason seen (the `session-wait`
  hooks write `stop` or the question of the agent).

The issue is done: SUS-9 holds on the screen, `--print` unchanged.
