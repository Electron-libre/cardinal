---
priority: medium
why: 'Each rebase of a pull request costs two to five minutes of local checks the pipeline of the host runs again, and the pull request stays in conflict meanwhile.'
---
# Let the pipeline check a rebase that changed no patch

# Goal
After rebasing a pull request branch, the agent runs `project-check`, the build and the smoke runs locally before the
push, while the pipeline of the host runs them again on the pushed branch. The expected outcome: when the rebase left
each patch of the branch as it was (no conflict, or only conflicts settled by a tool in files of lists), the branch is
pushed at once and the agent waits for the pipeline, fixing what fails; a conflict settled by judgement keeps the local
check before the push.

# Findings
* A consumer project merging back by pull request, 2026-12-03 to 2026-12-06: the local checks after a rebase took
  from about one minute (`project-check` alone) to five (with the build and the smoke runs).
* Two of the twelve rebases broke something git did not see (a smoke run reading a moved button, a protocol version
  both sides raised); the agent found both locally, and the pipeline would have.

# Approach
1. Tell the two cases with `git range-diff <old base>..<old head> <new base>..<new head>` (every patch `=`), or with
   the files the rebase settled.
2. Write it in step 2 of `skill:merge-pull-request` and in "Merge back" of `details.md`; the wait is the one of step 3
   (`gh pr checks --watch` in the background).

# Resources
* `files/.claude/skills/merge-pull-request/SKILL.md`, `files/.claude/skills/issue-workflow/details.md`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-06

## Understanding
In step 2 of `skill:merge-pull-request`, a conflicting pull request is first rebased by `rebase-issue` onto the
upstream of the base, pushed branch allowed: when it rebases (no conflict, or only list conflicts it settles, RBI-2),
the branch is pushed on the user's go with no local check nor review, and step 3 waits for the pipeline; when it
refuses, the agent rebases by hand with the local check and review, as today.

## Plan
1. [x] `rebase-issue <stem> --onto <ref>`: rebases onto `<ref>` instead of the trunk and accepts a pushed branch
   (the force push stays the caller's); verified by tests of the tool; makes true RBI-6 (new). (autonomous)
2. [x] Step 2 of `skill:merge-pull-request` runs it first: rebased → ask, push, step 3 checks; refused on a conflict
   → the manual rebase with `project-check` and `/code-review medium`; verified by required passages in
   `crates/cardinal/tests/skills.rs`, `just check`. (autonomous)
3. [x] Fixes of the `high` review: `--onto` refuses a claim whose branch is not checked out where it runs (RBI-6),
   the skill stops on `already holds`, falls back on any refusal, and runs `project-check` when the host reports no
   checks; verified by tests of the tool and required passages. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: eb7664d9a4dc6716967995bb0c78922693f445f3
- `details.md` "Merge back" left as is: its local rebase has no pipeline, its pull-request case never rebases.
- A tool settles the rebase: `rebase-issue` on the pushed branch (answer `1 a`, 2026-12-06); `git range-diff` dropped:
  a list conflict kept on both sides never shows `=`.
- The question before the force push stays when `rebase-issue` rebased.

## Deliverable 1 summary
- done: `rebase-issue <stem> --onto <ref>` rebases onto `<ref>`, a pushed branch included, nothing pushed (RBI-6).
- red: RBI-6: `usage: cardinal run rebase-issue <stem>` (exit 2) on the three new tests.
- checks: tests, clippy, check-specs (`specs/rebase-issue.md` accepted), `docs/usage.md` updated.
- Code review: 1 finding, fixed: an `--onto` value starting with `-` now gets the usage line, never reaching git as
  an option.

## Deliverable 2 summary
- done: step 2 of `skill:merge-pull-request` runs `rebase-issue <stem> --onto <upstream>` first; rebased: no local
  check nor review, the force push on the user's go, step 3 waits for the pipeline; refused: the manual rebase, check
  and review as before. `docs/workflow.md` and ADR 0038 follow.
- red: none (harness text): the required passage failed with `missing '`cardinal run rebase-issue <stem> --onto
  <upstream>`'` before the skill named it.
- `crates/cardinal/tests/skills.rs` stays over its 800 lines (848 before): one more row of the table of required
  passages, a split of that table is not this issue's.
- Code review: no findings

## Deliverable 3 summary
- done: fixes of the `high` review: `--onto` refuses a claim whose branch is not checked out where it runs (RBI-6);
  the skill stops on `already holds`, falls back to the manual rebase on any exit 1, and runs `project-check` when
  the host reports no checks after the tool rebased; the RBI-6 tests also cover a dirty worktree under `--onto`.
- red: RBI-6: `refuses_onto_from_a_worktree_without_the_branch` exited 0 (the claim's branch rebased from the main
  worktree); the skill passage was missing.
- not fixed: with `--onto`, a detached main worktree or a pull request branch that is the trunk still refuses (RBI-4):
  the skill then rebases by hand, no case seen (not filed: read from the code only).
- not fixed: a list conflict RBI-2 settles in a source file is not reviewed locally: the pipeline of the host
  compiles and tests it, and the issue accepts a tool's settlement as the case to leave to it.
- Code review: no findings
