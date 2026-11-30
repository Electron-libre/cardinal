---
priority: high
why: 'two copies already disagree (cache base, bare repository): the CLI and the UI can read one worktree differently'
---
# Move the remaining worktree-state rules into cardinal-state

# Goal
ADR 0033 put the rules the CLI and the UI share on the state of a worktree in `cardinal-state`, so that a fix in one
copy can no longer leave the other wrong. Four such rules are still written by hand in `cardinal` and `cardinal-ui`,
and two of them already disagree. The expected outcome: each rule below has one implementation in `cardinal-state`,
called by both crates, and the copies are gone.

# Findings
* Main worktree: `crates/cardinal/src/tools/next_issue.rs:146` and `crates/cardinal-ui/src/source.rs:440` take
  `list.first()` as the main worktree instead of `cardinal_state::worktree::main`
  (`crates/cardinal-state/src/worktree.rs:44`), which refuses a bare repository; in a bare repository they take the
  bare record's branch as the trunk.
* Cache base: `XDG_CACHE_HOME` is read three ways: any value (`crates/cardinal/src/source.rs:98`, an empty or relative
  value gives a cache relative to the working directory), absolute only (`crates/cardinal-state/src/cache.rs:10`,
  STU-18), non-empty (`crates/cardinal-ui/src/zellij.rs:136`).
* Wait mark: its `session`/`since`/`reason` lines are written by `crates/cardinal/src/tools/session_wait.rs:84` and
  parsed by `session_wait.rs:75` (a hand-written `strip_prefix("since ")` instead of `cardinal_state::field`) and
  by `crates/cardinal-ui/src/source.rs:390-397`; the file names `cardinal-session` and `cardinal-waiting` are literals
  in `crates/cardinal/src/tools/rebase_issue.rs:63`, `crates/cardinal/src/tools/workspace_lock.rs:35`,
  `crates/cardinal-ui/src/source.rs:386,390` and `crates/cardinal/src/tools/session_wait.rs:17`.
* Repository root (EVA-7: the parent of a `.git` common directory, else the top level) is resolved by
  `crates/cardinal/src/tools/transcripts.rs:348-356` and again by `crates/cardinal-ui/src/measures.rs:50-66`.
* `crates/cardinal-ui/src/merge.rs:25,61` re-implement `worktree_of` of `crates/cardinal/src/tools/worktree.rs`.
* Found by `skill:audit-code` on 2026-11-30.

# Approach
1. `cardinal_state::worktree::main` used by both callers of `list.first()` (a variant that accepts a detached main
   worktree if `next-issue` needs one).
2. One `cache::base()` in `cardinal-state` (absolute `XDG_CACHE_HOME`, else `$HOME/.cache`, per STU-18) used by the
   three readers; decide whether `cardinal`'s clones and binaries move with it (a migration of existing caches?).
3. A `Wait` type (`parse`/`text`) and constants for both file names in `cardinal-state`.
4. A pure `repository(common, toplevel)` in `cardinal-state`, the git calls left to each crate (cardinal-state runs
   no git, ADR 0033).
5. `worktree_of` moved to `cardinal-state::worktree`.

# Specs
* `specs/steering-ui.md` STU-18 (the cache base); the requirements of `session-wait` and `next-issue` only if a
  behaviour changes (bare repository).

# Milestone
One implementation per rule

# Resources
* `docs/adr/0033-the-cli-and-the-ui-share-the-rules-of-the-worktree-state.md`, `docs/adr/0030-the-steering-ui-is-a-crate-of-its-own.md`
* `crates/cardinal-state/src/`, `docs/architecture.md` (the cardinal-state section)

# Hints
* `cardinal-ui` must not depend on the `cardinal` crate (ADR 0030): what both share goes to `cardinal-state`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Each worktree-state rule both binaries apply gets one implementation in `cardinal-state`, its copies removed. The
only change of behaviour: an empty or relative `XDG_CACHE_HOME` is ignored by `cardinal` (clones, binaries, update
notice) and the zellij reader as STU-18 already ignores it (BIN-2, UPN-10, SUZ-3 amended). A bare repository already
gives an empty trunk in both callers of `list.first()`: no behaviour change there, only one rule.

## Plan
1. [x] Worktree rules: `worktree::main_record` (the main record, refusing a bare repository; `main` built on it)
   used by `next-issue` (detached: its head) and the UI's `worktrees`; `worktree::worktree_of` used by
   `rebase-issue`, `worktree` and the UI's merge; a pure `repository(common, toplevel)` used by `transcripts` and
   the UI's measures; verified by unit tests of `cardinal-state` and the existing tests of both crates (refactor). (autonomous)
2. [x] Cache base: `cache::base()` (absolute `XDG_CACHE_HOME`, else `$HOME/.cache`) used by `cardinal`'s
   `cache_dir`, the UI's zellij reader and `ui_dir`; verified by a binary test of `update-notice` with a relative
   `XDG_CACHE_HOME`, a unit test of the pure rule; makes true BIN-2, UPN-10, SUZ-3. (autonomous)
3. [x] Wait mark and file names: `Wait` (`parse`/`text`) and the constants `LOCK_FILE`, `WAIT_FILE` used by
   `session-wait`, `workspace-lock`, `rebase-issue` and the UI's `session_of`; verified by a round-trip unit test
   and the existing tests of SWT and STU-13 (refactor). (autonomous)

