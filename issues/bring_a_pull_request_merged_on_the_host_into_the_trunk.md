---
priority: medium
depends_on: [show_the_pull_request_of_an_issue_in_the_ui]
why: 'after a merge on the host the queue keeps the issue merge pending until the trunk is pulled by hand'
---
# Bring a pull request merged on the host into the trunk

# Goal
Once the pull request of an issue is merged on the host, the trunk of the main worktree does not hold the close of
the issue until the user pulls it, so `next-issue` keeps the claim `merge pending` (CLM-6), the worktree is not
`merged` (STU-23) and `e` cannot end it. The expected outcome: the key `f` on a `merge pending` issue whose pull
request is merged brings the trunk of the main worktree up to date from its remote, then runs `cardinal check`, so
the claim, the worktree and its session end as after a local merge.

# Findings
* SUM-1 and SUM-2: `f` fast-forwards the trunk to the local branch (`git merge --ff-only refs/heads/<branch>`); a
  squash or rebase merge on the host leaves the local branch out of the trunk, and the trunk behind its remote.
* CLM-6 deletes the claim once the trunk holds `issues/done/<stem>.md`; STU-23 and SUE-1 read the same file.

# Approach
1. On an issue whose pull request reads `merged`: refuse as SUM-2 does (the main worktree not on the trunk, dirty,
   locked), then fetch and fast-forward the trunk from the remote it tracks (`git pull --ff-only` or `git fetch` then
   `git merge --ff-only @{upstream}`), then `cardinal check`; a trunk that cannot fast-forward (local commits) is a
   refusal.
2. The same for `cardinal-ui --merge <stem>`.
3. Check that the end of SUE-1 removes the worktree of a squash-merged branch (`worktree close` refuses a branch
   whose work is not on the trunk unless `--force`).

# Specs
* `specs/steering-ui-merge.md`: amends SUM-1 and SUM-2; `specs/steering-ui-end.md` if step 3 changes the end.

# Milestone
Review and merge a pull request by the agent

# Resources
* `specs/steering-ui-merge.md`, `specs/steering-ui-end.md`, `specs/issue-claim.md` (CLM-6)
* `crates/cardinal-ui/src/merge.rs`, `crates/cardinal-ui/src/end.rs`
* `issues/done/handle_squash_merged_issue_branches.md`, `issues/done/judge_a_merged_branch_through_one_function.md`
