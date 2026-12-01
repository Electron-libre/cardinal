---
priority: medium
why: 'a flaky kill of the whole test binary turns the pipeline of an unrelated pull request red'
---
# Serialize the tests that ignore the signals of the terminal

# Goal
The unit tests of `cardinal-ui` sometimes die of a `SIGINT` sent by one of them, which turns the pipeline red on a
change that does not touch them. The expected outcome: `cargo test -p cardinal-ui` never dies of the signals that
`the_ctrl_c_of_the_program_does_not_kill_the_screen` sends to its own process, whatever the order the test threads
run in.

# Findings
* CI run 46764022606 of pull request #7 (2026-12-01), job `fmt, clippy, tests, drift`: every test binary passed but
  the binary of `cardinal-ui`, which ended with `process didn't exit successfully: ... (signal: 2, SIGINT: terminal
  interrupt signal)`. The pull request touched neither `document.rs` nor `terminal.rs`; every earlier run of the
  workflow on 2026-12-01 passed.
* `the_ctrl_c_of_the_program_does_not_kill_the_screen` (`crates/cardinal-ui/src/document.rs`) runs
  `sh -c 'kill -INT $PPID; kill -QUIT $PPID; exit 4'` through `document::run`: the parent is the test process.
* `document::run` ignores `SIGINT` and `SIGQUIT` for the whole process (`Ignored::signals`) and restores the previous
  disposition on drop. Other tests call it in parallel threads (`document.rs`, `terminal.rs`): when one of them drops
  its `Ignored` (restoring `SIG_DFL`) while the signal test runs, or saved `SIG_IGN` as its "previous" one in an
  order that ends on `SIG_DFL`, the `kill -INT` reaches a process that no longer ignores it, and the binary dies.

# Approach
1. Serialize the tests that call `document::run` with one shared lock (a `static Mutex` of the test module), so no
   other `Ignored` lives while the signal test runs.
2. Or make `Ignored` count its holders (a process-wide counter under a lock), so the disposition is restored only
   when the last one drops: it fixes the tests and two runs of the screen alike.

# Specs
* None: SUD-7 is unchanged, its proof becomes reliable.

# Milestone
A steering UI to command

# Resources
* `crates/cardinal-ui/src/document.rs` (`run`, `Ignored`, its tests), `crates/cardinal-ui/src/terminal.rs` (its tests
  that call `document::run`).
* `specs/steering-ui-documents.md` (SUD-7).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-02

## Plan
1. [x] Serialize the four tests that call `document::run` with one shared lock (`document::tests::signals`);
   verified by 20 runs of `cargo test -p cardinal-ui --bin cardinal-ui -- --test-threads=4` with no failure (5 of 10
   died of `SIGINT` before). (autonomous)

## Decisions
- Mode: autonomous
- Approach 1 (a lock of the tests), fixed in pull request #7 whose pipeline it turned red (asked by the user).
- Base commit: a38e8f1d9b07eaad654265307db9466d7af5964e

## Summary of deliverable 1
- done: the tests of `document.rs` and `terminal.rs` that call `document::run` hold one lock.
- red: none (a race: 5 of 10 runs at 4 threads died of `SIGINT` before, 0 of 20 after).
- Code review low: no findings.
