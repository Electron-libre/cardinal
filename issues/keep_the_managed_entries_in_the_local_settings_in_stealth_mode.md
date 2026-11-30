---
priority: high
depends_on: [sync_a_project_in_stealth_mode]
why: 'a foreign repository often tracks its own .claude/settings.json: without this, the hooks and rules of Cardinal are committed with it or not installed at all'
---
# Keep the managed entries in the local settings in stealth mode

# Goal
`sync` merges the hooks and the allow, ask and deny rules of Cardinal into the project's `.claude/settings.json`
(SYN-29), a shared file a repository may already track. In stealth mode, an edit there would show in `git status` and
could be committed; excluding it is not possible once tracked. The expected outcome: in stealth mode the managed
entries go to `.claude/settings.local.json`, the personal settings Claude Code reads and git does not share, and
`check` and the warnings judge that file.

# Findings
* SYN-29 to SYN-36 write and read `.claude/settings.json` only; SYN-24 to SYN-26 warn about that file; the seed
  `seed/.claude/settings.json` is copied when it is missing.
* Claude Code reads `.claude/settings.local.json` besides `.claude/settings.json` (the non-goal of `specs/sync.md` on
  "a separate settings file" names it).

# Approach
1. In stealth mode, the target of SYN-29 to SYN-36 is `.claude/settings.local.json`: created when missing, its other
   keys kept as the user wrote them; the seeded `.claude/settings.json` is not copied.
2. `check` and the warnings of SYN-24 to SYN-27 read the local file in stealth mode.
3. The local file is listed in the exclusion block of `sync_a_project_in_stealth_mode` when git does not already
   ignore it.

# Specs
* `specs/sync.md`: amend SYN-24 to SYN-36 or add a SYN-n naming the settings file of the stealth mode.

# Milestone
Stealth mode

# Resources
* `specs/sync.md` (SYN-24 to SYN-36), `crates/cardinal/src/settings.rs`, `crates/cardinal/src/entries.rs`,
  `entries/.claude/settings.json`.

# Hints
* A tracked `.claude/settings.json` of the repository may hold hooks or deny rules of its own: Claude Code merges both
  files, so a managed entry must not depend on being in the shared one.
