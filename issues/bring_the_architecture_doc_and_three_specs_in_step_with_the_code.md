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
