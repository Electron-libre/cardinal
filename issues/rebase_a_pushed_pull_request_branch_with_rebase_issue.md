---
priority: medium
depends_on: [rebase_an_issue_branch_onto_the_host_trunk_before_its_pull_request]
why: 'Every pull request left in conflict by another one merged needs an agent today; most of these conflicts are lines of lists a tool can settle.'
---
# Rebase a pushed pull request branch with rebase-issue

# Goal
Once its pull request is open, an issue branch falls into conflict each time another pull request merges a change near
its own. `rebase-issue` settles only the hunks where both sides added lines (RBI-2) and refuses a pushed branch (RBI-4),
so each of these rebases takes an agent and a request of the user. The expected outcome: a tool rebases a pushed pull
request branch onto the trunk of the host, settles the conflicts of lines changed on one side only, updates the pull
request with a push that refuses when someone pushed meanwhile, and names the files it could not settle.

# Findings
* A consumer project merging back by pull request, 2026-11-30 to 2026-12-06: 12 rebases of an open pull request asked
  by the user; 8 conflicted in `ROADMAP.md` on two adjacent lines each changed by one side, one in a list of icons both
  sides added to, 3 in code that needed reading.
* Each was settled by the agent with a regex, then pushed with `git push --force-with-lease`, sometimes after asking.

# Approach
1. A conflict hunk whose lines each differ from the base on one side at most (read with the base of `zdiff3`) is
   settled line by line, as RBI-2 settles the additions.
2. With the project merging back by pull request, a pushed branch is rebased onto the upstream of the trunk, then
   pushed with `--force-with-lease=<branch>:<old head>`; any other conflict aborts as RBI-3 says.
3. Decide whether the push needs a confirmation (ADR 0038 confirms the merge, not the update of the branch).

# Specs
* `specs/rebase-issue.md` (RBI-2, RBI-3, RBI-4), ADR 0038 if the push is decided there.

# Resources
* `crates/cardinal/src/tools/rebase_issue.rs`, `files/.claude/skills/merge-pull-request/SKILL.md` step 2.
