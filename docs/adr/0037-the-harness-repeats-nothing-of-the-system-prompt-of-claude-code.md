# 0037. The harness repeats nothing of the system prompt of Claude Code

Status: Accepted
Date: 2026-11-30

## Context
ADR 0035 marked `reports-to-the-user.md` **slim**, to be cut to what the system prompt of Claude Code does not say,
and asked to cut the other paraphrases of the system prompt. The issue
`drop_the_instructions_the_claude_code_prompt_already_gives` compared the managed content of `files/.claude/` and
`files/AGENTS.md` line by line with the system prompt of Claude Code 2.1.332:

- `reports-to-the-user.md`: partial overlap. The system prompt asks for short replies in GitHub-flavored Markdown, to
  report outcomes faithfully and not to narrate the options left aside; it asks for no table, no checklist, nothing
  of what a stop keeps, and does not forbid restating the diff, the issue or the plan.
- The "no push, deletion or history rewrite unasked" of `issue-workflow` and the "never push" of `release` restate
  "commit or push only when the user asks" and "confirm before a hard-to-reverse action", and add that the autonomous
  mode or a release request is not that ask, which the system prompt cannot know ("unless durably authorized").
- Compared with no overlap found: `commit-message` (no preamble around a message the user commits),
  `update-docs` (confirm a behaviour from the code), the read-only subagents of `audit-code`, the other skills,
  `user-language.md`, `no-ai-attribution.md` (a contradiction kept on purpose, ADR 0035) and `AGENTS.md`. No skill
  repeats the use of the dedicated tools.

## Decision
`reports-to-the-user.md` is kept as is instead of slimmed: its four lines say what the system prompt leaves open, and
the overlap (concise, no narration) is the reason the rule exists, not a copy of it. Nothing else is cut.

## Consequences
The fixed context of the rules and `AGENTS.md` stays at 1,367 bytes. The milestone "Lean on Claude Code" falls by
the cuts of its other issues only. A later Claude Code release that asks for a format of its own reports reopens the
question: the comparison is redone against that version.
