---
priority: high
why: 'the other issues of the milestone act on its decisions; without it each cut is a guess'
---
# Inventory the overlaps of the harness with Claude Code

# Goal
Cardinal grew while Claude Code added built-ins that cover part of its ground. Each part of the managed content
that duplicates a built-in costs tokens and can contradict the built-in it shadows. The expected outcome: a table of
every skill, rule, hook and tool of `files/` and `entries/.claude/settings.json` set against the built-ins of the
current Claude Code, each with a decision (keep, slim, drop, or lean on the built-in) and its evidence, the validated
decisions recorded in an ADR, and one issue filed per validated cut.

# Findings
* Claude Code 2.1.332 (2026-11-30) offers `/code-review`, `/simplify`, `/security-review`, `/ship`, `/steward`,
  `/fewer-permission-prompts`, auto memory, a scratchpad directory per session named in its system prompt, a
  question tool and plan mode.
* `issue-workflow` already reviews through `/code-review` (steps 3.5 and the `high` review) and the questions go
  through the question tool (`ask_the_user_through_the_question_tool`).
* `/ship` and `/steward` are started only by a line the user types; the agent cannot invoke them, and they are told
  never to merge.
* The fixed context the harness adds to a session of this repository is about 6 KB: 1.7 KB of rules
  (`files/.claude/rules/`) and 3.9 KB of skill descriptions; the skill bodies are 71 KB, `issue-workflow` 27.5 KB of it.
* Hooks: 18 entries over 9 events in `entries/.claude/settings.json`.

# Approach
1. List each part with what it does, the built-in it may overlap and how often it fires or is called (transcripts:
   skill calls of `cardinal-report`, hook outputs, `rule-breaches`).
2. Per part, propose keep, slim, drop or lean on the built-in, with the evidence; flag the contradictions with the
   system prompt of Claude Code.
3. Validate the decisions with the user, record them in an ADR, file one issue per validated cut in this milestone.

# Milestone
Lean on Claude Code

# Resources
* `files/.claude/`, `entries/.claude/settings.json`, `features.toml`, `docs/architecture.md`, `docs/evaluation.md`.
* `skill:audit-instructions`, `skill:evaluate-harness`, `cardinal run fixed-context`.

# Hints
* A built-in that only the user can start (`/ship`, `/steward`) cannot replace a step the agent runs; it can be
  named to the user instead.
* The gates (review gate, lint gate, workspace lock) enforce, where a built-in only advises: an overlap of purpose is
  not a duplicate.
