---
priority: medium
why: 'a hook that silently ignored a broken configuration would pass the tests of FMT-1 and CLG-7'
---
# Make the fallback and warning tests prove their requirement

# Goal
A few tests traced to a requirement pass without proving it: they assert that nothing runs, which a hook that
ignored the case altogether would satisfy too. The expected outcome: each test below fails when the behaviour its
requirement states is removed.

# Findings
* `crates/cardinal/tests/format_code.rs:150` (FMT-1, "falls back to cargo fmt"): edits a `.ts` file under a broken
  configuration and asserts nothing ran; the fallback to `cargo fmt --all` on a `.rs` edit is never observed, and the
  "key of another type" case of FMT-1 is tested nowhere.
* `crates/cardinal/tests/lint_gate.rs:134` (CLG-7, "falls back to clippy"): no `Cargo.toml`, asserts `runs == 0`;
  its comment says "nothing runs".
* `crates/cardinal/tests/project_check.rs:132` (PCK-4): no case of a `check-specs` warning printed on stderr after a
  passing check; removing that `eprintln!` (`crates/cardinal/src/tools/check_specs.rs:598`) fails no test.
* `crates/cardinal/src/git.rs:150`: the test of the failure line of RBI-4 (command, exit code, first stderr line)
  carries no `// spec:`, and no `rebase_issue.rs` test asserts that format.
* `crates/cardinal/src/tools/status_line.rs:108`: the internal reason names "the rounding of a half", the inputs are
  99.6 and 0.4.
* Found by `skill:audit-code` on 2026-11-30.

# Approach
1. FMT-1, CLG-7: a fake `cargo` on `PATH` (as `crates/cardinal/tests/rust_hooks.rs:71` does), a `.rs` edit with a
   `Cargo.toml` under a configuration that does not parse and one with a key of the wrong type; assert the default
   command ran.
2. PCK-4: an accepted spec with no behaviour section; assert the warning on stderr and exit 0.
3. RBI-4: trace the unit test as an internal proof with its reason, or add a binary case with a failing fake git.
4. Status line: test 12.5 (13 %), or fix the reason.

# Specs
* `specs/format-hook.md` FMT-1, `specs/lint-gate.md` CLG-7, `specs/project-check.md` PCK-4,
  `specs/rebase-issue.md` RBI-4: unchanged, their proof strengthened.

# Resources
* `crates/cardinal/tests/rust_hooks.rs` (fake cargo), `crates/cardinal/tests/common/mod.rs`

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Strengthen five tests so each fails when the behaviour of its requirement is removed; tests only, no spec or code
change (unless a test reveals a defect). Out of scope: other weak tests the audit did not name.

## Plan
1. [x] Prove the fallbacks and the warnings: a fake `cargo` logging its arguments (shared in `tests/common`), a `.rs`
   edit in a project with a `Cargo.toml` under a configuration that does not parse and one with a key of another
   type, asserting `cargo fmt --all` (FMT-1) and `cargo clippy --workspace --all-targets -- -D warnings` (CLG-7) ran
   and the declared command did not; PCK-4: a traced accepted spec with no behaviour section, exit 0 and its warning
   on stderr; RBI-4: the unit test of the failure line of `git.rs` traced as an internal proof with its reason;
   STL-1: the internal test rounds 12.5 to 13 %; verified by these tests failing with the behaviour removed (the
   `eprintln!` of the warnings, the fallback) and `cardinal run project-check`; makes true FMT-1, CLG-7, PCK-4, RBI-4,
   STL-1 (proof strengthened). (autonomous)
2. [x] Docs and fixes of the high review: the row of `.claude/update-docs-map.md` for a strengthened test, the fake
   cargo written through `common::script` (no `ETXTBSY`), the header of `lint_gate.rs`; verified by
   `cardinal run project-check`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 9d96fbb902291e1b3f40f038027ccc222b882a76

## Summary of deliverable 1

done: the fallback tests of FMT-1 and CLG-7 observe `cargo fmt --all` and `cargo clippy` (a broken configuration and
two keys of another type), PCK-4 asserts the grouped and the per-file warnings after a passing check, RBI-4 is traced
internally, STL-1 rounds 12.5.

| check | result |
|---|---|
| tests | pass; each new assertion red with its behaviour removed (fallback, `eprintln!` of the warnings, `round`) |
| lint | pass |
| specs | pass |
| docs | header of `tests/common/mod.rs` names the fake cargo; nothing else describes these tests |
| code review | no findings |

red: FMT-1, CLG-7, PCK-4, STL-1: the tests strengthen a passing behaviour, so red only under mutation: the cargo log
empty for FMT-1 and CLG-7, the warning missing from stderr for PCK-4, `5h 12%` for STL-1; RBI-4: none (a trace added
to an existing test).

Code review: no findings

not verified: none

decisions needed: none

## Summary of deliverable 2

done: the docs map names a strengthened test; the high review fixes: the fake cargo written by a child process
(`common::script`), the header of `tests/lint_gate.rs`.

| check | result |
|---|---|
| tests | pass |
| lint | pass |
| specs | pass |
| docs | `.claude/update-docs-map.md` |
| code review | no findings |

red: none

Code review: no findings

High review of the issue: 4 findings: `ETXTBSY` race of the fake cargo fixed; stale header of `lint_gate.rs` fixed;
map row uncommitted fixed by this deliverable; `LoggingCargo` beside `FakeCargo` of `rust_hooks.rs` not fixed:
`FakeCargo` passes or fails with diagnostics for the clippy tests, merging them rewrites tests outside this issue.

not verified: none

decisions needed: none
