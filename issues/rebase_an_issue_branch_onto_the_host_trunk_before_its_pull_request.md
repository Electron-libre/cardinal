---
priority: medium
why: 'The user asks for it at the close in three sessions of a week; the branch is still unpushed then, so the rebase needs no confirmation.'
---
# Rebase an issue branch onto the host trunk before its pull request

# Goal
With `merge_back = "pull-request"`, "Merge back" of issue-workflow pushes the branch and opens its pull request with no
fetch nor rebase: when another pull request merged on the host meanwhile, the new one opens behind, often in conflict,
and the user must ask for the rebase. `rebase-issue` rebases onto the trunk of the main worktree, which lags the host in
this mode (the trunk moves only when the user pulls). The expected outcome: the pull request opens on the trunk of the
host as it is at the close, the trivial conflicts settled, with no request of the user.

# Findings
* A consumer project merging back by pull request, 2026-12-05: the user answered the close proposal with "rebase et
  ferme" or "rebase, puis ferme" in three sessions; in one, `rebase-issue` aborted on `ROADMAP.md` and the agent
  rebased onto the local `main` by hand.
* RBI-1 rebases onto the branch of the main worktree; RBI-4 refuses a branch whose commits a remote-tracking ref holds.

# Approach
1. `rebase-issue` learns to rebase onto the upstream of the trunk (`<remote>/<trunk>`, fetched first, bounded in time)
   when the project merges back by pull request, or on a flag.
2. "Merge back" with `"pull-request"` runs it before the first push, as `"local"` does; on a rebase,
   `project-check` and `cardinal check` run again; on a conflict it cannot settle, the agent settles it or stops as
   `"local"` does.

# Specs
* `specs/rebase-issue.md` (RBI-1, RBI-4: the target of the rebase).

# Resources
* `crates/cardinal/src/tools/rebase_issue.rs`, `files/.claude/skills/issue-workflow/details.md` ("Merge back").
* `issues/done/rebase_a_diverged_issue_branch_before_its_merge.md`.
