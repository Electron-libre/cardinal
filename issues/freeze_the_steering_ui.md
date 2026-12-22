---
priority: low
why: 'The user steers from the desktop app now; the UI costs upkeep with no visible use, but a frozen one harms nothing while it waits.'
---
# Freeze the steering UI

# Goal
`cardinal-ui` was the place the user steered from. Since 2026-12-07 the user works in the desktop app. The expected
outcome: the UI stays buildable and usable but gets no new function, this decision is written down, and no other work
is shaped by its needs.

# Findings
* `crates/cardinal-ui` holds about 21,600 lines; the `cardinal` crate about 51,300.
* On the project measured, 150 terminal sessions, mostly opened by the UI, from 2026-11-22 to 2026-12-07; none found
  after. A use of the UI that opens no session would not show.
* The desktop app has worktrees, the list of sessions, a split view, the state of the pull request and a notification
  at the end of a task.
* Two UI issues are open and on hold: `draw_the_progress_of_a_milestone_as_a_bar`, still claimed by a worktree whose
  session ended, and `draw_the_progress_of_an_issue_as_a_bar`.

# Approach
1. An ADR: the UI is frozen, what still gets fixed (a break of the build, a loss of data), and what would lift the
   freeze or lead to its removal.
2. Update the `on_hold` reason of the two issues, and ask the user about the claim and its worktree.
3. Put `A steering UI to command` on hold in the roadmap, with the agreement of the user.
4. Say in the README and `docs/steering-ui.md` that the UI is optional and frozen, and which parts only serve it
   (`session-wait`, the pool of `cardinal run worktree lend` and `release`).

# Resources
* `ROADMAP.md`, `README.md`, `docs/steering-ui.md`, `docs/architecture.md`
* `docs/adr/0030-*.md`, `docs/adr/0033-*.md`, `docs/adr/0039-*.md`, `docs/adr/0040-*.md`

# Hints
* `cardinal-state` is shared with the CLI: it is not frozen, and its changes must keep the UI building.
* No removal of code here: that would be another decision.