4. [x] Fixes of the `high` review: the UPN-10 test queries with each value, the crate doc lists every shared rule,
   `Wait::text` writes one line per key, `work` says why it reads only the session, the install script header names
   the cache rule; verified by `project-check` and the unit test of `Wait`. (autonomous)

5. [x] After the rebase onto the trunk: the `trunk_rev` the trunk added to `next-issue` (`all.first()`) read
   through `main_record`; verified by `project-check`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: ac25fc31ab4191319749a41ace05cfd048091e54
- Cache migration: none. Only an empty or relative `XDG_CACHE_HOME` moves, a value the XDG base directory
  specification calls invalid; the moved caches (clones, binaries, update record) are rebuilt on demand.

## Summary of deliverable 1
done: `main_record`, `worktree_of` and `repository` in `cardinal_state::worktree`, the copies of `next-issue`,
`transcripts`, `worktree` and of the UI's `source`, `merge` and `measures` removed; the amended specs (`draft`) ride along.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| lint | clippy `-D warnings` clean |
| specs | `check-specs` passes (warnings on untouched BIN-8, BIN-22) |
| docs | `docs/architecture.md`, `CLAUDE.md` (cardinal-state list) |
| code review | low: no findings |

red: none (refactor: the unit tests of `cardinal-state` failed to compile before the code, `cannot find function main_record`)
Code review: no findings
not verified: a bare repository by a binary test (same empty trunk as before, read from the code)
decisions needed: none

## Summary of deliverable 2
done: `cache::base()` in `cardinal-state`, read by `cardinal`'s `cache_dir` (clones, binaries, update notice), the
UI's zellij reader and `ui_dir`; the install script of the managed content reads the same rule; BIN-2, UPN-10, SUZ-3
back to `accepted`.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| lint | clippy `-D warnings` clean |
| specs | `check-specs` passes |
| docs | `docs/architecture.md`, `docs/steering-ui.md`, `CLAUDE.md` |
| code review | low: no findings |

red: BIN-2: `left: "cache/cardinal/bin/…/cardinal"` (the binary of the relative cache ran); SUZ-3: `left: "c list-panes…" right: "b list-panes…"`; UPN-10: the notice was empty (the clone looked up under the relative cache)
Code review: no findings
not verified: the install script with a relative `XDG_CACHE_HOME` (no test drives it, `sh -n` only)
decisions needed: none

## Summary of deliverable 3
done: `Wait` (`parse`/`text`), `LOCK_FILE` and `WAIT_FILE` in `cardinal-state`, used by `session-wait`,
`workspace-lock`, `rebase-issue` and the UI's `session_of`; no literal of either name left in the sources.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| lint | clippy `-D warnings` clean |
| specs | `check-specs` passes |
| docs | `docs/architecture.md`, `CLAUDE.md` |
| code review | low: no findings |

red: none (refactor: the unit test failed to compile before the code, `cannot find struct Wait`)
Code review: no findings
not verified: none
decisions needed: none

## Summary of deliverable 4 (high review of the issue)
done: fixes of the `high` review of `ac25fc3..HEAD`; docs of the whole issue checked by `update-docs` (no further
change: `docs/architecture.md`, `docs/steering-ui.md`, `CLAUDE.md` already updated; ADR 0033 unchanged, its decision
covers the added rules).

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| lint | clippy `-D warnings` clean |
| specs | `check-specs` passes |
| docs | install script header (and its synced copy), `cardinal-state` crate doc |
| code review | high: 6 findings; low on the fixes: no findings |

red: none (review fixes; the multiline case of the `Wait` test was written with its fix)
Code review: 6 findings
- UPN-10 test read the record of the first run for the empty value: fixed, each value runs on an empty record directory.
- crate doc of `cardinal-state` out of date: fixed.
- `Wait::text` wrote a newline of the session or reason as is: fixed, one line per key; the caller keeps its own
  replace to compare with an earlier mark.
- `work` reads only the `session` line while the other readers use `Wait::parse`: kept on purpose (a mark of the
  session with a bad `since` must still go at its end, no reader shows it), said in its doc.
- `end.rs` (`end_waiting`, `end_on`) still finds the worktree of a branch by hand: not fixed, they search the UI's own
  `source::Worktree` (session and merge state, a `String` path), a one-line equality; sharing it needs a generic
  predicate for no rule beyond `==`. not filed: no case shows a drift.
- install script header named `~/.cache` only: fixed (pre-existing).
not verified: none
decisions needed: none

## Summary of deliverable 5 (rebase onto the trunk)
done: the branch rebased onto `main` (4 commits, no conflict); the new `all.first()` of `next-issue` reads the main
record of `cardinal-state`.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| lint | clippy `-D warnings` clean |
| specs | `check-specs` passes |
| docs | n/a (no behaviour change) |
| code review | low: no findings |

red: none (refactor)
Code review: no findings
not verified: none
decisions needed: none
- A first `project-check` after the rebase stopped on a SIGINT in the unit tests of `cardinal-ui`; three reruns
  pass. not filed: `document.rs:411` sends `kill -INT` to the test process, untouched here, seen once.
