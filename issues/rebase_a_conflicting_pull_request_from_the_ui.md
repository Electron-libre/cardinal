---
priority: medium
depends_on: [rebase_a_pushed_pull_request_branch_with_rebase_issue]
why: 'With several pull requests open, each merge on the host leaves the others in conflict and the user goes from session to session to ask for the rebase.'
---
# Rebase a conflicting pull request from the UI

# Goal
`cardinal-ui` shows the pull request of an issue as open, merged or closed with the state of its pipeline (SUQ-8,
SUQ-10), but not whether it is in conflict with its base: the user finds it on the host, then asks each issue session
to rebase. The expected outcome: the screen shows a pull request in conflict, rebases it by itself with the tool of
`rebase_a_pushed_pull_request_branch_with_rebase_issue` as it pulls a merged one by itself (SUM-8), and hands a conflict
the tool cannot settle to `/merge-pull-request <stem>` in the worktree of the issue.

# Findings
* A consumer project merging back by pull request, 2026-12-05 and 2026-12-06: the user merged on the host's web page,
  then typed "rebase" in the session of each other open pull request, one minute to twelve after the close; one pull
  request needed two rebases because a third merged in between.
* `skill:merge-pull-request` and the key `f` were never used in these sessions.

# Approach
1. Read `mergeable` with the pull request (`gh pr list --json ... mergeable`), shown as `conflicting`.
2. A conflicting pull request with no task running is rebased by the screen, at most once per head, the result on the
   status line; a refusal or a conflict left opens the merge session of SUM-7 or says what to run.
3. Measure the cost of reading `mergeable` (it reads `UNKNOWN` while the host computes it).

# Specs
* `specs/steering-ui-queue.md` (SUQ-8, SUQ-10), `specs/steering-ui-merge.md` (SUM-7, SUM-8).

# Milestone
A steering UI to command

# Resources
* `crates/cardinal-ui/`, `issues/done/show_the_pull_request_of_an_issue_in_the_ui.md`,
  `issues/done/bring_a_pull_request_merged_on_the_host_into_the_trunk.md`.
