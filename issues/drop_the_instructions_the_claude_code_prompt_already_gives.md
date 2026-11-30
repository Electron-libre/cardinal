---
priority: low
depends_on: [inventory_the_overlaps_with_claude_code]
why: 'a small gain of context; the paraphrases cost little but can drift from the built-in rule they repeat'
---
# Drop the instructions the system prompt of Claude Code already gives

# Goal
The rules and skills of the harness may restate what the system prompt of Claude Code already tells the agent
(report outcomes faithfully, confirm before an irreversible action, no narration of the steps, use the dedicated
tools). The expected outcome: each such paraphrase removed, or cut to what the harness adds to the built-in rule.

# Findings
* 2026-11-30: no sentence over 60 characters appears word for word in two files of `files/.claude/` and
  `files/AGENTS.md`; a repetition, if any, is a paraphrase.
* The rule `reports-to-the-user` and the stops of the skills cover ground the system prompt of Claude Code also
  covers (the format of a report, faithful outcomes).
* Inventory of 2026-11-30 (ADR 0035, Claude Code 2.1.332): `reports-to-the-user.md` is to be slimmed to what the
  system prompt does not say. Two rules contradict the system prompt on purpose and stay: `no-ai-attribution.md`
  (0 breaches in 934 sessions) and the ban on `EnterWorktree` of `issue-workflow`.

# Approach
1. Run `skill:audit-instructions` on the managed content against the system prompt of the current Claude Code.
2. Per paraphrase: drop it, or keep only what the harness adds; validate with the user.
3. Measure the fixed context before and after (`cardinal run fixed-context`).

# Milestone
Lean on Claude Code

# Resources
* `docs/adr/0035-the-harness-leans-on-claude-code-where-a-built-in-covers-the-need.md` (the inventory).
* `files/.claude/rules/`, `files/.claude/skills/`, `files/AGENTS.md`, `skill:audit-instructions`.

# Hints
* The system prompt changes with the Claude Code version: name the version the comparison was made against.
