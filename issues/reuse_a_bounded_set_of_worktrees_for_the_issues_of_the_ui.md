---
priority: medium
why: 'each issue started from the UI leaves a project of its own in the history of Claude Code and of the desktop app, which buries the sessions of the repository; nothing breaks, the history is only hard to read'
---
# Reuse a bounded set of worktrees for the issues of the UI

# Goal
The start of an issue in `cardinal-ui` (SUA-1) opens a new worktree per issue, `<repo>-<stem>`, and its end (SUE-1)
removes it. Claude Code and the desktop app file the history of a session under its working directory, so every
issue becomes a project of its own: the history of one repository is scattered over as many projects as issues it
ran, most of them pointing at a directory that no longer exists. The UI should run its issues in a small, stable
set of worktrees reused from one issue to the next, as ADR 0023 meant a worktree to outlive its issues, so the
history of a repository stays in a few projects of stable names and each worktree keeps its build.

# Findings
* Reported by the user on 2026-12-07: the history of the threads per project in Claude becomes confusing, each
  worktree of the issue workflow showing as a project.
* `crates/cardinal-ui/src/start.rs` opens `cardinal run worktree open <stem>` for each issue it starts.
* On the user's machine on 2026-12-07: 116 project directories of Claude Code named after a worktree of this
  repository, and 124 sessions of the desktop app whose working directory is a removed worktree of it.
* The desktop app files each session by its `cwd`; Claude Code names the directory of a transcript after the
  working directory, for a linked worktree too.
* Nesting the worktrees under the repository would not group them: the key stays the full working directory, and
  the `/resume` picker of Claude Code groups the worktrees only while `git worktree list` lists them. ADR 0023 also
  rejected the nesting for its own reasons.
* `cardinal run worktree open` already takes a branch other than the name of the worktree (`--branch`); a claim
  already needs a worktree clean outside `issues/` (CLM).
* `cardinal run transcripts` counts a removed `<repo>-<x>` with `<repo>` (ADR 0023): the measures do not depend on
  the names of the worktrees.

# Approach
1. A setting of `.claude/cardinal.toml` caps the worktrees the UI opens (for example 3), named `<repo>-1` to
   `<repo>-<n>` or after another stable scheme.
2. At the start of SUA-1, the UI takes a free worktree of that set (no live session or lock, clean, on the trunk or
   on a merged branch), switches it to a new branch `<stem>` cut from the trunk, and starts the session there; it
   opens a new one only when none is free and the cap is not reached, else it starts nothing and says why.
3. The end of SUE-1 and the merge of SUM-1 put the worktree back on the trunk and delete the merged branch instead of
   removing the worktree; the removal stays on demand (`cardinal run worktree close`).
4. The worktrees opened per issue by earlier versions keep working until ended; whether the UI adopts them into the
   set or leaves them to their end is decided at step 1 of `issue-workflow`.

# Specs
* `specs/steering-ui-actions.md`: SUA-1 (the worktree it opens or reuses).
* `specs/steering-ui-end.md`: SUE-1, SUE-3 (reset instead of removal).
* `specs/parallel-issues.md` if the setting or the reset belongs to `cardinal run worktree`.

# Resources
* ADR 0023 (`docs/adr/0023-worktrees-open-next-to-the-main-one-with-no-issue.md`), ADR 0022 (claims).
* `crates/cardinal-ui/src/start.rs`, `crates/cardinal/src/tools/worktree.rs`.
* `issues/done/reuse_a_worktree_across_issues.md`.

# Hints
* The background mode (SUB-1) starts its sessions in the same directory as the zellij tab: the reuse applies to both.
* The resume of SUA-1 opens the worktree of the claim: a reused worktree must not lose the claim it holds.
* The sessions already filed under removed worktrees are a matter of the user's own history, not of this issue.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-07

## Understanding
`cardinal run worktree` gets `lend <branch>` (the first free worktree of a pool `<repo>-1..n`, else the next one opened)
and `release <path>` (a worktree of the pool detached at the trunk, its merged branch deleted; any other closed); the UI
starts with `lend` and ends with `release`. Out of scope: the sessions already in Claude's history, `open`/`close`.

