---
priority: low
why: 'docs and specs lag the code; no behaviour is wrong'
---
# Bring the architecture doc and three specs in step with the code

# Goal
The architecture document and a few requirements describe less than, or other than, what the code does. The
expected outcome: each text below matches the code (or the code is changed where the text is the intent).

# Findings
* `docs/architecture.md:297-335` (UI module table) lacks `clock.rs` and `limits.rs`; `limits.rs` reads the usage file
  of the flow drawn at `:278` (STU-37).
* `docs/architecture.md:184` names the allow rule `Bash(cardinal run *)` only; `entries/.claude/settings.json` also
  allows `Bash(cardinal check)`.
* `docs/architecture.md:215`: the tool list of "Parallel issues" omits `rebase-issue`.
* `specs/close-issue.md:21` (CLS-7) lists the final lines of `close-issue` without
  `No ready issue: every free one is on hold or waits on another.`, which
  `crates/cardinal/src/tools/next_issue.rs:685` prints (NXT-12).
* `specs/sync.md:39` (SYN-23), `specs/sync.md:44` (SYN-28) and `specs/update-notice.md:32` (UPN-11) say "when `CI`
  is set"; `crates/cardinal/src/check.rs:39-41` (`in_ci`) treats an empty `CI`, `0` or `false` as unset; no test
  covers `CI=false`.
* `files/cardinal/commits.just:7` says `check-commits` is "used by CI on pull requests"; the CI
  (`files/.github/workflows/cardinal.yml:39`) runs `cardinal run check-commits` directly.
* Found by `skill:audit-code` on 2026-11-30.

# Approach
1. Add the missing rows and names to `docs/architecture.md`.
2. CLS-7 refers to the lines of NXT-12 instead of listing them.
3. SYN-23, SYN-28, UPN-11 state the `CI` rule of `in_ci`; a test with `CI=false`.
4. Fix the comment of the recipe (then `just sync`).

# Specs
* `specs/close-issue.md` CLS-7, `specs/sync.md` SYN-23 and SYN-28, `specs/update-notice.md` UPN-11 (amended).

# Resources
* `docs/architecture.md`, `entries/.claude/settings.json`, `crates/cardinal/src/check.rs`

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Make `docs/architecture.md`, CLS-7, SYN-23, SYN-28, UPN-11 and the comment of `check-commits` say what the code
does; no behaviour changes. The `CI=false` case gets a test for each of the three requirements that read `CI`.
Out of scope: splitting `specs/sync.md`, which `check-specs` says outgrows a `spec_max_*` bound.

## Plan
1. [x] Docs and specs in step: the UI module table gains `clock.rs` and `limits.rs`, the allow rules name
   `Bash(cardinal check)`, the tools of "Parallel issues" name `rebase-issue`; CLS-7 cites the line of NXT-12;
   SYN-23, SYN-28 and UPN-11 state the `CI` rule of `in_ci`; the comment of `check-commits` no longer says the CI
   runs it (then `just sync`); verified by tests that run `check`, `sync` and the hook with `CI=false` and get the
   gate report, the retention warning and the notice; makes true SYN-23, SYN-28, UPN-11 (amended), CLS-7 (reworded). (autonomous)
2. [x] Fixes of the `high` review: the `--help` of `check` and the doc comment of `check` state the `CI` rule of
   `in_ci`, SYN-23 loses its double parenthesis; verified by `project-check` and a `low` review. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: dad5be45165a43adc2cffbb5bcfe3e016b147206
- `specs/sync.md` is not split here (answer 1 a).
- The amended specs stay `accepted`: the requirements are reworded, not added, and stay traced.

## Summary of deliverable 1
- done: architecture doc (UI modules `limits.rs` and `clock.rs`, allow rule `Bash(cardinal check)`, `rebase-issue`),
  CLS-7, SYN-23, SYN-28, UPN-11 and the comment of `check-commits` in step with the code; `CI` set to an empty
  value, `0` or `false` tested for the three requirements that read it.

| check | result |
|---|---|
| tests | pass (`project-check`) |
| lint | pass |
| specs | pass (`check-specs`, warnings of other specs only) |
| docs | updated (`docs/architecture.md`), stale names grepped |
| code review | low, see below |

- red: none (the code already read `CI` that way: the new tests lock the rule, they were green before any change)
- Code review: no findings
- not verified: none
- decisions needed: none

## Summary of deliverable 2
- done: the three nits of the `high` review of `dad5be45..HEAD` fixed (`check --help`, the doc comment of `check`,
  the wording of SYN-23).

| check | result |
|---|---|
| tests | pass (`project-check`) |
| lint | pass |
| specs | pass |
| docs | `update-docs` on the whole issue: nothing else stale (grep of the `CI` wordings) |
| code review | high: 3 nits, all fixed; low: see below |

- red: none (wording only)
- Code review: no findings
- not verified: none
- decisions needed: none
