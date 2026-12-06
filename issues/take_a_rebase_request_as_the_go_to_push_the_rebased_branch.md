---
priority: low
why: 'One wait of half an hour in a week; the rule is a sentence of the skill.'
---
# Take a rebase request as the go to push the rebased branch

# Goal
"Never rebase a pushed branch unasked" (issue-workflow, "Merge back") says nothing of the push that follows a rebase
the user asked for: the agent sometimes pushes with `--force-with-lease`, sometimes stops to ask, and the pull request
stays in conflict meanwhile. The expected outcome: a rebase the user asked of the branch of the issue includes its
push with `--force-with-lease=<branch>:<old head>`, with no other stop unless the rebase needed a conflict settled by
judgement.

# Findings
* A consumer project merging back by pull request, 2026-12-06: after "rebase", the agent rebased with no conflict,
  ran the checks, then stopped with the branch unpushed; the user answered "ok" 33 minutes later.
* In 9 other rebases of the same week the agent pushed with no question.

# Approach
1. Write the rule in "Merge back" of `details.md` and in step 2 of `skill:merge-pull-request` (which asks before the
   push of a rebase it decided itself).
2. Keep the stop when the agent settled a conflict of code it had to read, and say so in the report.

# Resources
* `files/.claude/skills/issue-workflow/details.md`, `files/.claude/skills/merge-pull-request/SKILL.md`, ADR 0038.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-06

## Understanding
A rebase the user asked of the issue branch (an open pull request in conflict) ends with its push by
`--force-with-lease=<branch>:<old head>`, with no question, unless the agent settled a conflict by judgement (code it
had to read): that stop stays and the report says so. Out of scope: any code of `rebase-issue`; rebases nobody asked.

## Plan
1. [x] Rebase request includes its push: "Merge back" of `files/.claude/skills/issue-workflow/details.md` says the
   asked rebase is pushed with a lease, with no stop but a conflict settled by judgement; step 2 of
   `files/.claude/skills/merge-pull-request/SKILL.md` pushes a hand rebase that met no conflict (or only conflicts
   with no reading of code) without the question, and keeps the question for a conflict settled by judgement, named
   in the report; ADR 0038 gets the same nuance; `just sync`; verified by `just check` (managed copies, citations). (autonomous)
2. [x] Fixes of the `high` review: the question comes before the push and a refusal stops; it stays for any conflict
   `git rebase` stopped on (whatever the file) and for a fix of a finding; details.md points at the push of step 2;
   ADR 0038 Consequences aligned; verified by `skills_rebase_push` (new passages). (autonomous)

## Decisions
- Mode: autonomous
- Base commit: ae9fa04f9d7db23b1b23743a8e4099b91817678e

## Summary of deliverable 1
- done: "Merge back" and step 2 of `merge-pull-request` take the request to rebase (or to merge) as the go for the
  lease push; the question stays only for a conflict the agent settled by reading its code, named in the report;
  ADR 0038 says the same.
- red: none (wording of two skills and an ADR; no test applies).
- checks: `cardinal run project-check` green, size 39 lines.
- Code review: no findings.

## Summary of deliverable 2
- done: the six findings of the `high` review fixed (push after the question, refusal stops, condition named as a
  conflict `git rebase` stopped on, review fixes keep the question, ADR Consequences, lease ref in details.md).
- red: the two tests of `skills_rebase_push` failed on `merge-pull-request lacks 'The request to merge, or to
  rebase, is the go to replace the pushed branch'` and `issue-workflow lacks 'the push of step 2 of
  skill:merge-pull-request'`.
- checks: `cardinal run project-check` green, size 67 lines.
- Code review: no findings.

Done: every deliverable committed; left: the close.
