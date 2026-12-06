# 0038. The agent merges a pull request only on a confirmed step

Status: Proposed
Date: 2026-11-30

## Context

With `merge_back = "pull-request"`, the issue session pushes the branch and opens the pull request, then stops: the
review and the merge were left to the user on the host, outside the flow Cardinal steers. ADR 0035 named `/ship` and
`/steward` of Claude Code as no duplicate of that flow: they start only from a line the user types and are told never
to merge. The release showed that an `ask` rule of the permissions makes Claude Code prompt the user whatever the
model decided, auto mode included, and that Claude Code checks the `ask` rules before the `allow` ones, so a broader
allow rule of a project (`Bash(gh *)`) does not lift it. ADR 0011 keeps the agent out of creating or entering a
worktree.

## Decision

Two managed skills, run in the worktree that has the branch of the pull request checked out, split two actions the
user starts apart:

- `review-pull-request` reviews the pull request with `/code-review`, fixes the findings in commits on the branch
  through the review gate and pushes them (never a force push).
- `merge-pull-request` merges with no review when the head of the pull request on the host is the local `HEAD`, the
  review gate is on (each of its commits passed it) and nothing conflicts. On a conflict, the agent rebases the branch onto the
  base with `rebase-issue --onto --push`, which settles the lines of a list (added on both sides, or adjacent lines
  each changed by one side), pushes with a lease on the head it read and leaves the check to the pipeline of the
  host, with no question: the lease keeps any push made since, and the merge stays confirmed. When the tool
  refuses, the agent rebases with git and reviews the result as a whole, then replaces the pushed branch with `git
  push --force-with-lease`: with no question when the request to merge or rebase was the go, git stopped on no
  conflict and the review left nothing to fix; once the user confirms it when the agent resolved a conflict or
  fixed a finding. The issue branch lives a
  short time and the base is never rewritten. Commits pushed from elsewhere are reviewed first. It then waits for the checks of the host, asks the
  user through the question tool whether to merge and with which method the repository allows, and runs `gh pr
  merge`.

The fragment's `permissions.ask` holds `Bash(gh pr merge *)`, so the merge is confirmed in a prompt of Claude Code even
when the model skipped the question. The rule matches the command as the skill spells it: a merge spelled otherwise
(`gh --repo … pr merge`, `gh api`) escapes it, as the gates catch mistakes, not bypasses (ADR 0005). The two skills are one feature of `features.toml` a project may turn off; the
ask rule stays, as the release's do.

The skills do not lean on `/ship` or `/steward`: both are told never to merge, and a skill cannot start them.

## Consequences

A merge needs no review when Cardinal already reviewed every commit and nothing conflicts. The update of a pull request branch rebased with no conflict resolved and no
finding fixed by the agent is not confirmed: only a rebase the agent settled or fixed is. The merge of a pull
request goes through two confirmations, the question (which picks the method) and the permission
prompt (which enforces it). The skills run only where the branch is checked out: they never open nor enter the
worktree. Bringing the merged trunk into the main worktree stays a separate step
(`bring_a_pull_request_merged_on_the_host_into_the_trunk`). The skills depend on `gh`: a project on another host has
no merge step until a skill for its CLI exists.
