---
priority: medium
why: 'three test files are over the size limit and one of them reports any failure as a single test'
---
# Split the oversized test files and share their helpers

# Goal
Three test files are over the limit of 800 lines, and each `split_*` issue left its own copy of the helpers that
run a tool. The expected outcome: no test file over the limit, each `check-specs` case a test of its own, and one
`tool_command` and one `git` helper in `crates/cardinal/tests/common/mod.rs`.

# Findings
* `cardinal run file-size --all` on 2026-11-30: `crates/cardinal/tests/check_specs.rs` 1915 lines,
  `crates/cardinal/tests/next_issue.rs` 872, `crates/cardinal/tests/gate_cli.rs` 848.
* `check_specs.rs:11-122` is one `#[test] fn check_specs` calling about forty `*_checks` functions: a failure names
  no case and the cases never run in parallel; `issues/done/split_the_spec_checker.md` left this split to an issue of
  its own, never filed.
* `next_issue.rs:34-268` mixes the claim and stale checks (PAR-3/4/5) with the NXT order tests (`:304-860`).
* `gate_cli.rs` holds three capabilities: install (`:76-463`, SYN-18 to 22), `check` (`:465-660`, SYN-23), removal
  (`:663-848`, SYN-60, FEA-24/25).
* `fn tool_command` is copied in 11 test files (`check_specs.rs:1862`, `close_issue.rs:712`, `audit_sources.rs:315`,
  `fixed_context.rs:265`, `check_issue.rs:177`, `spec_coverage.rs:105`, `next_issue.rs:862` and the
  `*_common/mod.rs` of cardinal_report, delivered_quality, rule_breaches, session_metrics), and the copies differ
  (`audit_sources.rs:315` isolates the user files); a local `fn git` exists in about 20 test files.
* Found by `skill:audit-code` on 2026-11-30.

# Approach
1. Shared helpers first: `common::tool_command` (with the isolation of `audit_sources.rs` as an option) and
   `common::git`, the copies removed.
2. `check_specs.rs` into files by concern (traceability, citations, warnings), one `#[test]` per case.
3. `next_issue.rs`: the PAR block to `next_issue_claims.rs`.
4. `gate_cli.rs` into install, check and removal files.

# Milestone
One implementation per rule

# Resources
* `crates/cardinal/tests/common/mod.rs`, `issues/done/split_the_spec_checker.md`,
  `issues/done/split_the_tests_of_the_review_gate.md`

# Hints
* Keep every `// spec:` line above its test when moving it; `just check` runs the spec traceability.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
One `tool_command` and one `git` in `crates/cardinal/tests/common/mod.rs`, the copies removed; `gate_cli.rs` under
800 lines by moving whole tests, no change of behaviour. `next_issue.rs` is already under it (681 lines since
`aea7668` moved its branch checks to `next_issue_branches.rs`). Out of scope if the split is accepted: `check_specs.rs`
(a moved line counts twice: ~2,600 lines on its own), handed to a second issue.

