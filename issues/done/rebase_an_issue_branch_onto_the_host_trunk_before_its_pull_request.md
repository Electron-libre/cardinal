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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-06

## Understanding
With `merge_back = "pull-request"`, "Merge back" fetches the trunk of the host and runs `rebase-issue <stem> --onto
<remote>/<trunk>` before the first push, so the pull request opens on the host's trunk. Out of scope: the tool itself,
whose `--onto` (RBI-6, 57f3fede) already does approach 1 once the caller fetches; a branch already pushed is not rebased.

## Plan
1. [x] Merge back by pull request rebases first: `details.md` "Merge back" fetches `<remote> <trunk>` bounded in time
   (`GIT_TERMINAL_PROMPT=0 timeout 60 git fetch`), runs `rebase-issue <stem> --onto <remote>/<trunk>` when the branch
   has no upstream yet, reruns `project-check` and `cardinal check` on a rebase, stops on a refusal as `"local"` does;
   docs (`docs/workflow.md` diagram and notes, RBI intent); verified by a test of `crates/cardinal/tests/skills.rs`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: e65ccbc0a2df7e17b713577f9d39c642cbd37712
- A conflict `rebase-issue` cannot settle: stop and report, as `"local"` does.
- The fetch fails or times out: push as before, the failure reported.
- A branch already pushed: no rebase, the push updates its pull request (`merge-pull-request` rebases it if needed).

## Summary of deliverable 1
- done: "Merge back" by pull request fetches the trunk of the host within 60 s and rebases a never-pushed branch onto
  it with `rebase-issue --onto` before the first push; `docs/workflow.md` and the RBI intent say so.
- red: none (no spec id): `a fetch of the trunk bounded in time`.
- Code review: 1 finding, fixed: "no upstream" stood for "never pushed" (a push without `-u` has none); the skill
  now asks the remote (`git ls-remote --heads`).
- not verified: a real close by pull request in a consumer (the next one will show it).
2. [x] Fixes of the `high` review: the trunk of the host read from the upstream of the trunk, "never pushed" read
   from `git ls-remote --exit-code` on the full ref (exit 2 only), no `timeout` binary (absent on macOS) but a
   command timeout, every failure other than a conflict skips the rebase, the hook refused by `cardinal check`
   sent to the install of step 2, the diagram fetching on every close; the test asserts the guard and the
   refusal pushing nothing. (autonomous)

## Summary of deliverable 2
- done: the 4 important and 4 nit findings of the `high` review fixed in `details.md`, `docs/workflow.md` and the test.
- red: none (no spec id): `no git rev-parse --abbrev-ref <trunk>@{upstream}`.
- not verified: a real close by pull request in a consumer.
