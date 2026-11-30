---
priority: high
why: 'the base of the milestone: every other issue of Stealth mode reads the mode this one declares and the exclusion block it writes'
---
# Sync a project in stealth mode

# Goal
Let the user run Cardinal in a repository they do not own (an open-source contribution) with nothing of it reaching
the repository. Today `init` and `sync` write `.claude/`, `AGENTS.md`, `cardinal/`, `specs/README.md`, the seeds
(`justfile`, `ROADMAP.md`, `CHANGELOG.md`) and the CI workflow with its installer into the work tree, where `git status`
shows them and a `git add` commits them. The expected outcome: a project declared stealth gets the managed and seeded
files it needs to work, each listed in a marked block of `.git/info/exclude` so git ignores it, no CI file, and never
a file the repository already tracks overwritten.

# Findings
* The request of the user on 2026-11-30 (milestone Stealth mode in `ROADMAP.md`).
* `sync` copies every file of `files/` to the same path (SYN-1) and every seed missing from the project (SYN-4); a
  file the foreign repository tracks at one of these paths (an `AGENTS.md`, a `justfile`) would be overwritten or
  left, and a new one shows as untracked.
* `.git/info/exclude` lives in the common git directory: it is never committed and holds for every worktree of the
  clone.
* The design choice of the cut, agreed with the user on 2026-11-30: the traces stay in the work tree, excluded by
  `.git/info/exclude`, since Claude Code loads the skills and rules of a project from its work tree only.

# Approach
1. Declare the mode: `init --stealth` writes `stealth = true` in the `[cardinal]` table; `sync` reads it.
2. In stealth mode, `sync` writes a block between two mark lines in `.git/info/exclude` listing each path it writes
   (managed, seeded, `.claude/cardinal.toml`, `.claude/cardinal.lock`), rewrites the block as the set changes, and
   leaves the lines outside the block untouched; `--dry-run` reports it and writes nothing.
3. A managed or seeded path the repository tracks is a conflict (or skipped, to decide at the plan): stealth never
   writes over a file of the repository.
4. Leave out the CI workflow and `.github/install_cardinal.sh` in stealth mode (a built-in exclusion, or the
   `disabled` features of `features.toml` if one fits).
5. `check` reports a stealth path missing from the block, or tracked by git.

# Specs
* `specs/sync.md`: new SYN-n requirements for the stealth mode (declaration, exclusion block, tracked paths, no CI).

# Milestone
Stealth mode

# Resources
* `specs/sync.md` (SYN-1, SYN-4, SYN-9, SYN-59), `specs/features.md`, `docs/architecture.md` ("What is shared, and
  how"), `crates/cardinal/src/lib.rs`, `crates/cardinal/src/config.rs`, `features.toml`.
* ADR 0014 (format of the managed content), ADR 0018 (the personal file git ignores), ADR 0025 (features).

# Hints
* An older `cardinal` ignores an unknown `stealth` key and would sync the project in the open: weigh whether this
  raises `cardinal-format` and `FORMAT` (ADR 0014), and record the decision in an ADR.
* The block must survive a user's own edits of `.git/info/exclude` around it, and a linked worktree must find the
  common git directory (as SYN-21 does for the hooks).