## Plan
1. [x] Shared helpers: `common::tool_command`, `common::tool_command_without_user_files` (the isolation of
   `audit_sources.rs`), `common::git`, `common::git_at` and `common::git_with` (test identity, no signing, the
   caller's `GIT_*` variables removed, stdout without trailing whitespace); the 12 `tool_command` and the plain `git`
   copies removed, the status and dated variants built on them; verified by `just check` green,
   `rg 'fn tool_command' crates/cardinal/tests` listing only `common`; ~935 lines. (autonomous)
2. [x] The `git` closures of `close_issue.rs` (6) and `check_specs.rs` (1) call `common::git`; verified by
   `just check`; ~140 lines. (autonomous)
3. [x] `gate_cli.rs`: its helpers (`:22-75`) to `gate_cli_common/mod.rs`, the `check` tests (SYN-23, `:465-660`) to
   `gate_cli_check.rs`; verified by `just check` (spec traceability unchanged); ~500 lines. (autonomous)
4. [x] `gate_cli.rs`: the removal tests (SYN-60, FEA-24/25, `:660-848`) to `gate_cli_removal.rs`; verified by
   `just check`, `file-size --all` no longer listing `gate_cli.rs`; ~400 lines. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 3a3deac97159d0791fd00ee2f812b8976b0810eb
- Split (1a): this issue keeps the helpers and `gate_cli.rs`; the split of `check_specs.rs` goes to an issue of its
  own the user writes in the main worktree, depending on this one.
- `check_specs` cases (2a, for that issue): one `#[test]` per `*_checks` function.
- Dated commits (3a): a `common::git_at` beside `common::git` replaces the local helpers that fix the dates.
- Deliverable 1 measured 1,069 lines with the `git` closures: they became deliverable 2.

## Summaries

### 1. Shared helpers
done: one `tool_command` and one `git` (with `git_at`, `git_with`, `git_command`) in `tests/common/mod.rs`; 12
`tool_command` copies and the local `git` helpers of 21 files removed, `mod common;` wired into the crates of the `*_common` modules.

| check | result |
|---|---|
| tests | `cardinal run project-check` green |
| lint | clippy `-D warnings` clean |
| specs | traceability unchanged |
| docs | none touched (test helpers) |
| code review | `low`: read no file (it skips test files); covered by the `medium` review of deliverable 2 |

red: none (refactor of test helpers, no behaviour)

Code review: no findings (the `low` level read nothing: see deliverable 2)

not verified: none

decisions needed: none

### 2. The git closures
done: the 7 `git` closures of `close_issue.rs` and `check_specs.rs` call `common::git`, and so do its two raw `git init`
and `git ls-files`; the bare commit of the close check runs through `common::git_command`, and its `status --porcelain` expectation lost its trailing newline (the
shared helper trims it).

| check | result |
|---|---|
| tests | `cardinal run project-check` green |
| lint | clippy `-D warnings` clean |
| specs | traceability unchanged |
| docs | none touched (test helpers) |
| code review | `low` read nothing (test files); `medium` on `base..` working tree: 7 findings |

red: none (refactor of test helpers, no behaviour)

The `medium` review, run since `low` skips test files, covers deliverables 1 and 2; its fixes are in this commit.

Code review: 12 findings (7 of the `medium` review of `base..`, 5 of the `medium` review of its fixes)
- Raw `git` calls left in the files of deliverable 1 (`cardinal_changes`, `check_specs`, `worktree`, `release_json`,
  `deliverable_size`, `file_size`, `review_target`): fixed, through `common::git` and `git_at`. The ~40 inline
  `Command::new("git")` of other files: not filed: one-off calls, not copies of a helper, no failure observed.
- `tool_command` kept the caller's `GIT_*` variables: fixed, it drops them as `git_command` does.
- `git_command` keeps the user's global git configuration: not filed: no failure observed, and the tool under test
  reads that configuration too.
- The doc of `common/mod.rs` described only the `harness` home: fixed.
- `const DATE` splitting the imports, `mod common` after the `use` lines in `worktree.rs`: fixed.
- `git_at` on commands that write no commit: fixed, `git` there.
- `git_with` panicked on non-UTF-8 output: fixed, decoded lossily (the first fix missed the formatted code, caught by
  the second review).
- The author and committer variables of a git hook reached the fixtures: fixed, dropped with the repository ones.
- The module doc said the caller's git configuration was kept while `GIT_CONFIG_*` is dropped: fixed.
- A leftover `base.trim()` in `review_target.rs`: fixed.
- `close_issue` leaves its `keep()` temp directory behind when a git step panics: not filed: pre-existing, no
  failure observed.

not verified: none

decisions needed: none

### 3. The check tests of the gate
done: the shared helpers of `gate_cli.rs` (fakes, user hook, `check`, `assert_problems`, `LEGACY_HOOK`) moved to
`gate_cli_common/mod.rs`, the SYN-23 tests to `gate_cli_check.rs` (197 lines); `gate_cli.rs` 848 → 589 lines, its
SYN-60/FEA removal tests left for deliverable 4. 33 tests and the same `// spec:` lines before and after.

| check | result |
|---|---|
| tests | `cardinal run project-check` green |
| lint | clippy `-D warnings` clean |
| specs | traceability unchanged (same `// spec:` lines) |
| docs | the module doc of `gate_cli.rs` no longer claims SYN-23 |
| code review | `medium` (the `low` level skips test files): see below |

red: none (tests moved, no behaviour)

Code review: 1 finding
- The doc of `gate_cli_common` named `gate_cli_removal` before it exists: fixed, deliverable 4 adds it.

not verified: none

decisions needed: none

### 4. The removal tests of the gate
done: the SYN-60/FEA-24/FEA-25 removal tests moved to `gate_cli_removal.rs`; `gate_cli.rs` keeps the install
(SYN-18 to 22, BIN-9, BIN-14) and is no longer listed by `file-size --all`. 26 tests and the same `// spec:` lines
before and after.

| check | result |
|---|---|
| tests | `cardinal run project-check` green |
| lint | clippy `-D warnings` clean |
| specs | traceability unchanged (same `// spec:` lines) |
| docs | module docs of `gate_cli.rs` and `gate_cli_common` updated |
| code review | `medium` (the `low` level skips test files): see below |

red: none (tests moved, no behaviour)

Code review: no findings

not verified: none

decisions needed: none

