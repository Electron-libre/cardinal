# 0039. The steering UI may run its sessions in the background of Claude Code

Status: Accepted
Date: 2026-12-03

## Context
ADR 0031 drives zellij from outside to open, find and close the sessions of `cardinal-ui`; the user wants to do without
it. Claude Code 2.1.335 has background sessions (`--bg`, `agents --json`, `attach`, `stop`), tried on 2026-12-03 (the
findings of `issues/done/run_the_sessions_of_the_ui_without_zellij.md`): the hooks run as in an interactive session, so the
lock and the wait mark hold; after about an hour idle the process is stopped with no `SessionEnd`, and `attach` resumes
it. Agent view is a research preview. Driving Zed was ruled out: it opens no terminal from outside.

## Decision
`cardinal-ui` gets a second way to run its sessions behind the interface the zellij calls move to
(`specs/steering-ui-background.md`). The mode is personal: `ui_sessions` in `.claude/cardinal.local.toml` (ADR 0018)
of the main worktree, since the copy `worktree open` makes would outlive a change; zellij stays the default, an unknown
value an error. The lock, the claim and the wait mark do not depend on the mode, so going back is the setting alone.
Only `claude agents --json` is read, never the files of Claude Code. The terminal is handed to `claude attach` (ADR 0034).

## Consequences
The mode is experimental and follows a preview: a change of the JSON breaks it, not the zellij mode. ADR 0031 holds and
is superseded only once zellij is removed. A session asleep leaves a stale lock another session may take.
