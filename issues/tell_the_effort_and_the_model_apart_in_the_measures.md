---
priority: medium
why: 'The sessions move from Opus 5.5 to 5.6, where an effort level means another amount of thinking: without the effort the measures cannot tell the model from its setting.'
---
# Tell the effort and the model apart in the measures

# Goal
The sessions now run on Claude Opus 5.6. Its documentation says that an effort level does not mean the same amount of
thinking as on Opus 5.5, and advises to keep the prompts and change them only for a behaviour one observes. Cardinal
must therefore measure the move before it changes a skill: show the effort of the sessions next to their model, and
replay the same task under a chosen model and effort. The advice to switch models within an issue, and the known line
types of the transcripts, are brought up to date on the way.

# Findings
Read on 2026-12-22, Claude Code 2.1.354, over the transcripts changed in the last 14 days:

* Nothing breaks: Cardinal calls no Claude API and pins no model; `claude-opus-5-5` appears only in examples of the
  specs and in tests, which stay valid.
* The assistant lines carry the effort in a top-level `effort` field: 103,488 of 103,495 lines have it.
  `session-metrics` does not read it.
* The effort varies within a session: 208 of the 543 main transcripts that record one hold two or three levels.
  Four sessions ran on `claude-opus-5-6`, all four with `medium` among their levels.
* `just replay` runs `claude -p` with neither `--model` nor `--effort`, so two runs of one revision cannot be set to
  compare two models. `claude --help` lists both options.
* `docs/architecture.md` ("The cost of a turn") advises to switch with `/model` once the plan is validated. The
  thinking blocks of Opus 5.6 are not read by another model: the API drops them from the requests after the switch.
* 11 line types of these transcripts are not in `KNOWN_TYPES` and count in `unknown_lines`: `agent-name`,
  `api-request-route`, `artifact-autoreact-ledger`, `call-started`, `continued-in`, `data-flow-records`,
  `denial-counts`, `derived-from`, `file-history-delta`, `pr-link`, `session-owner`. They come from Claude Code, not
  from the model.

# Approach
1. **Effort in `session-metrics`**: a column listing the distinct `effort` values, in order of first appearance as
   `models` does. To decide: the main transcript only, or the sub-agents too. An older archive is upgraded with empty
   cells, as for the columns added before.
2. **Effort in `cardinal-report`**: a column next to `models` in the efficiency table. To decide: whether the setup of
   `--by setup` also names the effort. It would separate the levels, but cut the groups smaller, change the setups of
   `delivered-quality`, and rest on one level for sessions that hold several.
3. **`just replay`**: two optional parameters, the model and the effort, passed to `claude -p` when set, and printed
   on each line of the result.
4. **Advice on the model switch**: in `docs/architecture.md`, propose `/clear`, then the switch, then resuming the
   issue, whose `# Tracking` holds the validated plan.
5. **Line types**: add the 11 types to `KNOWN_TYPES`, after checking that none carries tokens or tool calls the
   metrics should count.

Out of scope: changing the skills or the rules for Opus 5.6. The replay and the report must first show a defect.

# Specs
* `specs/evaluation.md`: amends EVA-1 and the archive upgrade (EVA-17, EVA-20), adds a requirement for the effort.
* `specs/cardinal-report.md`: amends REP-5, and REP-15 if the setup names the effort.
* `specs/delivered-quality-sessions.md`: DQS-4, only if the setup names the effort.

# Resources
* `crates/cardinal/src/tools/session_metrics.rs` (`HEADER`, `ADDED_COLUMNS`, `KNOWN_TYPES`).
* `justfile` (recipe `replay`), `docs/evaluation.md`, `docs/architecture.md` ("The cost of a turn").
* `issues/done/know_the_new_line_types_of_the_transcripts.md`, `issues/done/count_the_advisor_calls_of_each_session.md`
  (the last columns added to the archive).
* [What is new in Claude Opus 5.6](https://platform.claude.com/docs/en/models/opus-5-6/whats-new-opus-5-6) and
  [Prompting Claude Opus 5.6](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6).

# Hints
* The replay is billed to the plan of the user: ask before running it.
* The prompting guide says its snippets are not needed in Claude Code, and that the one reducing the check-ins makes
  the model follow some instructions less: it would weaken the validation stops.
