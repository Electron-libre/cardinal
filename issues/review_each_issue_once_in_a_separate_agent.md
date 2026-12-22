---
priority: high
why: 'The review is what makes the autonomous mode safe, and in the desktop app it mostly certifies that a review was launched.'
---
# Review each issue once in a separate agent

# Goal
The gate asks for a `/code-review low` per commit and the workflow for a `high` one per issue. In the desktop app both
now run in the session that wrote the code, mostly without reading the diff again. The expected outcome: each issue
gets one real review, made by an agent that did not write the code, and the gate counts it only once its findings are
returned.

# Findings
Transcripts of one project, 654 sessions from 2026-11-06 to 2026-12-22, the desktop ones from 2026-12-07:

* On the same Claude Code version (2.1.335), `/code-review` runs in a separate agent from the terminal and mostly
  inline from the desktop app. The cause is not documented.
* `high` in a separate agent (396 reviews): median 17 tool calls, 6.95 findings per review, 2% with no finding. `high`
  in the desktop app (339 reviews): median 2 turns, 1.9 findings per review, 25% with no finding.
* `low` in the desktop app (1,282 reviews): 94% with no finding, 31 important findings in all; 46% ran no read command
  before the verdict, 40% read a filtered, truncated or `--stat` diff. The `high` ones gave 182 important findings
  in 334 reviews.
* `low` was already empty about 80% of the time in a separate agent (sample of 368).
* `review-gate record` runs on `PostToolUse` of `Skill`. The header of `review_gate.rs` relies on `code-review` running
  forked; inline, that event fires when the skill loads, before the review. Deduced from the code and the
  transcripts, not reproduced by a run.
* Limits: the findings were not judged right or wrong; the periods also differ by the work done; an inline reviewer
  may already hold the code in its context.

# Approach
Measure first, in the desktop app and in the terminal:

* when `PostToolUse` of `Skill` fires for an inline `code-review`, and what the gate then lets through;
* whether a separate agent can be imposed: the Agent tool told to run `/code-review`, a subagent of `files/` with its
  own prompt, or a setting. Running `/code-review` in a subagent was doubted by ADR 0026: check it again.

Then, candidates (they can be combined):

1. Replace the `low` review of each deliverable by one review of the whole issue in a separate agent, before its close.
2. Record the marker when the review returned its findings (end of the subagent, or a result the reviewer hands to a
   `cardinal run` tool), not when a skill is launched.
3. Move the gate from each commit to the point where the work leaves the branch (close, push or pull request), and keep
   `project-check` per commit. A commit of a deliverable then passes with no review: to be decided with the user.
4. If no separate agent can be imposed in the desktop app, keep the inline review but refuse a marker when the diff was
   not read whole.

Compare the findings per review before and after with `delivered-quality` or `rule-breaches`. `just replay` is billed:
ask the user first.

# Specs
* `specs/review-gate.md`: amends REV-9 and REV-10 (what is refused, and the review the refusal asks for), adds when a
  review is recorded.
* `specs/rule-breaches.md`: the rule `review-before-commit`, if the gate moves.

# Resources
* `crates/cardinal/src/tools/review_gate.rs`, `entries/.claude/settings.json`
* `files/.claude/skills/issue-workflow/SKILL.md` (steps 3.5 and 3, last paragraph) and its `details.md`
* `files/.claude/skills/merge-pull-request/SKILL.md`, `docs/adr/0005-*.md`, `docs/adr/0026-*.md`

# Hints
* The refusals of `review-gate check` (`--no-verify`, `git add -A`) prove useful and stay: `git add -A` was refused 104
  times in the desktop sessions.
* Never create the waiver of the review to test the gate.
