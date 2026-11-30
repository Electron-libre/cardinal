# 0036. The scratch directory of a session is the scratchpad of Claude Code

Status: Accepted
Date: 2026-11-30

## Context
ADR 0035 found two scratch directories per session: the scratchpad the system prompt of Claude Code names
(`/tmp/claude-<uid>/<project>/<session id>/scratchpad`) and `$TMPDIR`, the `claude-scratch-<session id>` directory
the hook `session-scratch` creates and the rule `scratch-files` asks for. `scratch-outside-tmpdir` (BRE-24) was
breached in 564 of 962 sessions, a write to the scratchpad counting as one. Checked against Claude Code 2.1.332:

- the interactive session creates the scratchpad before its `SessionStart` hooks and names it in the hook input
  (`scratchpad_dir`); it does not export it to the `Bash` commands, and leaves it in place when the session ends;
- a headless session (`claude -p`: CI, `just replay`) has none, and no `scratchpad_dir`.

## Decision
The hook stays and points `TMPDIR` at the scratchpad when its input names one, so `mktemp` and the system prompt
agree on one directory; it makes the scratchpad again when missing (after `/clear`, the end of the former session
removed it); with none, or one it cannot use, it creates `claude-scratch-<session id>` as before. It removes the scratchpad it
exported when the session ends and sweeps those of dead sessions it marked. The rule `scratch-files` is dropped: the
system prompt says where to write. BRE-24 accepts a write in the scratchpad of a session.

## Consequences
One directory per interactive session, removed at its end, which Claude Code alone does not do. A headless session
keeps the hook's directory with no rule naming it: its `mktemp` still lands there, a literal `/tmp/<name>` is still
measured by BRE-24. The hook depends on the field `scratchpad_dir` of the hook input, which Claude Code does not
document: when it disappears, the hook falls back to its own directory and the two directories come back.
