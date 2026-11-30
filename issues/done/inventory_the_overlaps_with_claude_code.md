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
  through the question tool (`ask_the_user_through_the_question_tool`). [Corrected on 2026-11-30: that issue was
  abandoned, the questions are still asked in text.]
* `/ship` and `/steward` are started only by a line the user types; the agent cannot invoke them, and they are told
  never to merge.
* The fixed context the harness adds to a session of this repository is about 6 KB: 1.7 KB of rules
  (`files/.claude/rules/`) and 3.9 KB of skill descriptions; the skill bodies are 71 KB, `issue-workflow` 27.5 KB of it.
* Hooks: 18 entries over 8 events in `entries/.claude/settings.json`.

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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Set every skill, rule, hook and tool of the harness against Claude Code 2.1.332 with a decision and its evidence
(transcripts of 1,313 sessions), record it in ADR 0035, and hand the cuts to the issues of the milestone. The three
cuts found are the three issues already filed, so no new issue: they get the evidence and decisions instead.
Correction: the question tool is not used, `ask_the_user_through_the_question_tool` was abandoned.

## Plan
1. [x] Inventory and decisions: ADR 0035 accepted with the validated decisions and its line in the ADR index; the
   three issues of the milestone amended with the evidence and decisions that concern them; verified by
   `just check` and `cardinal run check-issue` on each amended issue. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 2602f7637162b6a60027e2a8ba2df9233c2f8c79
- The name "autonomous mode" stays, next to the "auto mode" of Claude Code.
- `/steward` is not named to the user after a merge back.
- Every decision of ADR 0035 validated as proposed.

## Summary of deliverable 1
done: ADR 0035 (inventory and decisions) accepted and indexed; the three issues of the milestone carry its evidence
and decisions; the wrong finding on the question tool corrected.

| check | result |
|---|---|
| tests, lint, specs (`cardinal run project-check`) | pass |
| issues (`cardinal run check-issue`) | pass on the three amended issues |
| docs | no other doc cites the ADRs of the harness content; nothing to update |
| code review (`low`) | no findings |

red: none (a document, no test)

Code review: no findings

not verified: the counts come from the transcripts of this machine only.

decisions needed: none
2. [x] Fixes of the `high` review: ADR 0035 covers the `worktree` tool, the recipes and the CI, decides the question
   tool, narrows "memory", credits the attribution check, leaves the `session-scratch` choice to its issue, drops
   `citations` (not a tool), counts 8 events; verified by `cardinal run project-check`. (autonomous)

## Summary of deliverable 2
done: the 9 findings of the `high` review fixed in ADR 0035 and in the Findings of this issue.

| check | result |
|---|---|
| tests, lint, specs (`cardinal run project-check`) | pass |
| docs | the ADR only |
| code review (`low`) | no findings |

red: none (a document, no test)

Code review (`high`, whole issue): 9 findings, all fixed: the `worktree` tool, the recipes and the CI added; 8
events, not 9; `citations` removed; the attribution credited to its check; the `EnterWorktree` ban marked not
measured; the `session-scratch` decision left to its issue; "memory" narrowed to the files of the index; the
question tool decided.

Code review (`low`): no findings

not verified: none

decisions needed: none

Issue done: both deliverables committed; the cuts are the three issues of the milestone.
