# 0040. The steering UI reuses a bounded pool of worktrees

Status: Accepted
Date: 2026-12-07

## Context
ADR 0023 meant a worktree to outlive its issues, yet the start of an issue in `cardinal-ui` (SUA-1) opened one per
issue, `<repo>-<stem>`, and its end (SUE-1) removed it. Claude Code and its desktop app file the history of a session
under its working directory, so each issue became a project of its own in that history: 116 projects for this
repository by 2026-12-07, most of them pointing at a removed directory, and a cold build per issue. Nesting the
worktrees under the repository would not group them: the key stays the full working directory.

## Decision
`cardinal run worktree` gets `lend <branch>` and `release <path>` (`specs/parallel-issues.md`, PAR-22 to PAR-24). The pool
is `<repo>-1` to `<repo>-<n>`, `n` the `worktree_pool` of the `[project]` table (3 by default, 0 for a worktree per
branch as before). `lend` switches the first free worktree of the pool (detached at a revision the trunk holds, clean, no live session) to a new
branch cut from the trunk, or opens the next one; `release` detaches a worktree of the pool at the trunk and deletes its
merged branch, under the refusals of `close`, and closes any other worktree. The UI starts with `lend` and ends with
`release`; `open` and `close` stay the user's commands.

## Consequences
The history of a repository stays in at most `n` + 1 projects of stable names, and a worktree of the pool keeps its
build. An idle worktree of the pool shows `detached` in the worktrees panel. The worktrees opened per issue before
this change are removed by `release` at their end, as `close` did. A pool full of unmerged work refuses a new start:
the user ends one or raises `worktree_pool`.
