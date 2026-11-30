---
id: SCR
status: accepted
adrs: [0005, 0025, 0036]
---

# Scratch directory of a session

## Intent

The agent writes scratch files (measures, smoke runs, logs, browser profiles, copies of a repository) and seldom
removes them; across sessions they fill the temporary directory of the machine until unrelated commands fail. Each
session gets one scratch directory, the scratchpad Claude Code names in its system prompt when it has one, which its
`mktemp`, `tempfile` and `tmpdir()` use with no change of habit, removed when the session ends.

## Requirements

### Behaviour

- **SCR-1** (deterministic) `cardinal run session-scratch start`, run as a `SessionStart` hook, when its input has no `scratchpad_dir` (SCR-11), must create the directory `claude-scratch-<session_id>` (the `session_id` of its input) in the temporary directory of SCR-6, readable by its owner only, and append to the file named by `CLAUDE_ENV_FILE` the line `export TMPDIR='<that directory>'`, so the `Bash` commands of the session write their temporary files in it.
- **SCR-2** (deterministic) `cardinal run session-scratch end`, run as a `SessionEnd` hook, must remove the directory of the `session_id` of its input with all it holds, and the absolute `scratchpad_dir` of its input when it is a directory (not a symbolic link) holding the `.cardinal-session` of SCR-7, unless it holds a file named `cardinal-keep` (SCR-5); the `.cardinal-session` goes last, so a removal cut short leaves a directory the sweep of SCR-3 still removes.
- **SCR-3** (deterministic) `start` must also remove each other directory `claude-scratch-<id>` of the temporary directory whose recorded process (SCR-7) no longer runs, or that records none, and that nothing in it changed for 24 hours (its own modification time and that of each entry it holds), so the directory of a session killed before its `SessionEnd` goes; given a `scratchpad_dir` (SCR-11), the sweep also covers, the same way, each directory `<root>/<project>/<id>/scratchpad` that holds a `.cardinal-session`, `<root>` being the directory three levels above that `scratchpad_dir`, removing the `scratchpad` directory only; never a directory that holds `cardinal-keep`, nor one whose process runs, nor a scratchpad without `.cardinal-session` (one Cardinal never exported).
- **SCR-4** (deterministic) `start` and `end` must exit 0 and print nothing whatever happens: an unreadable input, a missing `session_id` or one holding a character other than an ASCII letter, a digit, `-` or `_`, an unset `CLAUDE_ENV_FILE` or `CLAUDE_PID` (for `start`: no directory is created, since the sweep could not tell its session alive), a directory that cannot be created, read or removed (left as is), or a directory of the session that already exists and is not a directory of the user readable by them only (a symbolic link included: nothing exported), so that a broken hook never blocks a session.
- **SCR-5** (deterministic) A directory holding a file named `cardinal-keep` must be left in place by `end` and by the sweep of SCR-3, so an artefact the user wants to read after the session survives it.

### Contract

- **SCR-6** (deterministic) The temporary directory must be the one of the hook's environment (`TMPDIR`, else `/tmp`); when its own name starts with `claude-scratch-` (a session started from the `Bash` of another one), its parent instead, so no scratch directory is created inside another; a relative one (an empty `TMPDIR`) creates nothing.
- **SCR-7** (deterministic) `start` must write the process of the session (`CLAUDE_PID`) to the file `.cardinal-session` of the directory it exports, replacing the one a former start of the same session (a resumed session) wrote; the directory and the files it already holds are kept.
- **SCR-8** (deterministic) The managed entries of `.claude/settings.json` (`entries/.claude/settings.json` of the source, SYN-29) must hold `cardinal run session-scratch start` as a `SessionStart` hook and `cardinal run session-scratch end` as a `SessionEnd` hook.
- **SCR-9** (deterministic) withdrawn: the rule `.claude/rules/scratch-files.md` is dropped, the system prompt of Claude Code names the scratchpad and `TMPDIR` points at it (SCR-11, ADR 0036).
- **SCR-10** (deterministic) The source of Cardinal must declare the feature `session-scratch` (`features.toml`, specs/features.md), made of the two hook entries of SCR-8 and no file, with no `needs`.
- **SCR-11** (deterministic) When the input of `start` has an absolute `scratchpad_dir` (the scratchpad Claude Code names in its system prompt), `start` must create it readable by its owner only when it is missing (the end of the former session removed it, `/clear`), and when it is then a directory of the user readable by them only (not a symbolic link), export it as `TMPDIR` in the env file and record its process in it (SCR-7) instead of creating `claude-scratch-<session_id>`; a `scratchpad_dir` that is relative or fails one of these checks gets no record, and `start` falls back to the directory of SCR-1.

