---
priority: medium
depends_on: [show_the_pull_request_of_an_issue_in_the_ui]
why: 'after a merge on the host the queue keeps the issue merge pending until the trunk is pulled by hand'
---
# Bring a pull request merged on the host into the trunk

# Goal
Once the pull request of an issue is merged on the host, the trunk of the main worktree does not hold the close of
the issue until the user pulls it, so `next-issue` keeps the claim `merge pending` (CLM-6), the worktree is not
`merged` (STU-23) and `e` cannot end it. The expected outcome: the key `f` on a `merge pending` issue whose pull
request is merged brings the trunk of the main worktree up to date from its remote, then runs `cardinal check`, so
the claim, the worktree and its session end as after a local merge.

# Findings
* SUM-1 and SUM-2: `f` fast-forwards the trunk to the local branch (`git merge --ff-only refs/heads/<branch>`); a
  squash or rebase merge on the host leaves the local branch out of the trunk, and the trunk behind its remote.
* CLM-6 deletes the claim once the trunk holds `issues/done/<stem>.md`; STU-23 and SUE-1 read the same file.

# Approach
1. On an issue whose pull request reads `merged`: refuse as SUM-2 does (the main worktree not on the trunk, dirty,
   locked), then fetch and fast-forward the trunk from the remote it tracks (`git pull --ff-only` or `git fetch` then
   `git merge --ff-only @{upstream}`), then `cardinal check`; a trunk that cannot fast-forward (local commits) is a
   refusal.
2. The same for `cardinal-ui --merge <stem>`.
3. Check that the end of SUE-1 removes the worktree of a squash-merged branch (`worktree close` refuses a branch
   whose work is not on the trunk unless `--force`).

# Specs
* `specs/steering-ui-merge.md`: amends SUM-1 and SUM-2; `specs/steering-ui-end.md` if step 3 changes the end.

# Milestone
Review and merge a pull request by the agent

# Resources
* `specs/steering-ui-merge.md`, `specs/steering-ui-end.md`, `specs/issue-claim.md` (CLM-6)
* `crates/cardinal-ui/src/merge.rs`, `crates/cardinal-ui/src/end.rs`
* `issues/done/handle_squash_merged_issue_branches.md`, `issues/done/judge_a_merged_branch_through_one_function.md`

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

Done: every deliverable committed; left: the close of the issue.

## Understanding
`f` and `--merge` on a `merge pending` issue whose pull request reads `merged` fetch and fast-forward the trunk of the
main worktree to the remote branch it tracks, then `cardinal check` and the end of SUE-1 (SUM-5). The end must accept a
branch squash- or rebase-merged on the host: its check "has commits the trunk lacks" uses the merge rule of PAR-6,
moved into `cardinal-state` so `cardinal` and `cardinal-ui` share it. Out of scope: pushing, merging on the host.

## Plan
1. [ ] Move `merge_state` (PAR-6) from `crates/cardinal/src/tools/worktree.rs` into `crates/cardinal-state`, used by
   `worktree close` and `next-issue`, no change of behaviour; verified by its moved unit tests and `project-check`;
   keeps PAR-3, PAR-6 true; ~250 lines (a move counted twice).
2. [x] The end of SUE-1 accepts a branch squash- or rebase-merged into the trunk and refuses one git cannot judge;
   verified by a test of `cardinal-ui --end` on a squash-merged worktree; makes true SUE-3; ~200 lines. (autonomous)
3. [x] `f` and `--merge` pull the trunk from its remote when the pull request is merged on the host, refused without
   an upstream, a close on the remote or with local commits; verified by tests of `cardinal-ui --merge` with a local
   bare remote and a fake `gh`; makes true SUM-1, SUM-2, SUM-5, STU-3; ~400 lines. (autonomous)
4. [x] Docs of the issue and fixes of its `high` review: the fetch never prompts and is bounded to 60 s, the branch
   must be merged into the remote trunk before the pull, SUM-5 and ADR 0033 say what the code does; verified by
   `project-check` and a test of a branch with commits after its merged pull request; keeps SUM-5 true. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 928e4d1faa356a4dd685fb087aea10390bbe0c64
- The merge reads the pull request with `gh` itself, one call per merge (answer 1 a).
- A branch git cannot judge is refused by the end with its own line (answer 2 a).

## Deliverable 1
- done: `merge_state` and `Merge` moved into `cardinal-state::merge`, git run through the runner the caller hands it;
  `worktree close` and `next-issue` call it through a thin adapter in `worktree.rs`.

