---
priority: high
why: 'the two copies already differ, so next-issue and worktree close can judge the same branch differently'
---
# Judge a merged branch through one function

# Goal
Whether an issue branch holds work the trunk lacks is decided twice in `cardinal`, by two functions that each say
"keep in sync with" the other and already differ. The expected outcome: one function, used by `next-issue` (its
`Stale:` line, PAR-4) and `worktree close`, with the failure policy of each caller explicit.

# Findings
* `crates/cardinal/src/tools/next_issue.rs:111` (`has_own_commits`): `git cherry`, then `merge-tree --write-tree`;
  when git cannot tell, the branch counts as holding work.
* `crates/cardinal/src/tools/worktree.rs:219` (`merged`): `merge-base --is-ancestor` first, then the same two steps;
  when git cannot tell (git before 2.38), the branch counts as not merged.
* The `--is-ancestor` step exists only in `worktree.rs`.
* Found by `skill:audit-code` on 2026-11-30.

# Approach
1. Keep one function (in `worktree.rs` or a shared module of the tools) returning a tri-state (merged, not merged,
   unknown), each caller mapping `unknown` its own way.
2. Add a case each caller's tests lack (a fast-forwarded branch for `next-issue`).

# Specs
* `specs/parallel-issues.md` PAR-4 and the `worktree` close requirements, unchanged unless the ancestor step changes
  what `next-issue` reports.

# Milestone
One implementation per rule

# Resources
* `crates/cardinal/src/tools/next_issue.rs`, `crates/cardinal/src/tools/worktree.rs`,
  `issues/done/handle_squash_merged_issue_branches.md`

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
One function, in `worktree.rs`, tells whether a branch is merged into the trunk (ancestor, `git cherry`, merge tree)
as a tri-state `Merged` / `NotMerged` / `Unknown`; `next-issue` (PAR-3, PAR-4) and `worktree close` (PAR-6) each map
`Unknown` explicitly (both to "not merged": taken, refused). No spec change: the ancestor step adds nothing to
`next-issue` (a branch whose tip is on trunk already has an empty `git cherry`), so what it reports stays the same.

## Plan
1. [x] Split `crates/cardinal/tests/next_issue.rs` (872 lines, over the file size limit): move its branch checks
   (`taken_checks`, `stale_checks` and their helpers) to `crates/cardinal/tests/next_issue_branches.rs` with a test of
   their own, no change of behaviour; verified by `just check`, same checks passing; ~450 lines counted (a move). (autonomous)
2. [x] One merge judgement: `merge_state` in `worktree.rs` returns the tri-state, `has_own_commits` and `merged` go,
   each caller matches `Unknown` explicitly; a fast-forwarded branch added to the stale checks of `next-issue` and a
   squashed branch whose file trunk changed afterwards to the close checks of `worktree`; unit tests of the tri-state
   (`Unknown` on a trunk git cannot resolve); verified by `just check`; keeps PAR-3, PAR-4, PAR-6 true; ~150 lines. (autonomous)

3. [x] Fixes of the `high` review of the issue: the trunk read as a branch, never a tag; `Unknown` given its own
   close message; no extra git process per branch; the conflict case tested; verified by `project-check`; keeps
   PAR-3, PAR-4, PAR-6 true. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: ac25fc31ab4191319749a41ace05cfd048091e54
- No spec amended: the behaviour of both commands is unchanged (see Understanding).

## Deliverable 1
- done: the branch checks of `next-issue` (taken, stale) moved to `crates/cardinal/tests/next_issue_branches.rs`;
  `tests/next_issue.rs` goes from 872 to 191 lines.

| check | result |
|---|---|
| tests | `project-check` green, the 13 moved checks pass |
| lint | clean |
| specs | unchanged, the `// spec:` lines moved with their checks |
| docs | none cites the moved checks |
| code review | `low`: no findings (test files only) |

- red: none (a move, no new behaviour)
- Code review: no findings
- follow-up: `issues/done/split_the_oversized_test_files_and_share_their_helpers.md` lists `tests/next_issue.rs`, now under
  the limit.

## Deliverable 2
- done: `merge_state` of `worktree.rs` returns `Merged` / `NotMerged` / `Unknown` (both revisions resolved first, so
  the exit 1 of `merge-tree` reads as a conflict); `next-issue` and `worktree close` match `Unknown` explicitly (not
  merged); the fast-forward case joins the stale checks; `docs/architecture.md` names the shared rule.

| check | result |
|---|---|
| tests | `project-check` green |
| lint | clean |
| specs | unchanged (PAR-3, PAR-4, PAR-6 keep their meaning) |
| docs | `docs/architecture.md` (Taken) |
| code review | `low`: no findings |

- red: PAR-3, PAR-6: `unresolved imports super::merge_state, super::Merge` (the fast-forward check of PAR-4 passed
  before the change: `git cherry` already reported nothing for it)
- Code review: no findings
- Plan deviation: no case added to the close checks: `close_accepts_a_squash_of_several_commits` already holds the
  squashed branch whose file trunk changed afterwards.

## Deliverable 3 (fixes of the `high` review)
- done: `next-issue` judges against `refs/heads/<trunk>`, never a tag of that name; `merge_state` resolves the
  revisions only when `merge-tree` exits 1 (no extra git process per branch otherwise); `close` gives `Unknown` its
  own message (git cannot tell, `--force` named); the conflict case joins the unit test.

| check | result |
|---|---|
| tests | `project-check` green |
| lint | clean |
| specs | unchanged |
| docs | no page quotes the message; `docs/architecture.md` still true |
| code review | `low`: no findings |

- red: PAR-3, PAR-4: `FAIL - a branch merged into the trunk is stale even when a tag has the trunk's name`
- Code review: no findings
- High review: 4 findings, all fixed here (tag named as the trunk, `Unknown` message, extra `rev-parse` per branch,
  untested conflict).
- not filed: the claims of `next-issue` read `<trunk>:./done/<stem>.md` with the bare trunk name, open to the same
  tag ambiguity; read in the code only, no case seen.
