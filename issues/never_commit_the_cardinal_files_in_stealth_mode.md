---
priority: high
depends_on: [sync_a_project_in_stealth_mode]
why: 'the issue flow commits its issue, spec, roadmap and changelog files: in stealth mode these commits fail on ignored paths or leak the files into the contribution'
---
# Never commit the Cardinal files in stealth mode

# Goal
The flow of an issue commits files of Cardinal along with the code: `create-issue` commits the new issue and the
roadmap, `issue-workflow` commits the issue update and the spec with each deliverable, `close-issue` commits the move to
`issues/done/`, `release` commits the changelog. In stealth mode these files are excluded: a `git add` of them fails
("paths are ignored"), and a forced add would push them into the contribution. The expected outcome: in stealth mode
only the code of the contribution is committed; the Cardinal files are written and kept in the work tree, never
staged.

# Findings
* `create-issue` step 6 commits the issue files alone; `issue-workflow` commits the issue file with each deliverable;
  `crates/cardinal/src/tools/close_issue.rs` runs git to move and commit the closed issue.
* Git refuses to add an ignored path without `--force`.

# Approach
1. A way for the tools and the skills to know the mode (the key of `sync_a_project_in_stealth_mode`, read through
   `ProjectTable` or `config.rs`), and a tool output the skills can test (e.g. a line of `next-issue` or a `cardinal run`
   query).
2. `close-issue` moves the file and updates the roadmap without committing them in stealth mode.
3. The skills (`create-issue`, `issue-workflow`, `release`, `prioritize-issues`, `commit-message`) skip the commit of
   the Cardinal files in stealth mode, in one shared sentence rather than one per skill if possible.
4. The review gate and `commit-check` refuse a commit that stages a path of the exclusion block.

# Specs
* `specs/close-issue.md` (a CLS-n for the stealth mode), `specs/review-gate.md` or `specs/commit-check.md` for the
  refusal of a staged Cardinal file.

# Milestone
Stealth mode

# Resources
* `.claude/skills/create-issue/SKILL.md`, `.claude/skills/issue-workflow/SKILL.md`, `.claude/skills/release/SKILL.md`
  (copies of `files/`: edit `files/`, then `just sync`), `crates/cardinal/src/tools/close_issue.rs`.

# Hints
* The `Expected-effect:` footer is Cardinal's own and only asked in this repository; the no-attribution rule already
  holds in every project.
