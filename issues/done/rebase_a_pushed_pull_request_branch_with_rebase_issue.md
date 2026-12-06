---
priority: medium
depends_on: [rebase_an_issue_branch_onto_the_host_trunk_before_its_pull_request]
why: 'Every pull request left in conflict by another one merged needs an agent today; most of these conflicts are lines of lists a tool can settle.'
---
# Rebase a pushed pull request branch with rebase-issue

# Goal
Once its pull request is open, an issue branch falls into conflict each time another pull request merges a change near
its own. `rebase-issue` settles only the hunks where both sides added lines (RBI-2) and refuses a pushed branch (RBI-4),
so each of these rebases takes an agent and a request of the user. The expected outcome: a tool rebases a pushed pull
request branch onto the trunk of the host, settles the conflicts of lines changed on one side only, updates the pull
request with a push that refuses when someone pushed meanwhile, and names the files it could not settle.

# Findings
* A consumer project merging back by pull request, 2026-11-30 to 2026-12-06: 12 rebases of an open pull request asked
  by the user; 8 conflicted in `ROADMAP.md` on two adjacent lines each changed by one side, one in a list of icons both
  sides added to, 3 in code that needed reading.
* Each was settled by the agent with a regex, then pushed with `git push --force-with-lease`, sometimes after asking.

# Approach
1. A conflict hunk whose lines each differ from the base on one side at most (read with the base of `zdiff3`) is
   settled line by line, as RBI-2 settles the additions.
2. With the project merging back by pull request, a pushed branch is rebased onto the upstream of the trunk, then
   pushed with `--force-with-lease=<branch>:<old head>`; any other conflict aborts as RBI-3 says.
3. Decide whether the push needs a confirmation (ADR 0038 confirms the merge, not the update of the branch).

# Specs
* `specs/rebase-issue.md` (RBI-2, RBI-3, RBI-4), ADR 0038 if the push is decided there.

# Resources
* `crates/cardinal/src/tools/rebase_issue.rs`, `files/.claude/skills/merge-pull-request/SKILL.md` step 2.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-06

## Understanding
`rebase-issue --onto` already rebases a pushed branch (RBI-6); it lacks the settling of adjacent lines each changed by
one side, and the push. Out of scope: fetching (the caller fetches), aligning hunks of unequal lengths, code conflicts.
Means: a `--push` option of the tool, the skills calling it.

## Plan
1. [x] Settle one-side line changes: `settle` of `rebase_issue.rs` keeps, line by line, the side that changed each line
   of an equal-length hunk; verified by unit tests on hunk texts and a rebase through the binary; makes true RBI-7.
   (autonomous)
2. [x] Push the rebased branch: `--push` (with `--onto`) reads the upstream and its commit before the rebase, refuses
   a missing upstream or one the branch lacks, pushes with `--force-with-lease=<b>:<old head>`; verified by tests
   against a local bare remote, in a new `tests/rebase_issue_push.rs` (the fixture `Repo` moved to
   `tests/common/` first, `rebase_issue.rs` near the 800-line limit); makes true RBI-8, RBI-9, RBI-H3.
   (autonomous)
3. [x] Skills and docs: `merge-pull-request` step 2 runs `rebase-issue <stem> --onto <upstream> --push` and keeps its
   question only for a rebase the agent settles; issue-workflow `details.md` ("Merge back") names the tool for a
   rebase of an open pull request the user asks; ADR 0038, `docs/usage.md`, `docs/workflow.md`; verified by tests of
   the skills texts in a new test file (`tests/skills.rs` is over its limit); `just sync`. (autonomous)
4. [x] Fixes of the `high` review of the issue: the push targets only the branch's own upstream, runs the project's
   hooks, a rerun pushes a branch whose push failed, RBI-7 refuses lines that positions cannot pair, the skill says
   what a refused push leaves; verified by tests of `rebase_issue_push.rs` and of `settle`; makes true RBI-7 to
   RBI-9 as amended. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 4bdc9327dc2b14909ab330625cb74b417101adec
- Push confirmation: none when `rebase-issue --push` settled the rebase itself (the lease guards the host, the merge stays confirmed); the question stays for a rebase the agent settles. ADR 0038 amended.

## Summaries

### Deliverable 1
- done: `settle_hunk` settles an equal-length hunk line by line (RBI-7) next to the additions of RBI-2; usage and
  workflow docs say so.
- red: RBI-7: `foo: conflict in ROADMAP.md: rebase aborted` (exit 1) before the code.
- checks: tests, lint, specs, docs: pass. Code review: no findings.
- not verified: none. decisions needed: none.
- follow-up: the merge-pull-request skill and ADR 0038 still name only the added lines: deliverable 3.

### Deliverable 2
- done: `rebase-issue --onto <ref> --push` reads `@{upstream}` before the rebase, refuses none or one ahead, pushes
  with `--force-with-lease=<merge>:<old head>`; the `Repo` fixture moved to `tests/common/rebase.rs`; spec accepted;
  `docs/usage.md`.
- red: RBI-8, RBI-9, RBI-H3: `usage: cardinal run rebase-issue <stem> [--onto <ref>]` (exit 2) before the code.
- checks: tests, lint, specs, docs: pass. Code review: no findings.
- not verified: a push to a real host (tests use a local bare remote). decisions needed: none.
- note: the push ran no `pre-push` hook; deliverable 4 makes it run them.

### Deliverable 3
- done: `merge-pull-request` step 2 runs `rebase-issue --onto <upstream> --push` with no question when the tool
  settles, stops on a refused push, keeps the question for a rebase the agent settles; `details.md` names the tool for
  a rebase of an open pull request the user asks; ADR 0038 and `docs/workflow.md` amended; `just sync`.
- red: none (no spec requirement; the skills test failed on the old texts: `merge-pull-request lacks
  '`cardinal run rebase-issue <stem> --onto <upstream> --push`'`).
- checks: tests, lint, specs, docs: pass. Code review: no findings.
- not verified: a run of the skill on a real pull request. decisions needed: none.

### Deliverable 4
- done: the 7 findings of `/code-review high` on `4bdc9327..HEAD`, all fixed:
  - push to another branch than the branch's own upstream (a branch cut from `origin/main`): refused (RBI-9);
  - the push skipped the `pre-push` hook: it runs the project's hooks now (RBI-8);
  - a rerun after a refused push said `already holds` and pushed nothing: it pushes, the old head accepted from the
    reflog (RBI-8, RBI-9);
  - the `both sides alike` unit test used a hunk git never writes: realistic shape (checked with `git merge-file`);
  - a hunk with a repeated base line or a shifted line was settled by position: refused (RBI-7);
  - the skill blamed every refused push on another push: it names the causes and the state left;
  - RBI-6 said `--onto` never pushes: `unless --push`.
- red: RBI-7, RBI-8, RBI-9: `foo has no upstream: push it first`, `origin/trunk holds commits foo lacks`, `rebased foo
  onto origin/trunk` (exit 0 with a failing hook), `foo already holds origin/trunk` (no push), a repeated-line hunk
  settled.
- checks: tests, lint, specs, docs: pass. Code review: no findings.
- not verified: a push to a real host. decisions needed: none.
