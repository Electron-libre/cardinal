---
priority: medium
why: 'The user moved to the desktop app, which covers a part of the harness; turning off each piece by name takes knowing them all.'
---
# Choose the features by a usage profile

# Goal
Cardinal is tuned for sessions driven from a terminal. A project names how it is used (`desktop`, `terminal` or `team`)
and gets the features that fit, and the content that repeats what Claude Code does by itself is removed. The expected
outcome: less context and fewer hook calls and refusals in the desktop app, with nothing lost in the terminal.

# Findings
Transcripts of one project, 225 desktop sessions from 2026-12-07 to 2026-12-22, unless said otherwise:

* 175 sessions run in a worktree the desktop app created.
* `workspace-lock` refused 11 calls in 6 sessions; the user contested one: no other session was running.
* `session-wait` writes a mark only `cardinal-ui` reads, by a hook on each tool call.
* `read-hint`: Claude Code now pages the read of a large file and saves a large output to a file.
* `no-ai-attribution`: no breach in 716 sessions of all projects; the setting `attribution` of Claude Code removes the
  trailers at their source, and this repository already sets it.
* `user-language`: 73 of 760 sessions of all projects breach it; Claude Code has a `language` setting, never tried here.
* `review-pull-request`: 3 uses; `/code-review` takes a pull request number. `audit-code`: 1 use; `audit-instructions`
  and `evaluate-harness`: none in the desktop sessions.
* No project turns off any feature today.

# Approach
1. A key `profile` in the `[cardinal]` table, declared in `features.toml` as a list of features to turn off; `disabled`
   and a way to turn one back on apply over it. No profile: today's behaviour.
2. `desktop` turns off `workspace-lock`, `session-wait` and `read-hint`. What `terminal` and `team` hold is to be
   settled with the user.
3. Skills kept for rare use (`audit-code`, `audit-instructions`, `evaluate-harness`): off by default outside this
   repository, or `disable-model-invocation`, which takes their description out of the context. `audit-code` belongs to
   no feature yet.
4. Duplicates: drop `read-hint` and `review-pull-request` (`merge-pull-request` runs its step 1, to be moved there);
   replace the rule `no-ai-attribution` by the setting, its check kept; try `language` on one project before touching
   the rule and its hook.

One deliverable per point, so that a regression points at its cause.

# Specs
* `specs/features.md`: adds the profile, amends FEA-12, FEA-27.
* `specs/sync.md`: the setting `attribution`, if `sync` manages it.
* `specs/read-hint.md`: withdrawn if the hook is dropped.

# Resources
* `features.toml`, `crates/cardinal/src/features.rs`, `entries/.claude/settings.json`, `seed/`
* `docs/adr/0025-*.md`, `docs/adr/0035-*.md`, `docs/adr/0037-*.md`

# Hints
* ADR 0035 and 0037 already weighed each part against Claude Code, on 2026-11-30, before the move to the desktop app:
  only the new facts above reopen them.
* An older `cardinal` that ignores `profile` would sync too much: check whether the format must be raised (ADR 0014).
* A plugin was considered to ship the harness: it loads no root `CLAUDE.md`, and shipping permissions is undocumented.
