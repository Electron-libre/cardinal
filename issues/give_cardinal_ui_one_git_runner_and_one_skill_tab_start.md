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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Every git process of `cardinal-ui` goes through one runner of `source.rs`; the failure line has one implementation
shared with `cardinal`; the four skill launchers share one `skill_tab::start`. No change of behaviour: the messages of
SUA-11, SUA-17, SUA-20, SUA-24 and STU-6 stay as the specs word them (the "turned off" / "missing: run cardinal sync"
difference is real: `audit-code` is not a feature a project can turn off).

## Plan
1. [x] One git runner: `failure` moved to `cardinal-state` (used by `cardinal`'s `git.rs` and the UI); `source::git_run`
   (`git <args>`, exit code kept) and `source::git` (stdout or the failure line, from `merge::git`) plus
   `source::is_ancestor` (0 / 1 / failure line, shared by `merge.rs` and `end.rs`) replace every
   `source::run("git", …)` of `source.rs`, `measures.rs`, `end.rs`, `merge.rs`; verified by a unit test of
   `cardinal_state::failure` and the existing tests of the UI (STU-6, SUM-2, SUE-3); makes true nothing new (refactor). (autonomous)
2. [x] One skill-tab start: `main_worktree` and `free_main_worktree` moved to `source.rs`; `skill_tab::start` runs the
   shared guards (zellij, free main worktree, a per-skill check, `SKILL.md`, running tab) then opens the tab, the
   messages passed by each launcher; `release.rs`, `prioritize.rs`, `audit.rs`, `cut.rs` keep only their own check
   and texts; verified by the existing tests `tests/{release,prioritize,audit,cut}.rs` (SUA-11, SUA-17, SUA-20, SUA-24). (autonomous)
3. [x] Docs and high-review fixes: `cardinal-state`'s failure line named in `CLAUDE.md` and `docs/architecture.md`;
   the closures shadowing `source::git` renamed; verified by `project-check`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 6d1c94ffffa3c01de844e7249721f2abe9fdcdea
- Missing-skill and busy-tab messages: kept as the specs word them, passed by each launcher (answer 1 a).
- `end.rs`'s `merge-base --is-ancestor` goes through `is_ancestor`: an exit above 1 (a ref git cannot read) gives the
  failure line of STU-6 instead of "has commits the trunk lacks"; the refs come from `git worktree list`, so no case
  reaches it today.

## Summaries

### Deliverable 1
- done: `cardinal_state::failure` shared by `cardinal` and the UI; `source::git_run`, `source::git`,
  `source::is_ancestor` carry every git command of the UI; `merge::git` gone.
- | check | result |
  |---|---|
  | tests | pass (`project-check`) |
  | lint | pass |
  | specs | pass (pre-existing warnings only) |
  | docs | nothing names the moved functions |
  | code review | low, clean |
- red: none (refactor); the new unit test of `failure` failed first on `cannot find function failure`.
- Code review: no findings
- not verified: none.
- decisions needed: none.
- The error line of `git worktree list` now names the full command (`git worktree list --porcelain: exit …`), as the
  other git lines of the UI already did; `tests/print_worktrees.rs` follows.

### Deliverable 2
- done: `skill_tab::start` runs the shared guards (zellij, free main worktree, the launcher's check, `SKILL.md`,
  running tab) and opens the tab; each launcher declares a `Skill` with its spec'd lines; `main_worktree` and
  `free_main_worktree` live in `source.rs`; `source::needs_zellij` builds the zellij line of the five actions;
  `docs/architecture.md` follows.
- | check | result |
  |---|---|
  | tests | pass (`project-check`, the tests of release, prioritize, audit, cut unchanged) |
  | lint | pass |
  | specs | pass |
  | docs | `docs/architecture.md` module table |
  | code review | low, clean |
- red: none (refactor, proven by the unchanged tests).
- Code review: no findings
- not verified: none.
- decisions needed: none.

### Deliverable 3 (update-docs and the high review of the issue)
- done: the failure line of `cardinal-state` named in `CLAUDE.md` and `docs/architecture.md`; the closures named
  `git` in `measures.rs` and `source.rs::release` renamed so they no longer shadow `source::git`.
- | check | result |
  |---|---|
  | tests | pass (`project-check`) |
  | lint | pass |
  | specs | pass |
  | docs | `CLAUDE.md`, `docs/architecture.md` |
  | code review | high on the issue: 4 nits; low on this deliverable: clean |
- red: none (docs and a rename).
- Code review: 4 findings (high)
  - end.rs `is_ancestor` exit above 1 now gives the STU-6 line: kept, recorded in `## Decisions` at validation.
  - `cardinal-state` docs miss the failure line: fixed.
  - closures shadowing `source::git`: fixed.
  - git failure lines name the full command: kept, the form `merge::git` already gave SUM-2's lines; the cause
    stays on the same line.
- not verified: none.
- decisions needed: none.
