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
