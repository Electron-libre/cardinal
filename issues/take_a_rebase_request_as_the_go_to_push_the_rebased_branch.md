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
