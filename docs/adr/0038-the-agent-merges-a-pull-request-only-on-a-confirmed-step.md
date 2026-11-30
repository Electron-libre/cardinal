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

A managed skill, `merge-pull-request`, reviews the pull request of the branch checked out in the current worktree
with `/code-review`, fixes the findings in commits on that branch through the review gate, pushes them (never a force
push nor a rebase of the pushed branch unasked), waits for the checks of the host, then asks the user through the
question tool whether to merge and with which method the repository allows, and runs `gh pr merge`. The fragment's
`permissions.ask` holds `Bash(gh pr merge *)`, so the merge is confirmed in a prompt of Claude Code even when the
model skipped the question. The skill is a feature of `features.toml` a project may turn off; the ask rule stays, as
the release's do.

The skill does not lean on `/ship` or `/steward`: both are told never to merge, and the skill cannot start them.

## Consequences

The merge of a pull request goes through two confirmations, the question (which picks the method) and the permission
prompt (which enforces it). The skill runs only where the branch is checked out: it never opens nor enters the
worktree. Bringing the merged trunk into the main worktree stays a separate step
(`bring_a_pull_request_merged_on_the_host_into_the_trunk`). The skill depends on `gh`: a project on another host has
no merge step until a skill for its CLI exists.