## Plan
1. [x] `worktree lend` and the setting `worktree_pool`: the pool, the free worktree, the next one opened, the refusals, its line in the seeded `cardinal.toml`; verified by `crates/cardinal/tests/worktree_pool.rs` (new file, `worktree.rs` is near the file-size limit); makes true PAR-22, PAR-24, PAR-H3 (lend part). (autonomous)
2. [x] `worktree release`: a worktree of the pool detached at the trunk with its merged branch deleted under the refusals of `close`, any other worktree closed; verified by `worktree_pool.rs`; makes true PAR-23, PAR-H3. (autonomous)
3. [x] The UI starts with `lend` and ends with `release`, its test fakes and docs (`docs/architecture.md`, `README.md`, `issue-workflow/details.md`) updated; verified by the tests of `crates/cardinal-ui/tests/` (start, end, merge, rebase, background) on the new commands; makes true SUA-1, SUA-5, SUE-1, SUE-4 as amended, and accepts the three specs and ADR 0040. (autonomous)
4. [x] Final review fixes: a detached worktree of the pool holding commits the trunk lacks is not free; the troubleshooting of `docs/steering-ui.md` releases without `--force`; verified by `worktree_pool.rs`; makes true PAR-22 as amended. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 3cda6434520215bc79035f21b9aa435d9231c69b
- Pool size: 3 by default, 0 for a worktree per branch (Q1 a).
- `worktree_pool` read from the `[project]` of `.claude/cardinal.local.toml` of the main worktree, else of its `.claude/cardinal.toml` (Q2 a).
- A full pool refuses the start with its reason (Q3 a).
- The worktrees of the pool are named `<repo>-1` to `<repo>-<n>` (Q4 a).

## Deliverable 1: `worktree lend`
- done: `cardinal run worktree lend <branch>` lends the first free worktree of the pool `<repo>-1..n` or opens the next
  one, `worktree_pool` read personal-first (default 3, 0 = a worktree per branch); the module `tools/worktree/pool.rs`.
- red: PAR-22, PAR-24, PAR-H3: `usage: cardinal run worktree open <name> ... | close <name|path> [--force]` (no `lend`).
- checks: tests ok, lint ok, specs ok (draft), docs deferred to deliverable 3 (architecture, README), code review ok.
- Code review: no findings

## Deliverable 2: `worktree release`
- done: `cardinal run worktree release <path> [--force]` detaches a worktree of the pool at the trunk and deletes its
  branch; any other worktree, or a gone one of the pool, is closed; the refusals of `close` moved into `vet`, shared.
- red: PAR-23, PAR-H3: `usage: cardinal run worktree open ... | lend <branch>` (no `release`).
- checks: tests ok, lint ok, specs ok (draft), docs deferred to deliverable 3, code review ok.
- Code review: no findings

## Deliverable 3: the UI on the pool
- done: `cardinal-ui` starts an issue with `worktree lend <stem>` and ends it with `worktree release <path>`; the test
  fakes log the subcommand; docs (`architecture.md`, `steering-ui.md`, `README.md`, `issue-workflow/details.md`, ADR
  index) describe the pool; PAR, SUA and SUE `accepted`, ADR 0040 `Accepted`.
- red: SUA-1, SUA-5, SUE-1, SUE-4: `claude stop s1\nworktree close` logged where `worktree release` was expected.
- checks: tests ok, lint ok, specs ok, docs ok, code review ok.
- Code review: no findings

## Deliverable 4: final review fixes
- done: `lend` passes over a detached worktree of the pool whose HEAD the trunk does not hold (PAR-22 amended, its
  scenario added); `docs/steering-ui.md` hands a just-lent worktree back with a plain `release`; ADR 0040 and
  `architecture.md` say what a free worktree is.
- red: PAR-22: `a worktree holding work off the trunk is not free` (lend switched it, orphaning the commit).
- checks: tests ok, lint ok, specs ok, docs ok, code review ok.
- Code review: no findings
