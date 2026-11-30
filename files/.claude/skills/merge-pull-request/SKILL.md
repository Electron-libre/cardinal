---
name: merge-pull-request
description: Merge the open pull request of the branch checked out in this worktree on the user's confirmation, after settling its conflicts with the base and reviewing what changed, and once the checks of the host pass. Use when the user asks to merge the pull request of an issue or of this branch, or a session starts with `/merge-pull-request`.
---

# Merge a pull request

The argument is an issue stem, a pull request number, or nothing (the current branch). The review of a pull request
is `skill:review-pull-request`'s; this skill reviews only what it changed or did not see. The merge asks for a
permission whatever the mode (the managed `ask` rule on `gh pr merge`): never work around it, never pass `--admin`.

## 1. Check where it runs

Run step 1 of `skill:review-pull-request` (the pull request, the worktree, the clean tree, the commits pulled from
the host); a draft is a stop too. When the host brought commits in, they were not reviewed: run its step 2 before
going on.

## 2. Settle the conflicts

Read `gh pr view <number> --json mergeable,headRefOid` (`UNKNOWN` while the host computes it: read it again). Local
commits the host lacks: `git push` them first.

- `MERGEABLE`, and `headRefOid` is the local `HEAD`: every commit passed the review gate of the project; **no review**,
  go to step 3.
- `CONFLICTING`: rebase the branch onto the base, `git fetch` then `git rebase origin/<baseRefName>`, and resolve each
  conflict yourself, keeping the intent of both sides. Each `git rebase --continue` commits through the review gate:
  when it refuses, run `cardinal run review-target` and `/code-review low <target>` first. Never `--skip` a commit. A
  conflict whose intent you cannot tell is a stop: `git rebase --abort` and report its files. Once rebased, run
  `cardinal run project-check`, then invoke `/code-review medium <target>` with `<target>` the line `cardinal run
  review-target origin/<baseRefName>` prints, and fix its findings as step 2 of `skill:review-pull-request` says.
  Ask the user through the question tool to replace the pushed branch (the commits rebased, the conflicts settled,
  the findings fixed); on their go, `git push --force-with-lease`, which refuses when someone pushed since: then stop.
  Only the issue branch is rewritten, never the base.

## 3. Wait for the checks

Run `gh pr checks <number> --watch`. It prints `no checks reported` when the repository has none: go on. A failing
check: read its log (`gh run view <run> --log-failed`), fix it in a commit through the review gate, `git push`, and
wait again; one you cannot fix, or that fails outside the change, is a stop with its name and its line.

## 4. Merge on confirmation

Read the methods the repository allows: `gh repo view --json mergeCommitAllowed,squashMergeAllowed,rebaseMergeAllowed`.
Ask the user through the question tool whether to merge pull request `#<number>` (its URL, the checks, what was
settled or reviewed), one option per allowed method (`squash`, `merge`, `rebase`) and one to not merge now. On a
method, run `gh pr merge <number> --<method>`, with no `--delete-branch`: the branch is checked out in this worktree.
When `gh` refuses (a required review, a branch protection), report its line and stop: never retry with `--admin`. On
"not now", stop with the pull request left open.

## 5. Report

A table `step | result` (conflicts settled, review and its findings, commits pushed, checks, merge with its method and
the merged commit of `gh pr view <number> --json mergeCommit`), then what is left: the trunk of the main worktree to
bring up to date with the host, the branch and this worktree to remove once it is (`cardinal run worktree close
<branch>` from the main worktree).
