---
priority: medium
depends_on: [sync_a_project_in_stealth_mode]
why: 'the checks of specs, citations and issues go blind in stealth mode, but the agent can still work while they do'
---
# List the excluded Cardinal files to the scanners

# Goal
The scanners of the repository (`check-specs`, `citations`, the review target and the others built on `repo_files`)
list the files with `git ls-files -co --exclude-standard`, which leaves out what `.git/info/exclude` ignores. In
stealth mode, `specs/`, `issues/` and the managed files are excluded, so these tools would see no spec, no issue and no
citation target. The expected outcome: in stealth mode the scanners still see the files of the exclusion block and the
files under the directories Cardinal writes (`specs/`, `issues/`), and nothing else the repository ignores.

# Findings
* `crates/cardinal/src/tools/repo_files.rs` runs `git ls-files -co --exclude-standard`; `--exclude-standard` applies
  `.git/info/exclude`.
* Its callers: `review_target.rs`, `review_gate.rs`, `rebase_issue.rs`, `close_issue.rs`, `git_diff.rs`,
  `citations.rs`, `lib.rs`.

# Approach
1. Measure first: in a clone synced in stealth mode, run `cardinal run check-specs`, `check-issue`, `next-issue` and
   `project-check`, and list what each misses.
2. Then add to the list of `repo_files` the paths of the exclusion block, and the files under the directories it
   names, when the project is stealth; or let each caller choose.
3. Check the opposite case: the review gate must not count the excluded files as a change to review or to commit.

# Specs
* The specs of the tools whose result changes (`specs/spec-tracing.md`, `specs/review-gate.md`, ...), named once the
  measure of step 1 is done.

# Milestone
Stealth mode

# Resources
* `crates/cardinal/src/tools/repo_files.rs` and its callers, ADR 0006, ADR 0008 (nested worktrees).
