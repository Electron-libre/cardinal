---
priority: high
why: 'the keys that review, open or bring in a pull request act on what this read shows'
---
# Show the pull request of an issue in the UI

# Goal
`cardinal-ui` knows nothing of pull requests: an issue closed on its branch shows `merge pending (<branch>)` whether
its pull request is open, merged on the host, closed, or was never opened. The expected outcome: the queue shows,
after a `merge pending` issue, its pull request and its state (`pr #<n> open`, `merged`, `closed`), or nothing when
it has none or the host cannot be asked.

# Findings
* No code of `crates/cardinal-ui` or `crates/cardinal-state` runs `gh` or reads a pull request.
* STU-3 lists every command the UI may run to read the project; `gh` is not among them.
* CLM-6: the claim stays `merge pending` until the trunk of the main worktree holds `issues/done/<stem>.md`, so a pull
  request merged on the host still reads `merge pending` until the trunk is brought up to date.

# Approach
1. Read the pull requests of the `merge pending` branches with `gh pr list --head <branch> --state all --json
   number,state,url` (or one `gh pr list` for all, matched by `headRefName`), apart from the keys as the reads of
   STU-2, less often than every 2 seconds (the host rate-limits: a cache, or a read only when the queue changed).
2. Show the mark in the queue (`crates/cardinal-ui/src/panels.rs`) and in `--print`.
3. No `gh` on the `PATH`, no remote, not logged in, an error of the host: no mark and no error line, as SUA-10 does
   for zellij; the program named by an environment variable (`CARDINAL_UI_GH`), so a test fakes it.

# Specs
* `specs/steering-ui.md`: amends STU-3; `specs/steering-ui-queue.md`: new requirement for the mark.

# Milestone
Review and merge a pull request by the agent

# Resources
* `specs/steering-ui.md`, `specs/steering-ui-queue.md`, `specs/issue-claim.md` (CLM-6, CLM-7)
* `crates/cardinal-ui/src/source.rs`, `crates/cardinal-ui/src/panels.rs`, `crates/cardinal-ui/src/zellij.rs`
* ADR 0030

# Hints
* No network in unit tests: the tests run a fake `gh`.
