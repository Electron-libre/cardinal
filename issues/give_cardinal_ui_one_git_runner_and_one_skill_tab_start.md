---
priority: low
why: 'cleanliness: error messages of the UI are built case by case and the same guard reports two different texts'
---
# Give cardinal-ui one git runner and one skill-tab start

# Goal
`cardinal-ui` runs git through `source::run` at each call site, checking the exit code case by case, and its four
skill launchers repeat the same guards. The expected outcome: one git runner in the UI, and one function that starts
a skill tab after the shared guards, with one message per condition.

# Findings
* `source::run("git", Path::new("git"), …)` at `crates/cardinal-ui/src/source.rs:234,347,359,412,420,455`,
  `crates/cardinal-ui/src/measures.rs:51`, `crates/cardinal-ui/src/end.rs:210`, `crates/cardinal-ui/src/merge.rs:118`,
  while `merge.rs:14` already holds a `git` helper.
* `crates/cardinal-ui/src/source.rs:174` (`failure`) is a word-for-word copy of `crates/cardinal/src/git.rs:84`.
* `crates/cardinal-ui/src/release.rs:21-37`, `prioritize.rs:21-36`, `audit.rs:19-31`, `cut.rs:21-46` each check
  `in_zellij`, `merge::free_main_worktree`, the skill's `SKILL.md`, `skill_tab::running`, then `open`; the missing
  skill reads "is turned off" in one and "is missing: run cardinal sync" in another.
* `free_main_worktree` lives in `merge.rs` while four modules unrelated to merging call it.
* Found by `skill:audit-code` on 2026-11-30.

# Approach
1. `source::git(args, dir)` (from `merge::git`) used at every call site.
2. `failure` moved to `cardinal-state` (pure, no git run) and used by both crates, or kept with a comment.
3. `skill_tab::start(root, skill, tab, message)` holding the shared guards; `free_main_worktree` moved to `source.rs`.

# Specs
* `specs/steering-ui.md` STU-6 (the error line), unchanged.

# Milestone
One implementation per rule

# Resources
* `crates/cardinal-ui/src/skill_tab.rs`, `crates/cardinal-ui/src/source.rs`,
  `issues/done/share_one_git_runner_across_the_tools.md`
