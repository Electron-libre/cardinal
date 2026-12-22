---
priority: medium
depends_on: [review_each_issue_once_in_a_separate_agent]
why: 'Handing over a whole milestone is the most common way the user opens a session, and no skill covers it; it rests on a review that can be trusted.'
---
# Drive a milestone in autonomy

# Goal
The user hands over a milestone and expects the agent to go through its issues alone. The workflow only knows one issue
or a queue of 3 at most. The expected outcome: the user picks the level of autonomy (`issue`, `queue` or `milestone`);
at the level `milestone` the agent stops once, for the plans it can write at the start, then only for a real question
or a merge.

# Findings
Transcripts of one project, 225 desktop sessions from 2026-12-07 to 2026-12-22, unless said otherwise:

* 81 sessions open on a milestone. They close a median of 3 issues.
* 33 sessions close more than 3 issues (12 at most), over the limit of ADR 0026.
* The first reply to the stop of the plan is a bare `ok` in 779 of 897 issue sessions of all projects and periods (87%).
  Such an `ok` may also accept the recommended options of the questions.
* The sessions that close an issue reach a median context of 311,000 tokens; 98 compactions in 66 sessions.
* About 90 of the 266 questions asked through the question tool are whether to merge the pull request.

# Approach
Propose at the plan stop, and settle with the user:

1. A level of autonomy given by the request, with a default in `.claude/cardinal.toml`, recorded in `## Decisions` so
   that it survives a compaction.
2. At the level `milestone`: one grouped stop with the questions of every issue, and the agreement to close each issue
   once done. A later issue whose plan rests on an earlier one is planned when its turn comes, and stops only when it
   raises a real question or departs from the milestone.
3. The limit of 3 issues replaced by a bound on the context: the state lives in the files, so each issue can start from
   a compaction or in a session of its own.
4. The merge stays confirmed by the user (ADR 0038); decide whether one confirmation may cover the milestone.

# Specs
* `specs/rule-breaches.md`: BRE-8 (`validation-stop`), when a plan of a milestone needs no stop of its own.
* `specs/next-issue.md`: only if the queue must be read by milestone.

# Resources
* `files/.claude/skills/issue-workflow/SKILL.md` ("Autonomous mode"), its `details.md` ("Drive a queue")
* `docs/adr/0026-*.md` (to amend or supersede), `docs/adr/0038-*.md`
* `cardinal run roadmap`, `cardinal run next-issue`

# Hints
* A subagent cannot ask the user anything: this ruled out an orchestrator in ADR 0026.
* The stop of the plan lets the user correct the course before the code: lift it only where it brings nothing.
