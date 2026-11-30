---
priority: medium
depends_on: [sync_a_project_in_stealth_mode]
why: 'parallel issues need a worktree each; a single-worktree contribution works without it'
---
# Bring Cardinal into a new worktree in stealth mode

# Goal
A worktree created by `git worktree add` or `just open-worktree` checks out the tracked files only. In stealth mode
Cardinal is untracked, so the new worktree has no skills, rules, configuration nor issues, and the session launched in
it runs without the harness. The expected outcome: a worktree opened in a stealth project gets the Cardinal files of
the main worktree, with no step the user has to remember.

# Findings
* `.git/info/exclude` is in the common git directory: the exclusion already holds in every worktree, the files do not.
* `just open-worktree` runs `cardinal run worktree open` (`crates/cardinal/src/tools/worktree.rs`).
* The issue files are shared state between worktrees (`issue-claim`): a copy per worktree would diverge.

# Approach
1. `worktree open` copies (or syncs) the managed and seeded files into the new worktree in stealth mode.
2. For `issues/`, `specs/` and the roadmap, weigh a copy against a link to the main worktree, given that the issue
   flow writes them from each worktree.
3. Optional: a `SessionStart` check that warns when a stealth worktree lacks the files.

# Specs
* The spec of the worktree tool (`specs/parallel-issues.md`), a new requirement for the stealth mode.

# Milestone
Stealth mode

# Resources
* `crates/cardinal/src/tools/worktree.rs`, `specs/parallel-issues.md`, `docs/architecture.md` (parallel agents).