## Scenarios

- **SCR-H1** (happy; SCR-1, SCR-7, SCR-2) Given a session `s` starting with `CLAUDE_ENV_FILE` set, when its start
  hook runs, then `<tmp>/claude-scratch-s` exists and the env file exports it as `TMPDIR`; when the session ends, the
  directory and the files written in it are gone.
- **SCR-H2** (happy; SCR-5) Given a session that created `$TMPDIR/cardinal-keep` next to a report, when it ends, then
  the directory and the report are still there.

- **SCR-H3** (happy; SCR-11, SCR-2) Given an interactive session `s` whose input names the scratchpad `p`, when its
  start hook runs, then the env file exports `p` as `TMPDIR` and no `claude-scratch-s` is created; when the session
  ends, `p` and the files written in it are gone.
- (SCR-3) Given `claude-scratch-a`, recording a process that no longer runs and unchanged for two days, and
  `claude-scratch-b`, recording a process that runs and unchanged for two days, when session `c` starts, then `a` is
  removed and `b` kept; `a` changed an hour ago is kept too.
- (SCR-3, SCR-5) Given `claude-scratch-a` of a dead process, unchanged for two days and holding `cardinal-keep`, when a
  session starts, then it is kept.
- (SCR-3) Given a directory `claude-scratch-a` with no `.cardinal-session`, unchanged for two days, when a session
  starts, then it is removed; a file `claude-scratch-x` that is no directory is left.
- (SCR-4) Given an input whose `session_id` is `../x`, when `start` or `end` runs, then nothing is created nor
  removed and the exit code is 0.
- (SCR-4) Given no `CLAUDE_ENV_FILE`, or no `CLAUDE_PID`, when `start` runs, then no directory is created and the exit code is 0.
- (SCR-4) Given a symbolic link `<tmp>/claude-scratch-s` to a directory, or a directory of that name readable by others, when `s` starts, then nothing is exported.
- (SCR-6) Given an empty `TMPDIR`, when a session starts, then nothing is created in the directory of the hook.
- (SCR-6) Given `TMPDIR` set to `/t/claude-scratch-p`, when session `s` starts, then its directory is
  `/t/claude-scratch-s`.
- (SCR-3, SCR-11) Given a scratchpad `<root>/p/a/scratchpad` recording a dead process and unchanged for two days, and
  `<root>/p/b/scratchpad` with no `.cardinal-session`, when a session whose scratchpad is `<root>/p/c/scratchpad`
  starts, then the first `scratchpad` is removed, its parent `<root>/p/a` kept, and the second left.
- (SCR-11) Given a `scratchpad_dir` that is relative, a symbolic link or readable by others, when session `s` starts,
  then `claude-scratch-s` is exported instead and the scratchpad holds no `.cardinal-session`.
- (SCR-11) Given a `scratchpad_dir` that is missing, when `start` runs, then it is created readable by its owner only
  and exported.
- (SCR-2) Given a scratchpad whose mode the agent changed to 0755, when `end` runs, then it is removed; given one
  holding a file `end` cannot remove, then its `.cardinal-session` is still there.
- (SCR-2) Given a `scratchpad_dir` with no `.cardinal-session`, when `end` runs, then it is left.
- (SCR-7) Given a directory of session `s` holding `out.log`, when `s` starts again (resumed) from process `q`, then
  `out.log` is kept and `.cardinal-session` names `q`.

## Non-goals

- Moving the temporary files the hooks or Claude Code itself write: `CLAUDE_ENV_FILE` reaches the `Bash` commands only.
- A path the agent writes to literally (`/tmp/<name>`): the system prompt of Claude Code asks for the scratchpad and
  `rule-breaches` measures it (BRE-24); a hint hook on such a command waits for the measure to show the rule is not enough.
- Removing a directory of another user, nor one the sweep cannot read: left as is.
- A size quota of the scratch directory, or a removal of the files before the session ends.
- A process id reused after the session died, and platforms where `kill -0` cannot test a process.
- A session started from the `Bash` of another one with a scratchpad (`claude -p`, which has none) creates its
  directory inside that scratchpad, removed with it.
