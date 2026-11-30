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
2. [ ] The `git` closures of `close_issue.rs` (6) and `check_specs.rs` (1) call `common::git`; verified by
   `just check`; ~140 lines.
3. [ ] `gate_cli.rs`: its helpers (`:22-75`) to `gate_cli_common/mod.rs`, the `check` tests (SYN-23, `:465-660`) to
   `gate_cli_check.rs`; verified by `just check` (spec traceability unchanged); ~500 lines.
4. [ ] `gate_cli.rs`: the removal tests (SYN-60, FEA-24/25, `:660-848`) to `gate_cli_removal.rs`; verified by
   `just check`, `file-size --all` no longer listing `gate_cli.rs`; ~400 lines.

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
| code review | `low`: no findings |

red: none (refactor of test helpers, no behaviour)

Code review: no findings

not verified: none

decisions needed: none

