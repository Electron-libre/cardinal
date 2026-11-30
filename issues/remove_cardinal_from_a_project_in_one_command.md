---
priority: high
depends_on: [sync_a_project_in_stealth_mode, keep_the_managed_entries_in_the_local_settings_in_stealth_mode]
why: 'the goal of the milestone asks that every trace be removable in one command, which no command does today'
---
# Remove Cardinal from a project in one command

# Goal
Once a contribution is done, the user wants the clone back as the repository has it. Today nothing removes what `sync`
wrote: the managed files, the seeds, the entries of the settings, the native gate, the configuration and the lock are
removed by hand. The expected outcome: one command (e.g. `cardinal remove`) removes every trace Cardinal left in the
project, reports each removal, and keeps what the user changed.

# Findings
* The lock records each managed file and entry (SYN-30); SYN-60 already removes the gate and gives a chained
  `pre-commit.user` back.
* The goal of the milestone Stealth mode: "every trace stays local to the clone ..., removable in one command".

# Approach
1. A command that deletes the managed files unchanged since the sync, removes the managed entries of the settings
   (the local file in stealth mode), the gate (as SYN-60), the exclusion block, then the lock and the configuration;
   `--dry-run` reports and writes nothing.
2. The seeds and the files the agent wrote (`issues/`, `specs/`, `ROADMAP.md`): kept, listed, or removed on a flag,
   to decide at the plan (they may hold the user's notes).
3. A managed file modified locally is kept and reported, as SYN-5 does.
4. Decide whether the command works only in stealth mode or for any project.

# Specs
* `specs/sync.md` or a new `specs/remove.md`: the requirements of the removal.

# Milestone
Stealth mode

# Resources
* `specs/sync.md` (SYN-5, SYN-30, SYN-31, SYN-60), `crates/cardinal/src/main.rs`, `crates/cardinal/src/gate.rs`,
  `crates/cardinal/src/lock.rs`.
