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
