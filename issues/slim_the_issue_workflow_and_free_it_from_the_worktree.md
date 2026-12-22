---
priority: medium
depends_on: [review_each_issue_once_in_a_separate_agent, drive_a_milestone_in_autonomy, choose_the_features_by_a_usage_profile]
why: 'The most used skill is also the longest and contradicts how the desktop app works; the three issues before it rewrite the same sections.'
---
# Slim the issue workflow and free it from the worktree

# Goal
`issue-workflow` weighs 28 kB with its `details.md`, a large part on worktrees, the lock, rebases and the pool of
`cardinal-ui`. It says that only the user opens a worktree, while the desktop app opens one by itself. The expected
outcome: a shorter workflow that works in the directory the session runs in, whoever created it.

# Findings
* `SKILL.md` is 12.0 kB and `details.md` 16.3 kB (2026-12-22).
* In 225 desktop sessions of one project from 2026-12-07 to 2026-12-22, 149 used the skill and 175 ran in a worktree
  the app created under `.claude/worktrees/`.
* `details.md` tells the user not to use `claude --worktree`, and names a key and the pool of `cardinal-ui`.
* `release` stops in a linked worktree; `merge-pull-request` ends on removing the worktree by hand, which the desktop
  app does when a session is archived.
* About 530 of the 1,770 commits of that project since 2026-12-07 are `chore` ones, 285 of them only close an issue.

# Approach
1. One neutral rule: work where the session runs, never move to another worktree. Drop who opened it and how.
2. Move the mechanical parts of "Merge back" (the fetch, the check of the remote branch, the rebase, the relink) into a
   `cardinal run` tool that prints what is left to do.
3. Move what only `cardinal-ui` uses to `docs/steering-ui.md`.
4. Fold the commit that closes an issue into its last deliverable when the user agreed to the close beforehand.
5. Reread `release` and `merge-pull-request` for the same wording. Keep the refusal to tag outside the trunk.

Keep what the sessions show to work: the spec and the test before the code, the tracking in the issue (it survives the
compactions), the checks by tool, the confirmed merge.

# Specs
* `specs/parallel-issues.md`: what it says of who opens a worktree.
* `specs/close-issue.md`, `specs/rebase-issue.md`: if the merge back becomes a tool or the close joins a deliverable.

# Resources
* `files/.claude/skills/issue-workflow/`, `files/.claude/skills/merge-pull-request/SKILL.md`,
  `files/.claude/skills/release/SKILL.md`
* `docs/adr/0011-*.md`, `docs/adr/0022-*.md`, `docs/adr/0023-*.md`, `docs/architecture.md`

# Hints
* Look in `issues/done/` for the incident behind a rule before dropping it.
* Fewer words is not the measure: compare the rule breaches and the refusals before and after.
