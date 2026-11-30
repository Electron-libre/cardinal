---
priority: medium
depends_on: [show_the_pull_request_of_an_issue_in_the_ui]
why: 'the issue session already opens the pull request in pull-request mode; the key covers the branch it could not'
---
# Open the pull request of a ready branch from the UI

# Goal
An issue closed on its branch may have no pull request: the session stopped with no `gh` or no remote, the user
stopped it, or the project merges back locally but wants this branch reviewed on the host. The user then pushes and
opens the pull request by hand. The expected outcome: one key of `cardinal-ui` on a `merge pending` issue with no
pull request pushes its branch and opens its pull request to the trunk.

# Findings
* "Merge back" step 3 (`files/.claude/skills/issue-workflow/details.md`): in `pull-request` mode the session runs
  `git push -u <remote> <branch>`, opens the pull request titled after the issue with the summary of the deliverables
  as its body, and with no remote or no CLI of the host prints what is left to the user.
* STU-3: the UI writes no git ref and changes the project only through the starts, merges and ends it lists; a push
  writes to the remote.

# Approach
1. Choose who opens it: (a) the UI runs `git push -u` and `gh pr create` itself, the title from the issue, the body
   from the `done:` lines of `## Tracking`; (b) the UI starts a session in the worktree of the branch whose skill
   does step 3 of "Merge back" alone.
2. Refuse, saying why: not `merge pending`, a pull request already open, no remote the trunk tracks, no `gh`.
3. The key, `cardinal-ui --open-pr <stem>` (name to choose), the help line and the palette.

# Specs
* `specs/steering-ui-actions.md` or a new `specs/steering-ui-pull-request.md`; amends STU-3 and SUA-15.

# Milestone
Review and merge a pull request by the agent

# Resources
* `files/.claude/skills/issue-workflow/details.md` ("Merge back"), `specs/steering-ui.md` (STU-3)
* `crates/cardinal-ui/src/merge.rs` (an action of the UI that writes, with its refusals)

# Hints
* Never push a branch the trunk cannot fast-forward to without saying so: the rebase is the issue session's.
