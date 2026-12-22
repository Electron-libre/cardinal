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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-22

## Understanding
One `high` review of the whole issue, run by a separate agent, replaces the `low` ones of the deliverables; the gate
counts it only when it returned its findings, and checks it at the close of the issue. Out of scope: the milestone
mode, the slimming of `issue-workflow`, the review of a pull request beyond how it is launched.

## Plan
1. [x] Record a finished review only: `record` reads the result in the event, keeps the base of the review, and tells
   the agent how to review when it does not count; the marker moves to `review_gate/marker.rs`, since
   `review_gate.rs` is near its size limit; `rule-breaches` accepts a review run from an agent. ~400 lines; verified by
   `tests/review_gate.rs` and `tests/rule_breaches.rs`; makes true REV-10, REV-23, REV-26, REV-27, BRE-5. (autonomous)
2. [x] Move the check to the close of the issue: `native` lets the commits of a claimed issue through, `close-issue`
   refuses an issue not reviewed. ~450 lines; verified by `tests/review_gate_native.rs`, `tests/close_issue.rs` (over
   its size limit: the new tests go to `tests/review_gate_issue.rs`); makes true REV-9, REV-24, REV-25, REV-28, REV-29, REV-H1, REV-H2. (autonomous)
3. [x] Rewrite the skills and the docs: `issue-workflow`, `release`, `review-pull-request` and `merge-pull-request`
   launch the review from an agent, no `low` review per deliverable; `docs/gates.md`, `docs/workflow.md`,
   `docs/usage.md`, `docs/tutorial.md`, `docs/architecture.md`, `README.md`, the synced copies. ~400 lines; verified by
   `tests/skills.rs` and `cardinal check`, then by the review of this issue, run the new way in the desktop app. (autonomous)

## Decisions
- Mode: autonomous
- Question 1: a. An issue is checked at its close, any other commit at the commit
- Base commit: ff97140c097c337d681830e99dff7deb6caef914
- Measured on 2026-12-22 in the desktop app (2.1.354): a `Skill` call of `code-review` in the main session returns in
  about 50 ms with no `status`; from the terminal (2.1.332, 2.1.335) it returns `forked` with `background: true`. The
  marker is then written before the review.
- Measured the same day: an agent asked for `/code-review high` on a past commit got a fork of its own, 42 tool calls,
  5 min 22 s, one finding. The marker was written when the findings came back, not at the launch.
- The finding of that test (an idle pool worktree no longer lent once the trunk is rewritten) is not filed: no real
  case, it fails safe and follows PAR-22.

## Reviews
1. Record a finished review only. `project-check` green, REV-24, REV-25 and REV-28 left to the second deliverable.
   red: REV-23, REV-27, REV-10, REV-26, BRE-5: the inline call exited 0 instead of 2, the refusal named no separate
   agent, the marker had no base, the commit after an agent's review was a breach.
   Code review: 1 finding, run by a separate agent: a file changed while the review runs passes as reviewed. Fixed by
   the message (change no file until it returns) and a non-goal; a second hook at the launch would cost a call on every
   skill for a mistake the instruction avoids.
2. Check the review at the close. `project-check` green.
   red: REV-24, REV-25, REV-28, REV-H1: the commit of a claimed issue was refused, `close-issue` closed an issue nobody
   reviewed. REV-H2 passed already: the commit outside an issue keeps its gate.
   Code review: left to the one of the whole issue, as question 1 settled.
3. Rewrite the skills and the docs. `project-check` and `cardinal check` green. A queue closed at its end gets one
   review from the base of its first issue. Not verified: a run of the workflow from the terminal.
   red: none traced (the content of skills): `tests/skills_review.rs` failed on the former texts.
   Code review: left to the one of the whole issue.

Code review: 6 findings, `high` on the whole issue by a separate agent (8 min 35 s), all fixed with a test, two of them
reproduced by the reviewer:
* a review that closed an issue let the next one close: it is spent by the close (REV-29);
* the roadmap rewritten by a close blocked the next issue of the queue: what a close rewrites counts as seen (REV-29);
* a validated plan with no readable base closed in silence: refused (REV-25), and the other cases are said (REV-28);
* the commits made after the close on a branch had no review: only an open claim lets a commit through (REV-24);
* a commit reviewed alone was taken as the base of all that follows: the base is read in the form of `review-target`
  only (REV-26);
* a waiver left by a commit of a claimed issue waived its close later: that commit spends it (REV-24).
4. Fix the findings. `project-check` and `cardinal check` green. A second review of the whole issue follows, since the
   fixes changed the rules of the gate and not only their code.

Code review: 11 findings, second `high` review by a separate agent (9 min 21 s) at `f48c8d92`; 10 fixed, all but the
three of the skills with a test seen red on the former code:
* a file left uncommitted, or rewritten by a close, was judged by its name: by its content now (REV-29, 2 findings);
* a claim let a commit through that no close would check (no base yet, another branch of the worktree): it waits for
  its own review (REV-24, 2 findings);
* the review of another branch closed an issue, a failed git read passed for no change: refused (REV-25, 2 findings);
* a dropped issue whose base is still the placeholder could not close: it closes, unchecked (REV-28);
* skills: a pull request is merged with no review only once the close is on its branch; in a queue the base of an issue
  moves to the close before it, and every close comes before the rebase.
not filed: a `low` review of a change then dropped, at the very commit the next issue starts from, passes for the review
of that issue when it touches the same files only (no case seen); the commits of an issue released before its close.
5. Fix these findings. No third review: the fixes touch only files the reviews saw, and each has its test.
