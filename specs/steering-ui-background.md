---
id: SUB
status: accepted
adrs: [0031, 0034, 0035, 0039]
---

# Steering UI background sessions

## Intent

A second way for `cardinal-ui` (STU) to run its sessions, as background sessions of Claude Code instead of zellij tabs,
chosen by a personal setting that the user turns on and off with no session lost.

## Requirements

### Behaviour

- **SUB-1** (deterministic) With the setting of SUB-6 on `background`, the actions that open a zellij tab (SUA-1, SUA-4, SUA-16, SUA-19, SUA-23, SUR-1, SUM-7) must start the same `claude`, with the same first message in the same directory, as a background session named as that tab, in or outside a zellij session, under every other condition and refusal of their requirements.
- **SUB-2** (deterministic) With no setting, or on `zellij`, `cardinal-ui` must act as SUA, SUE, SUM, SUR and SUZ say, but for the refusal of SUB-12.
- **SUB-3** (deterministic) In the background mode, the key `Enter` on an issue of the queue a claim takes, or on a worktree, must give the terminal to `claude attach` on the background session of that worktree (SUB-11), running or asleep, and draw the screen again as SUD-1 says once it exits, the session going on.
- **SUB-4** (deterministic) In the background mode, a session whose process ended and that Claude Code can reopen must read `asleep` where the screen says `ended` (the claim of its issue, its worktree), and `s` on its issue attach to it as SUB-3 does, opening no second session (refused as SUA-5 says while another session works in its worktree).
- **SUB-5** (deterministic) In either mode, a running session started in the other must show as any session does (STU-7, STU-13) and be ended by `e`, `E`, `f` and `w` under their own conditions.

### Contract

- **SUB-6** (deterministic) The mode must be the string `ui_sessions` of the `[project]` table of `.claude/cardinal.local.toml` of the main worktree (the root of STU-5 in a bare repository), `"zellij"` or `"background"`, read once when `cardinal-ui` starts, `zellij` when the file, the table or the key is missing; never read from `.claude/cardinal.toml` nor from the copy of a linked worktree.
- **SUB-7** (deterministic) A `ui_sessions` with another value, or a file that cannot be read or parsed, must stop `cardinal-ui`, with any argument of its usage, before it reads or changes the project: exit 1 and on stderr `cardinal-ui: .claude/cardinal.local.toml: ` then `ui_sessions: <value>, not "zellij" nor "background"` or the error.
- **SUB-8** (deterministic) The session of SUB-1 must be started with `claude --bg --name <tab name> <first message>` run in its directory, `--settings '{"worktree":{"bgIsolation":"none"}}'` before the message when that directory is the main worktree; `claude` is the program `CARDINAL_UI_CLAUDE` names, else `claude` on the `PATH`.
- **SUB-9** (deterministic) The background sessions must be read only from `claude agents --json --all`, as its entries whose `kind` is `background`, each with its `id`, `sessionId`, `name`, `cwd` and `startedAt`, running when it has a `pid` and asleep when it has none, its `cwd` compared with symlinks resolved; the read of STU-2 runs it in the background mode only, and only when a `working` claim or a lock names a session that ended, again only once those sessions changed or 10 seconds passed.
- **SUB-10** (deterministic) Each `claude` call of the UI but the `attach` must be bounded in time: 5 seconds for `agents` and `stop`, 30 seconds for `--bg`, then killed and failed with `<command>: no answer after <n> s`; the processes a `--bg` that answered leaves behind keep running.
- **SUB-11** (deterministic) The session `Enter` attaches to must be, among the background sessions whose `cwd` is the worktree (that of the claim, for an issue), the one the lock of the worktree names, else the newest running one, else the newest asleep, run as `claude attach <id>`; with none, or outside the background mode, the status line says why (`no background session in <path>`, `Enter attaches to a background session: set ui_sessions to "background"`, `Enter acts on a taken issue or a worktree`); it acts during a task (SUD-8) and reports an exit code as SUD-7 does.
- **SUB-12** (deterministic) In either mode, `cardinal-ui --start <stem>`, and `s` in the zellij mode, on an issue whose `working` claim names a session that ended must open nothing and fail with `<stem>: session asleep: claude attach <id>` when a background session named `<stem>`, or the one the lock of the worktree names, is asleep in the worktree of the claim; in the zellij mode a list that cannot be read counts as no such session.
- **SUB-13** (deterministic) In the background mode, the refusals that read the panes of a tab (SUA-11, SUA-17, SUA-20, SUA-24, SUR-2, SUM-7) must read instead whether a background session of the name of that tab runs in the same directory, as the resume of SUA-1 does for `<stem>`, their lines saying `a session <name> is already running`; a list that cannot be read starts nothing, with its line.
- **SUB-14** (deterministic) In the background mode, the steps of SUE-4 (SUM-4 and SUR-3 included) must, in place of closing tabs and panes, run `claude stop <id>` on each running background session of that worktree named `<stem>`, `review-<stem>` or `merge-<stem>`, or that the lock names, each named `stopped session <name>` in what the end did, send `SIGHUP` only when none of them was the session the lock names, then go on as SUE-4 says; a list that cannot be read counts as no session, a `stop` that fails ends it there.
- **SUB-15** (deterministic) In the background mode the keys offered in a zellij session only (SUA-15, SUP-1, SUM-7) must be offered everywhere, and the UI run no `zellij`, so no issue shows `tab` (STU-10).
- **SUB-16** (deterministic) A `claude --bg` that exits non-zero must fail the start with its command, its exit code and the first line of its stderr, an opened worktree left open as SUA-5 says.

