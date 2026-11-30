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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A managed skill `merge-pull-request <stem|pr>`, run in the worktree that has the branch checked out: `/code-review` of
the pull request, fixes committed through the review gate and pushed (no force, no rebase), checks waited for, merge
confirmed by the question tool then by the `ask` rule `Bash(gh pr merge *)`. Out of scope: the UI key, bringing the
merged trunk into the main worktree, deleting the branch or the worktree.

## Plan
1. [x] Skill and ask rule: `files/.claude/skills/merge-pull-request/SKILL.md` (refusals: no or closed/merged pull
   request, branch not checked out here, uncommitted changes; review, fixes, push, checks, confirmed merge, report),
   `Bash(gh pr merge *)` in `permissions.ask` of `entries/.claude/settings.json`, the "Merge back" of
   `issue-workflow/details.md` pointing to the skill, ADR 0038; verified by `REQUIRED_PASSAGES` of
   `crates/cardinal/tests/skills.rs` and `the_repository_settings_ask_before_the_release_writes_only` (renamed) of
   `settings_entries_cli.rs`. (autonomous)
2. [x] Split review and merge: `files/.claude/skills/review-pull-request/SKILL.md` (`/code-review medium` of the
   pull request, fixes committed through the review gate and pushed) and `merge-pull-request` rewritten (no review when
   the head of the pull request on the host is the local `HEAD` and it has no conflict; else the agent resolves the
   conflicts, then reviews the pull request as `review-pull-request` does; checks, confirmation, merge); ADR 0038 and
   the docs follow; verified by `REQUIRED_PASSAGES` of both skills. (autonomous)
3. [x] Feature `pull-request` of the two skills in `features.toml` (the ask rule stays); verified by
   `the_file_only_features_are_their_files`; makes true FEA-27. (autonomous)
4. [x] Fixes of the `high` review of the issue: the lease names the head read before the fetch, the fixes of a rebase
   wait for the confirmed force push, the review is skipped only with the review gate on, push before the read, the
   remote the base tracks, no claim that the rebase is gated, the off feature in "Merge back", the watch of the
   checks in the background, the ADR states what the ask rule misses; verified by `REQUIRED_PASSAGES`. (autonomous)

## Decisions
- 2026-11-30, user: the review and the merge are two distinct actions; a merge needs no review when the
  changes were just reviewed by Cardinal and nothing conflicts; on a conflict the agent resolves it, then reviews.
- 2026-11-30, answers on the split: 1 b, a conflict is settled by a rebase of the issue branch onto the base and a
  `git push --force-with-lease` once the user confirms it (only the short-lived issue branch is rewritten, never the
  trunk); 2 a, the review after a resolution covers the whole pull request at `medium`; 3 a, the review is skipped when
  the head of the pull request on the host is the local `HEAD` (each local commit passed the review gate) and nothing
  conflicts; 4 a, one feature `pull-request` holds the two skills.
- Mode: autonomous
- Base commit: 95108bced63c2ea2aacf83aaad3e8a2b52e3e39f
- 1 a: the skill is the feature `merge-pull-request` (its files only); the ask rule stays.
- 2 b: the pull request is reviewed at `/code-review medium`.
- 3 a: the methods the repository allows (`gh repo view`) are the options of the confirmation question; no key.
- 4 a: no `--delete-branch`; the report names what is left.
- Spec: FEA-27 amended rather than a new FEA-41 (the spec would pass its 40 requirements).
- The skill and the ask rule need no spec of their own: the ask rules of the fragment are the repository's policy,
  tested as such (the release's are not specified either).

## Summary of deliverable 1
- done: skill `merge-pull-request`, ask rule `Bash(gh pr merge *)`, "Merge back" pointing to the skill, ADR 0038
  (Proposed), docs (README, architecture, usage, workflow, ADR index); FEA-27 amended in draft for deliverable 2.
- red: none traced (harness content): `skills` failed on the 6 missing passages of `merge-pull-request`,
  `the_repository_settings_ask_before_the_release_writes_and_the_merge_only` on the ask list lacking the merge rule.
- not verified: a real merge (this repository merges locally; it needs a project in `pull-request` mode on GitHub);
  the precedence of the ask rule over a broader allow rule (`Bash(gh *)`) of a consumer, taken from the docs of Claude Code.
- Code review: no findings.


## Summary of deliverable 2
- done: `review-pull-request` (review, fixes pushed) split from `merge-pull-request` (no review when the host's head
  is the local `HEAD` and nothing conflicts; else rebase, review, `--force-with-lease` once confirmed; checks;
  confirmed merge); ADR 0038, "Merge back", README, usage, workflow follow.
- red: none traced (harness content): `skills` failed on the 4 new passages of `merge-pull-request` and the 3 of the
  missing `review-pull-request`.
- not verified: a real rebase, force push and merge on a host (this repository merges locally); whether `git rebase
  --continue` runs the native `pre-commit` gate (the skill covers both cases).
- Code review: no findings.

## Summary of deliverable 3
- done: feature `pull-request` (the two skills; the ask rule stays), FEA-27 accepted, usage and README.
- red: FEA-27: `features.toml declares no pull-request`.
- Code review: no findings.

## Summary of deliverable 4
- done: the 9 findings of `/code-review high` on the issue fixed in `merge-pull-request`, `review-pull-request`,
  `issue-workflow/details.md` and ADR 0038.
- red: none traced (harness content): `skills` failed on the 3 tightened passages (`--force-with-lease=<headRefName>:<old
  head>`, `review-gate` is on, `run_in_background`).
- Code review (high, issue): 9 findings, all fixed; a commit whose review the user waived is not detected (the waiver is
  the user's decision). Code review (low, this deliverable): 1 finding, fixed (a base that tracks no remote branch falls back on
  the remote of the pull request's branch).
