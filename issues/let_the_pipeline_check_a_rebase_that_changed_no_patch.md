---
priority: medium
why: 'Each rebase of a pull request costs two to five minutes of local checks the pipeline of the host runs again, and the pull request stays in conflict meanwhile.'
---
# Let the pipeline check a rebase that changed no patch

# Goal
After rebasing a pull request branch, the agent runs `project-check`, the build and the smoke runs locally before the
push, while the pipeline of the host runs them again on the pushed branch. The expected outcome: when the rebase left
each patch of the branch as it was (no conflict, or only conflicts settled by a tool in files of lists), the branch is
pushed at once and the agent waits for the pipeline, fixing what fails; a conflict settled by judgement keeps the local
check before the push.

# Findings
* A consumer project merging back by pull request, 2026-12-03 to 2026-12-06: the local checks after a rebase took
  from about one minute (`project-check` alone) to five (with the build and the smoke runs).
* Two of the twelve rebases broke something git did not see (a smoke run reading a moved button, a protocol version
  both sides raised); the agent found both locally, and the pipeline would have.

# Approach
1. Tell the two cases with `git range-diff <old base>..<old head> <new base>..<new head>` (every patch `=`), or with
   the files the rebase settled.
2. Write it in step 2 of `skill:merge-pull-request` and in "Merge back" of `details.md`; the wait is the one of step 3
   (`gh pr checks --watch` in the background).

# Resources
* `files/.claude/skills/merge-pull-request/SKILL.md`, `files/.claude/skills/issue-workflow/details.md`.
