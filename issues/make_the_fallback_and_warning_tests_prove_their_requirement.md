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
