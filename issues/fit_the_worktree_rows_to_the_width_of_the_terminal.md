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
