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
