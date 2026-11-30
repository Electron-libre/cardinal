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
* 2026-11-30, comparison with the system prompt of Claude Code 2.1.332, made directly (`skill:audit-instructions`
  reads the user's instructions and transcripts, not the system prompt): no paraphrase found.
  * `reports-to-the-user.md`: the system prompt says "report outcomes faithfully" and "don't narrate options you will
    not pursue", nothing on the form of a report. The four bullets (tables, no narration of the steps, no repeat of
    the diff or the issue, a stop keeps its content) are the harness's own.
  * `issue-workflow` "no push, deletion or history rewrite unasked" (autonomous mode) and `release` "never push":
    they restate "commit or push only when the user asks" but say that the autonomous mode or a release request is
    not that ask, which the system prompt cannot know ("unless durably authorized").
  * `commit-message` "no preamble", `update-docs` "confirm from the code", the subagents of `audit-code`: not in the
    system prompt.
  * Fixed context of the rules and `AGENTS.md`: 1,367 bytes, of which `reports-to-the-user.md` 421.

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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Cut what the managed content repeats of the system prompt of Claude Code 2.1.332. The comparison finds no
paraphrase: nothing to cut; the outcome is the comparison recorded so the next inventory does not redo it.

## Plan
1. [x] Record the comparison: the row `reports-to-the-user.md` of ADR 0035 turns from slim to keep, with the evidence
   of the Findings and the version compared; verified by `just check` (no behaviour change, no spec). (autonomous)

2. [x] Review fixes of the `high` review: the comparison moves to ADR 0037, which partly supersedes 0035 (the ADR
   rule of `docs/adr/README.md`), with the overlap said partial and every part compared listed; verified by
   `just check`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: f31a9877123c9b85e7f04ef54b3588221e85ad02
- `reports-to-the-user.md` kept as is; the comparison is recorded in ADR 0035 (answer 1 a).

## Summary of deliverable 1
- done: ADR 0035 records the comparison against Claude Code 2.1.332; the row `reports-to-the-user.md` is keep.
- red: none (docs only).
- checks: just check green; Code review: no findings.
- not verified: the system prompt of other Claude Code versions.

## Summary of deliverable 2
- done: 0035 restored and marked partly superseded by 0037; 0037 records the comparison (6 nits of the `high`
  review: contradiction in 0035, 1,367 bytes covering `AGENTS.md` too, "none" overstated, ADR changed in place,
  partial record, line width, all fixed).
- red: none (docs only).
- checks: just check green; Code review: no findings.
