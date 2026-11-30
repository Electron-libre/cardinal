---
priority: high
why: 'the keys that review, open or bring in a pull request act on what this read shows'
---
# Show the pull request of an issue in the UI

# Goal
`cardinal-ui` knows nothing of pull requests: an issue closed on its branch shows `merge pending (<branch>)` whether
its pull request is open, merged on the host, closed, or was never opened. The expected outcome: the queue shows,
after a `merge pending` issue, its pull request and its state (`pr #<n> open`, `merged`, `closed`), or nothing when
it has none or the host cannot be asked.

# Findings
* No code of `crates/cardinal-ui` or `crates/cardinal-state` runs `gh` or reads a pull request.
* STU-3 lists every command the UI may run to read the project; `gh` is not among them.
* CLM-6: the claim stays `merge pending` until the trunk of the main worktree holds `issues/done/<stem>.md`, so a pull
  request merged on the host still reads `merge pending` until the trunk is brought up to date.

# Approach
1. Read the pull requests of the `merge pending` branches with `gh pr list --head <branch> --state all --json
   number,state,url` (or one `gh pr list` for all, matched by `headRefName`), apart from the keys as the reads of
   STU-2, less often than every 2 seconds (the host rate-limits: a cache, or a read only when the queue changed).
2. Show the mark in the queue (`crates/cardinal-ui/src/panels.rs`) and in `--print`.
3. No `gh` on the `PATH`, no remote, not logged in, an error of the host: no mark and no error line, as SUA-10 does
   for zellij; the program named by an environment variable (`CARDINAL_UI_GH`), so a test fakes it.

# Specs
* `specs/steering-ui.md`: amends STU-3; `specs/steering-ui-queue.md`: new requirement for the mark.

# Milestone
Review and merge a pull request by the agent

# Resources
* `specs/steering-ui.md`, `specs/steering-ui-queue.md`, `specs/issue-claim.md` (CLM-6, CLM-7)
* `crates/cardinal-ui/src/source.rs`, `crates/cardinal-ui/src/panels.rs`, `crates/cardinal-ui/src/zellij.rs`
* ADR 0030

# Hints
* No network in unit tests: the tests run a fake `gh`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Show, after a `merge pending (<branch>)` row of the queue (screen and `--print`), the newest pull request of that
branch as `pr #<n> open|merged|closed`, read with `gh pr list --head <branch>` at most once a minute per set of
branches, bounded to 10 s; any failure of `gh` shows nothing. Out of scope: acting on the pull request.

## Plan
1. [x] Bounded run apart from zellij: move the 5-second run with the kill of its process group from `zellij.rs` to
   a module `bounded.rs` taking the program, its environment and its limit, `zellij::run` calling it; no change of
   behaviour; verified by the existing tests of `zellij` (SUZ-4) and `just check`. (autonomous)
2. [x] Pull request mark: `pulls.rs` runs the `gh` of `CARDINAL_UI_GH` per `merge pending` branch through
   `bounded.rs` (10 s), memoized on the branches and the minute (`Memo`); `Issue` gets its pull request, `panels.rs`
   draws it after the claim; the test helper sets `CARDINAL_UI_GH` to a missing program so no test reaches the
   network; verified by tests of `--print` with a fake `gh` (open, merged, none, exit 1, missing, hanging, not run for
   other claims) and an internal test of the memo key; makes true SUQ-8, STU-3 (amended), SUQ-3 (amended). (autonomous)

3. [x] Final review fixes: an empty branch asks `gh` nothing; the minute counts from the start of the last read;
   every test that runs the binary sets `CARDINAL_UI_GH` to a missing program; the `panels.rs` row of
   `docs/architecture.md` restored and `styled.rs` given its own; verified by `a_pending_merge_with_no_branch_asks_gh_nothing`
   and the internal test of `Last::fresh`; makes true SUQ-8, STU-3. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 6ef642b0ea1b51b24e09053d65f3ca4208eaade5
- `gh` read again at most once a minute, or as soon as the set of `merge pending` branches changes (answer 1 a).
- One `gh pr list --head <branch>` per `merge pending` branch, never one list matched by `headRefName` (answer 2 a).

## Summary of deliverable 1
- done: `bounded::run` holds the run under a time limit with the kill of its process group; `zellij::run` builds its
  command and maps the timeout to its SUZ-4 line. The spec drafts (STU-3, SUQ-3, SUQ-8) are committed with it.
- checks: tests pass (`zellij` 6/6), lint clean, specs check clean, docs: no doc names the module.
- red: none (a move, no new behaviour).

## Summary of deliverable 2
- done: `pulls.rs` reads the newest pull request of each `merge pending` branch through `gh` (`CARDINAL_UI_GH`),
  the calls run together, bounded to 10 s, memoized on the branches and the minute; the queue shows `pr #<n> <state>`
  after `merge pending (<branch>)`; the tests default `CARDINAL_UI_GH` to a missing program. `Styled` moved from
  `panels.rs` to `styled.rs` so `panels.rs` stays under 800 lines. SUQ back to `accepted`.
- checks: `project-check` passes (tests, clippy, fmt, specs); docs: `docs/steering-ui.md` (variable, queue column,
  the read of `gh`, roles), `docs/architecture.md` (flow, modules); README n/a (its summary names no column).
- red: SUQ-8, SUQ-3, STU-3, SUQ-H5: the row of `a` ended at `merge pending (a)`, no `pr #12 open`; a `gh` that sleeps
  ended the read at once (never called).

## Summary of deliverable 3 (fixes of the final `high` review)
- done: the 4 findings within the requirements fixed (empty branch, the minute since the last read, `gh` unset in
  the tests that build their own command, the architecture row).
- checks: `project-check` passes; docs: `docs/architecture.md`.
- red: SUQ-8: `a_pending_merge_with_no_branch_asks_gh_nothing` failed without the fix (`gh` called with `--head ''`).
- Code review (`high`): 7 findings: 4 fixed (above); 3 not fixed:
  - a hanging `gh` holds the read up to 10 s once a minute: not filed: SUQ-8 bounds it to 10 s by design, no real
    case of a hanging host yet.
  - a pull request of a fork with the same branch name: not filed: no real case, the projects work from one repository.
  - one `gh` per branch, unbounded: not filed: 0 to 2 `merge pending` branches in practice (decision 2 a).
