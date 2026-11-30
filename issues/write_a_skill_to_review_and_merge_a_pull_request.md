---
priority: high
why: 'the core of the milestone: the UI keys only start this skill, and the merge needs its confirmed step'
---
# Write a skill to review and merge a pull request

# Goal
With `merge_back = "pull-request"`, the issue session pushes the branch and opens the pull request, then the review
and the merge are left to the user on the host, outside the flow Cardinal steers. The expected outcome: a shared
skill, run in the worktree that has the branch of the pull request checked out, reviews the pull request, fixes what
the review finds in commits pushed to that branch, waits for the checks of the host, and merges the pull request
only once the user confirmed it.

# Findings
* "Merge back" of `files/.claude/skills/issue-workflow/details.md` (step 3): in `pull-request` mode the session
  pushes, opens the pull request with `gh`, reports its URL and stops; "The merge is the host's (or the user's)".
* ADR 0035: `/ship` and `/steward` of Claude Code watch a pull request but start only from a line the user types and
  are told never to merge it; the "Merge back" keeps its own push and pull request.
* `entries/.claude/settings.json` holds `ask` rules for the release only (`Bash(cardinal run release *.*)`,
  `Bash(just release *.*)`); the milestone User control showed that an `ask` rule makes Claude Code prompt the user
  whatever the model decides, auto mode included.
* `/code-review` takes a pull request number as its target.
* This repository has `merge_back = "local"`: trying the skill needs a project in `pull-request` mode with a GitHub
  remote.

# Approach
1. Write `files/.claude/skills/<name>/SKILL.md` (name to choose, e.g. `merge-pull-request`), its argument an issue
   stem or a pull request number: find the pull request of the branch (`gh pr view`), refuse a closed or merged one,
   a branch not checked out in the current worktree, uncommitted changes.
2. Review: invoke `/code-review <level> <pr>` with the Skill tool; fix the findings in commits on the branch, each
   through the review gate of the project, then `git push` (never a force push, never a rebase of the pushed branch
   unasked).
3. Wait for the checks (`gh pr checks --watch`); a failing check is fixed as a finding, or a stop.
4. Ask the user through the question tool to merge (the method: the one the repository allows, or a key of
   `.claude/cardinal.toml`), then `gh pr merge`; report the result and what is left (the trunk of the main worktree
   to bring up to date, see `bring_a_pull_request_merged_on_the_host_into_the_trunk`).
5. Add `Bash(gh pr merge *)` to `permissions.ask` of `entries/.claude/settings.json`, so the merge is confirmed in a
   prompt of Claude Code; decide whether the skill and the rule form a feature of `features.toml`.
6. Tests in `crates/cardinal/tests/skills.rs` as for the other skills; record the choice against `/ship` and
   `/steward` in ADR 0035 or a new ADR.

# Specs
* `specs/sync.md` if the fragment's `ask` list is specified there; `specs/features.md` if step 5 adds a feature.

# Milestone
Review and merge a pull request by the agent

# Resources
* `files/.claude/skills/issue-workflow/details.md` ("Merge back"), `files/.claude/skills/release/SKILL.md` (a skill
  with an `ask` rule)
* `entries/.claude/settings.json`, `features.toml`, `crates/cardinal/tests/skills.rs`
* ADR 0005, ADR 0011, ADR 0035; `issues/ask_before_the_irreversible_git_actions.md` (on hold, same mechanism)

# Hints
* The agent never creates or enters a worktree: the skill runs where the branch is checked out, or stops.
* An `allow` rule of a consumer (`Bash(gh *)`) may win over the `ask` rule: check it before relying on it.
