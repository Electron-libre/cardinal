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
