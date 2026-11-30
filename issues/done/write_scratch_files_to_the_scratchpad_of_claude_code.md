---
priority: medium
why: 'two instructions name two different scratch directories in every session, and the built-in one is counted as a breach'
---
# Write scratch files to the scratchpad of Claude Code

# Goal
Claude Code now names a scratchpad directory per session in its system prompt and tells the agent to write its
temporary files there, while the rule `scratch-files` and the hook `session-scratch` tell it to write under
`$TMPDIR`, a directory the hook creates. The agent gets two answers to the same question. The expected outcome: one
scratch directory per session, the one of Claude Code when it covers the need, and the part of the harness it makes
useless removed.

# Findings
* Session of 2026-11-30, Claude Code 2.1.332: the system prompt names
  `/tmp/claude-<uid>/<project>/<session id>/scratchpad` and says to use it instead of `/tmp`; the same session
  loads `.claude/rules/scratch-files.md`, which says to write under `$TMPDIR` (`claude-scratch-<session id>`).
* BRE-24 (`scratch-outside-tmpdir`) counts a write under `/tmp/` that does not start with `claude-scratch-` as a
  breach, so a write to the scratchpad of Claude Code (`/tmp/claude-<uid>/...`) is one.
* The system prompt says a reboot or routine cleanup can clear the scratchpad; nothing says Claude Code removes it
  at the end of the session, which SCR-2 does for `$TMPDIR`.
* Inventory of 2026-11-30 (ADR 0035): over 1,313 sessions, `scratch-outside-tmpdir` was breached in 564 of the
  962 sessions it applied to, 3,241 writes; the decision is to lean on the scratchpad (option 1 or 2 below, chosen
  by step 1).

# Approach
1. Check what Claude Code does with its scratchpad: when it is set, whether it is removed, whether it is exported
   to the `Bash` commands, in which modes (`claude -p`, the UI, CI) it exists.
2. Then one of:
   1. Drop the rule, the hook and BRE-24, and lean on the scratchpad.
   2. Keep the hook but point `TMPDIR` at the scratchpad, drop the rule, make BRE-24 accept it.
   3. Keep both and only make BRE-24 accept the scratchpad.

# Specs
* `specs/session-scratch.md` (SCR-1 to SCR-10), `specs/rule-breaches.md` (BRE-24), `features.toml`
  (`session-scratch`).

# Milestone
Lean on Claude Code

# Resources
* `docs/adr/0035-the-harness-leans-on-claude-code-where-a-built-in-covers-the-need.md` (the inventory).
* `crates/cardinal/src/tools/session_scratch.rs`, `crates/cardinal/src/tools/scratch_writes.rs`,
  `files/.claude/rules/scratch-files.md`.
* `inventory_the_overlaps_with_claude_code`, which may decide it first.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
One scratch directory per session: the hook exports the scratchpad of Claude Code as `TMPDIR` when its input names
one (`scratchpad_dir`), else keeps its own; the rule `scratch-files` goes, BRE-24 accepts the scratchpad. Option 2 of
the approach, with a fallback, since `claude -p` has no scratchpad (step 1 findings in ADR 0036).

## Plan
1. [x] Hook on the scratchpad: `start` exports and marks the `scratchpad_dir` of its input, `end` removes it, the
   sweep covers the marked scratchpads of dead sessions; ADR 0036 and the spec drafts; verified by
   `tests/session_scratch.rs`; makes true SCR-11, SCR-1, SCR-2, SCR-3, SCR-7, SCR-H3 (~300 lines). (autonomous)
2. [x] Drop the rule `scratch-files`: `files/` and its copy, `features.toml`, the docs that name it; verified by the
   feature test and `just check-cardinal`; makes true SCR-9 (withdrawn), SCR-10 (~80 lines). (autonomous)
3. [x] BRE-24 accepts `/tmp/claude-<digits>/`: verified by `tests/rule_breaches_scratch.rs`; makes true BRE-24
   (~40 lines). (autonomous)
4. [x] Docs and fixes of the `high` review of the issue: a missing scratchpad made again (`/clear`), a rejected one
   falls back to `claude-scratch-<id>`, the record removed last, `end` whatever the mode, BRE-24 limited to the
   scratchpad itself, ADR 0036 accepted; verified by `tests/session_scratch.rs`, `tests/rule_breaches_scratch.rs`;
   makes true SCR-11, SCR-2, BRE-24. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 397f0d16db387ef65b5a1508a95a5ed8b549e34d
- `cardinal-keep` (SCR-5) stays, documented only in the spec (1 a).
- The rule `scratch-files` is dropped, not slimmed (2 a).

## Summary of deliverable 1
- done: `start` exports and marks the `scratchpad_dir` of its input instead of creating `claude-scratch-<id>`, `end`
  removes it, the sweep covers the marked scratchpads of dead sessions; architecture rows, ADR 0036, spec drafts.
- checks: tests 15/15 `session_scratch`, `project-check` green, 353 changed lines, no file over its limit.
- red: SCR-H3, SCR-11, SCR-3: `TMPDIR` exported `.../claude-scratch-s` instead of `.../claude-1000/p/s/scratchpad`;
  the dead marked scratchpad was not swept.
- Code review: 1 finding. A scratchpad not 0700 exports nothing, with no fallback to `claude-scratch-<id>`: not fixed, Claude Code
  creates it 0700 (observed; its code refuses another mode for its temporary root) and SCR-11 refuses such a directory
  on purpose.
- not verified: the `scratchpad_dir` of an interactive session's `SessionEnd` input (read from the binary of Claude
  Code 2.1.332 as a field of the common hook input; the scratchpad exists before `SessionStart` runs).

## Summary of deliverable 2
- done: the rule `scratch-files` leaves `files/`, its copy and the feature `session-scratch`; README and usage say so;
  `specs/session-scratch.md` accepted.
- checks: tests 15/15 `session_scratch`, `project-check` green, `check-cardinal` clean, 39 changed lines.
- red: SCR-9, SCR-10: the rule still existed and the feature still listed it as its file.
- Code review: no findings.

## Summary of deliverable 3
- done: `scratch-outside-tmpdir` no longer counts a write under `/tmp/claude-<digits>/`; `docs/evaluation.md` and
  the BRE-24 scenario say so; `specs/rule-breaches.md` accepted.
- checks: tests 3/3 `rule_breaches_scratch`, `project-check` green, 21 changed lines.
- red: BRE-24: `cp x /tmp/claude-1000/p/s/scratchpad/y` gave the finding `/tmp/claude-1000`.
- Code review: no findings.

## Summary of deliverable 4
- done: the fixes of the `high` review listed in the plan line; SCR-11, SCR-2, BRE-24 and their scenarios, ADR 0036
  (accepted), architecture and evaluation docs follow.
- checks: tests 18/18 `session_scratch`, 3/3 `rule_breaches_scratch`, `project-check` green, 214 changed lines.
- red: SCR-11: a rejected scratchpad exported nothing (no fallback) and a missing one was not made; SCR-2: a
  scratchpad set 0755 survived `end`; BRE-24: `touch /tmp/claude-1000/measure` gave no finding.
- Code review `high` of the issue: 10 findings, 8 fixed here; not fixed: `cardinal-keep` unknown to the agent once
  the rule is gone (decision 1 a of the plan); not filed: two terminals resuming one session id, where the end of
  one removes the directory of the other (code-read only, as before this issue).
- Code review `low` of the fixes: 1 finding, `export` gives true when the env file cannot be appended: kept on
  purpose (a fallback fails on the same file, the sweep must run), said in its doc comment.
