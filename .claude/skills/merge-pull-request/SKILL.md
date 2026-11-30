---
name: merge-pull-request
description: Review the open pull request of the branch checked out in this worktree, fix and push what the review finds, wait for the checks of the host, then merge it on the user's confirmation. Use when the user asks to review, finish or merge the pull request of an issue or of this branch, or a session starts with `/merge-pull-request`.
---

# Review and merge a pull request

The argument is an issue stem, a pull request number, or nothing (the current branch). The merge asks for a
permission whatever the mode (the managed `ask` rule on `gh pr merge`): never work around it, never pass `--admin`.

## 1. Check where it runs

Read the pull request with `gh pr view <argument> --json number,url,state,isDraft,headRefName,baseRefName` (an issue
stem names its branch). Stop and tell the user what fails when:

- `gh` is missing or not logged in, or no pull request matches;
- its `state` is not `OPEN` (merged or closed: nothing to do), or it is a draft;
- its `headRefName` is not the branch checked out in this worktree (`git branch --show-current`): the skill runs in
  the worktree that has it; never create, enter or leave a worktree, nor check the branch out here;
- the work tree has uncommitted changes or untracked files (`git status --porcelain` prints a line);
- the branch is behind its remote (`git fetch`, then `git status -sb` says `behind`): someone else pushed; report it.

## 2. Review

Invoke `/code-review medium <number>` with the Skill tool and wait for its findings. For each one on the change of the
pull request: fix it, or say why not. A finding outside the pull request becomes an issue (`skill:create-issue`) only
when a real case shows it; otherwise list it `not filed: <why>` in the report.

Commit the fixes on the branch as any change of the project: `cardinal run project-check`, then `/code-review low
<target>` with `<target>` the line `cardinal run review-target` prints (the commit gate refuses an unreviewed diff),
then a message from `skill:commit-message`. Push with `git push`: never a force push, never a rebase or an amend of
the pushed branch unasked. A finding you cannot settle is a stop.

## 3. Wait for the checks

Run `gh pr checks <number> --watch`. It prints `no checks reported` when the repository has none: go on. A failing
check: read its log (`gh run view <run> --log-failed`), fix it as a finding of step 2 and wait again; one you cannot
fix, or that fails outside the change, is a stop with its name and its line.

## 4. Merge on confirmation

Read the methods the repository allows: `gh repo view --json mergeCommitAllowed,squashMergeAllowed,rebaseMergeAllowed`.
Ask the user through the question tool whether to merge pull request `#<number>` (its URL, the checks, the findings
fixed), one option per allowed method (`squash`, `merge`, `rebase`) and one to not merge now. On a method, run `gh pr
merge <number> --<method>`, with no `--delete-branch`: the branch is checked out in this worktree. When `gh` refuses
(a required review, a branch protection, a conflict), report its line and stop: never retry with `--admin`. On "not
now", stop with the pull request left open.

## 5. Report

A table `step | result` (review findings and their fate, commits pushed, checks, merge with its method and the merged
commit of `gh pr view <number> --json mergeCommit`), then what is left: the trunk of the main worktree to bring up to
date with the host, the branch and this worktree to remove once it is (`cardinal run worktree close <branch>` from the main worktree).
