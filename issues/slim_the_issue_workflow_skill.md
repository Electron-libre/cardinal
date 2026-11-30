---
priority: medium
depends_on: [inventory_the_overlaps_with_claude_code]
why: 'the largest load of the harness, read in every issue session; slimming it before the inventory risks editing parts it drops'
---
# Slim the issue workflow skill

# Goal
`issue-workflow` is read at the start of every issue session and stays in the context for all of it. The expected
outcome: a `SKILL.md` that holds the path every issue takes, the rare branches moved to `details.md` read on demand,
and a context peak and `input_tokens` per issue that fall, measured before and after.

# Findings
* 2026-11-30: `files/.claude/skills/issue-workflow/SKILL.md` is 17,335 bytes and `details.md` 10,180, out of 71 KB
  for all the skill bodies; the next largest `SKILL.md` is `write-spec`, 7,009 bytes.
* `SKILL.md` holds branches that most issues never take: autonomous mode, chaining several issues, the advisor, the
  review waiver, the merge back.
* Inventory of 2026-11-30 (ADR 0035): `issue-workflow` was called 881 times in 858 of 1,313 sessions; the decision
  is to slim it. Plan mode does not replace its plan in the issue (it survives `/clear` and carries a signature),
  reviews already go through `/code-review`; "memory" in step 1 is narrowed to the memory files the `MEMORY.md` index
  points to (auto memory loads the index only); "autonomous mode" keeps its name next to the "auto mode" of Claude Code (validated).

# Approach
1. Measure: the context peak and `input_tokens` of the issue sessions of the last revisions (`cardinal-report`).
2. Move the rare branches into `details.md`, each named from `SKILL.md` by the condition that sends there.
3. Cut the sentences the inventory found redundant with Claude Code or with another skill.
4. Measure again; the commit carries `Expected-effect: input_tokens down`.

# Milestone
Lean on Claude Code

# Resources
* `docs/adr/0035-the-harness-leans-on-claude-code-where-a-built-in-covers-the-need.md` (the inventory).
* `files/.claude/skills/issue-workflow/`, `tests/skills.rs` (the checks on the skill texts), `specs/cardinal-verdicts.md`.

# Hints
* The replay fixture (`just replay`) runs the skill headless: a check that the slimmed skill still drives an issue
  to done.
