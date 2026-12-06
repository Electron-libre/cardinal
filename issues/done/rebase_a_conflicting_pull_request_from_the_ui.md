---
priority: medium
depends_on: [rebase_a_pushed_pull_request_branch_with_rebase_issue]
why: 'With several pull requests open, each merge on the host leaves the others in conflict and the user goes from session to session to ask for the rebase.'
---
# Rebase a conflicting pull request from the UI

# Goal
`cardinal-ui` shows the pull request of an issue as open, merged or closed with the state of its pipeline (SUQ-8,
SUQ-10), but not whether it is in conflict with its base: the user finds it on the host, then asks each issue session
to rebase. The expected outcome: the screen shows a pull request in conflict, rebases it by itself with the tool of
`rebase_a_pushed_pull_request_branch_with_rebase_issue` as it pulls a merged one by itself (SUM-8), and hands a conflict
the tool cannot settle to `/merge-pull-request <stem>` in the worktree of the issue.

# Findings
* A consumer project merging back by pull request, 2026-12-05 and 2026-12-06: the user merged on the host's web page,
  then typed "rebase" in the session of each other open pull request, one minute to twelve after the close; one pull
  request needed two rebases because a third merged in between.
* `skill:merge-pull-request` and the key `f` were never used in these sessions.

# Approach
1. Read `mergeable` with the pull request (`gh pr list --json ... mergeable`), shown as `conflicting`.
2. A conflicting pull request with no task running is rebased by the screen, at most once per head, the result on the
   status line; a refusal or a conflict left opens the merge session of SUM-7 or says what to run.
3. Measure the cost of reading `mergeable` (it reads `UNKNOWN` while the host computes it).

# Specs
* `specs/steering-ui-queue.md` (SUQ-8, SUQ-10), `specs/steering-ui-merge.md` (SUM-7, SUM-8).

# Milestone
A steering UI to command

# Resources
* `crates/cardinal-ui/`, `issues/done/show_the_pull_request_of_an_issue_in_the_ui.md`,
  `issues/done/bring_a_pull_request_merged_on_the_host_into_the_trunk.md`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-06

## Understanding
The queue shows an open pull request in conflict with its base (`conflicting`); the screen rebases and pushes it by
itself with `rebase-issue --onto --push`, once per head, and hands what the tool cannot settle to
`/merge-pull-request <stem>` (`f`). Out of scope: settling a conflict in the UI, merging on the host, a local merge-back.
Means: a contract `cardinal-ui --rebase <stem>` (SUM-9) the screen starts as it starts `f` for SUM-8, so the binary
proves it.

## Plan
1. [ ] Read and show the conflict: `gh pr list` adds `mergeable,headRefOid,baseRefName` to `Pull`; the row reads
   `pr #n open  conflicting` in `fail`; `f` (Keys::merge) starts the merge session of a conflicting one in zellij;
   verified by `tests/pulls.rs` (fake `gh`, `--print`), unit tests of `parse` and `Keys`, `tests/review.rs`;
   makes true SUQ-12, SUM-7 as amended. ~250 lines.
2. [x] The rebase task `cardinal-ui --rebase <stem>`: a module `rebase_pr.rs` (refusals, end of SUM-4, fetch of the
   base, `rebase-issue --onto --push` in the worktree, its lines); verified by a new `tests/rebase_pr.rs` (fake `gh`,
   local bare remote, real `cardinal` binary as `tests/merge_pulled.rs` does); makes true SUM-9. ~550 lines. (autonomous)
3. [x] The screen starts it by itself: `Task::Rebase`, `Keys::rebased` (stem, head), `PullByItself` generalised to
   one task per read, pull first, once per head, `pulls::forget` after a push; help and docs (`docs/usage.md`);
   verified by unit tests of the loop's choice as SUM-8's; makes true SUM-10, SUM-H6; specs `accepted`. ~300 lines. (autonomous)