## Scenarios

- **SUB-H1** (happy; SUB-1, SUB-6, SUB-8) Given `ui_sessions = "background"`, no zellij and a ready issue `foo`, when
  the user presses `s`, then its worktree opens and `claude --bg --name foo "/issue-workflow issues/foo.md"` runs in it.
- **SUB-H2** (happy; SUB-2, SUB-5, SUB-14) Given a background session at `foo` waiting for the user, its issue merged,
  and the setting removed since, when the user presses `e` on its worktree, then the session gets `SIGHUP`, ends, and
  the worktree is removed.
- **SUB-H3** (happy; SUB-3, SUB-4, SUB-11) Given the session of `foo` stopped after an hour idle, when the screen
  reads it, then the issue reads `session asleep`, and `s` or `Enter` runs `claude attach <id>` in the terminal.
- (SUB-6) Given a linked worktree whose copy says `zellij` and a main worktree that says `background`, then the mode is
  `background` in both.
- (SUB-7) Given `ui_sessions = "tmux"`, when `cardinal-ui --print` runs, then it exits 1 naming `tmux` and runs neither
  `cardinal` nor `zellij`; given `ui_sessions = 1` or a file that is not TOML, then it exits 1 too.
- (SUB-9) Given an interactive session, or a background one of the same name in another directory, then neither counts.
- (SUB-9) Given every lock and claim naming a running session, when the screen reads, then it runs no `claude`.
- (SUB-10) Given a `claude agents` that never answers, then a read ends after 5 seconds and says `ended`, not `asleep`.
- (SUB-10) Given a `claude --bg` that answers and leaves a process holding its output, then the start ends at once and
  that process still runs.
- (SUB-12) Given the zellij mode and no `claude` on the `PATH`, when `s` resumes an ended session, then its tab opens.
- (SUB-13) Given a `release` session asleep in the main worktree, when the user presses `v`, then a new one starts.
- (SUB-14) Given a running session started by hand, then the end sends it `SIGHUP` and runs no `claude stop`.
- (SUB-14) Given a running review `review-foo` and a lock naming another session, then the end stops the review, then
  sends `SIGHUP` to the session of the lock.
- (SUB-16) Given a repository never trusted, then the start fails with `Workspace not trusted. …`.

## Non-goals

- Making the background mode the default, or removing zellij.
- Moving a session from one mode to the other: each stays where it was started.
- Removing a session from the list of Claude Code (`claude rm`, which may remove a worktree).
- Keeping the lock of a session asleep: its process is dead, so another session takes the worktree (WSL-1); one
  attached again takes the lock back or has its commands refused.
