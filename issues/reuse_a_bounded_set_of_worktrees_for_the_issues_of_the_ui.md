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