4. [x] Docs and fixes of the `high` review: the rebase never ends a `merge-`/`review-` session, names a dirty
   worktree, runs `rebase-issue` with no prompt and bounded, fetches the base with a full refspec; `f` no longer
   marks a head; `--rebase` in the usage; SUM-6 says `conflicting` starts SUM-7; README and architecture; verified by
   `tests/rebase_pr.rs`; makes true SUM-9 and SUM-6 as amended. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 3ba31a3639e8f5f12ffb06ad42e9c851a82bf747
- Waiting session: ended first as SUM-4 says, then rebased (1 a).
- Rebase refused or conflict left: the status line hands it to `/merge-pull-request <stem>` (f); the screen opens no tab by itself (2 a).
- Measure (Approach 3): `gh pr list --limit 1` with `mergeable,baseRefName` added, 4 runs on this repository: 526–626
  ms against 559–582 ms without, one run at 2.9 s; a merged pull request reads `UNKNOWN`. No extra call: the fields
  ride on the call of SUQ-10, read at most once a minute (STU-3).

## Summaries

### Deliverable 1
- done: `Pull` reads `mergeable`, `headRefOid`, `baseRefName`; an open one in conflict reads `conflicting` (role
  `fail`) in place of its pipeline; `f` and `--merge` start `/merge-pull-request` on it whatever its checks;
  `docs/steering-ui.md`.
- red: SUQ-12: the row of `a` read `pr #12 open  ready to merge`; SUM-7: `foo: pull request #12 open, checks failed:
  fix them first` (exit 1) before the code.
- checks: tests, lint, specs, docs: pass. Code review: see below.
- not verified: a real host's `CONFLICTING` (the fake `gh` answers it). decisions needed: none.

### Deliverable 2
- done: `cardinal-ui --rebase <stem>` (`rebase_pr.rs`): refusals, end of the waiting session, fetch of the base,
  `rebase-issue --onto <remote>/<base> --push` in the worktree, a refusal handed to `/merge-pull-request` (f);
  `docs/steering-ui.md`, `docs/architecture.md`.
- red: SUM-9: `usage: cardinal-ui [...]` (exit 2) before the code.
- checks: tests, lint, specs, docs: pass. Code review: no findings.
- not verified: a push to a real host (a local bare remote and a fake `rebase-issue`; RBI proves the tool).
  decisions needed: none.

### Deliverable 3
- done: `Task::Rebase`, `Keys::rebased` (stem, head); `PullByItself` starts the pulls first, then one rebase per
  head, never during a task; `f` on a conflict leaves that head to the skill; the pull requests read again after a
  push; specs accepted; `docs/steering-ui.md`, `docs/architecture.md`.
- red: SUM-10, SUM-H6: `no variant named Rebase found for enum keys::Task`, `no field rebased on type help::Keys`
  (the test did not compile) before the code.
- checks: tests, lint, specs, docs: pass. Code review: no findings.
- not verified: the loop of the screen on a real terminal (its choice is proven by unit tests, as SUM-8's).
  decisions needed: none.

### Deliverable 4
- done: the fixes of the `high` review below; README, `docs/architecture.md`, `docs/steering-ui.md`.
- red: SUM-9: no `GIT_TERMINAL_PROMPT` in the log of `rebase-issue`; `origin/release` not fetched; `session s1 works
  in <ws>` for a dirty worktree; the tab `merge-foo` closed before the code.
- checks: tests, lint, specs, docs: pass. Code review (`high`, whole issue): 8 findings:
  1. auto-rebase ended a waiting `merge-`/`review-` session: fixed, refused while such a tab runs.
  2. `f` marked a head tried even when it started nothing: fixed, the rule dropped (finding 1 covers its case).
  3. `rebase-issue --push` unbounded and could prompt on the screen's terminal: fixed, 600 s and no prompt.
  4. fetch without a refspec left `<remote>/<base>` stale on a one-branch clone: fixed.
  5. a waiting session in a dirty worktree read `works`: fixed, the worktree is named.
  6. a transient fetch failure marks the head tried: not fixed, by SUM-10 (once per head); `--rebase` or a new
     head retries it.
  7. `--rebase` missing from the usage: fixed.
  8. SUM-6 contradicted SUM-7: fixed in the spec.
  Code review (`low`, this deliverable): no findings.
- not verified: a prompt of a real ssh (the test checks the variables passed). decisions needed: none.