| check | result |
|---|---|
| tests | `project-check` green (with `TMPDIR=/tmp`: the session's temp path holds the word `merged`, which a test of STU-23 reads) |
| lint | clean |
| specs | PAR-3, PAR-6 unchanged, their unit test moved; SUM, SUE drafts committed with this deliverable |
| docs | `cardinal-state` crate doc names the module |
| code review | see below |

- red: none (a move, no behaviour change).

## Deliverable 2
- done: the end of SUE-1 judges the branch with the shared `merge_state` instead of `merge-base --is-ancestor`: a
  squash or rebase merged on the host ends, a commit made after the merge is still refused, a branch git cannot judge
  gets its own line.

| check | result |
|---|---|
| tests | `project-check` green (`TMPDIR=/tmp`) |
| lint | clean |
| specs | SUE-3 traced by `a_branch_squash_merged_into_the_trunk_ends` |
| docs | `docs/architecture.md` names the UI among the users of the rule |
| code review | `low`: no findings |

- red: SUE-3: `cardinal-ui: foo has commits trunk lacks: merge them first` (exit 1 on a squash-merged branch).
- Code review: no findings.
- not verified: the `Unknown` line of the end has no test (git cannot be made to fail on one step from the binary;
  the rule's own unit test covers `Unknown`).

## Deliverable 3
- done: the merge reads the pull request of the branch with `gh` (one call); `merged` pulls the trunk of the main
  worktree (`git fetch`, `git merge --ff-only` to the remote branch `for-each-ref` names as its upstream), then
  `cardinal check`; the key `f` chains the end as after a merge. Specs SUM and SUE set `accepted`.

| check | result |
|---|---|
| tests | `project-check` green (`TMPDIR=/tmp`); 6 tests in `tests/merge_pulled.rs` against a local bare remote |
| lint | clean |
| specs | SUM-H4, SUM-1, SUM-5, STU-3 traced |
| docs | `docs/steering-ui.md`, `docs/workflow.md`, `docs/architecture.md` |
| code review | `low`: 1 finding, fixed |

- red: SUM-H4, SUM-5: `cardinal-ui: merged foo (foo) into trunk; cardinal check: exit 1: boom` and `bad call: run
  rebase-issue foo` (the local merge ran instead of the pull).
- Code review: 1 finding. Fixed: `git fetch` named the remote the trunk tracks (`%(upstream:remotename)`), not the
  default one.
- not verified: a real `gh` against a real host (faked); a trunk whose upstream is a local branch (remote `.`).

## Deliverable 4
- done: `update-docs` over the issue (ADR 0033, `docs/steering-ui.md`); fixes of the `high` review.

| check | result |
|---|---|
| tests | `project-check` green (`TMPDIR=/tmp`); new `a_branch_with_commits_after_its_merged_pull_request_is_not_pulled` |
| lint | clean |
| specs | SUM-5 reworded (the remote of the trunk, no prompt, 60 s, the branch merged into the remote) |
| docs | ADR 0033 (scope), `docs/steering-ui.md` (keys table, merge, end) |
| code review | `high` on the issue: 6 findings; `low` on this deliverable: 1 finding, fixed |

- red: SUM-5: `left: Some(0) right: Some(1)` (the pull ran over a branch with a late commit).
- Code review (`high`): 6 findings.
  - Fixed: the fetch could prompt on the terminal of the UI or hang (`GIT_TERMINAL_PROMPT=0`, ssh batch mode, killed
    after 60 s); a pull over a branch with commits made after its pull request was merged (refused by the rule of
    PAR-6); SUM-5 named `git fetch --quiet` and `rev-parse` instead of what the code runs; the doc of `Answer` on a
    killed process.
  - Not fixed, by design: a `gh` call at each merge of a `merge_back = "local"` project (answer 1 a; bounded to 10 s,
    no call without `gh`); `Unknown` without the git line that caused it (the shared rule maps every failure to
    `Unknown`, as `worktree close` does).
  - not filed: a squash followed on the host by a pull request changing the same lines makes the end and `worktree
    close` refuse the branch (`--force` by hand); seen only by reading the code, no real case.
- Code review (`low`): 1 finding. Fixed: a branch git cannot judge against the remote trunk gets its own line
  instead of "has commits ... lacks".
- Code review (`low`, second pass): 1 finding, not fixed: it supposes `merge_state` misses a squash; it compares
  trees, and the squash on the host of `a_pull_request_merged_on_the_host_pulls_the_trunk_then_the_end_closes_the_worktree` passes.
