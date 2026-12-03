---
priority: medium
why: 'drops a dependency of the UI the user wants gone; zellij works meanwhile, so nothing waits for it'
---
# Run the sessions of the UI without zellij

# Goal

`cardinal-ui` starts, finds and ends its sessions through zellij, a dependency the user wants to do without. The
background sessions of Claude Code (`claude --bg`, `claude attach`, `claude agents --json`, `claude stop`) cover that
need. Add them as a second way to run the sessions, chosen by a setting, with zellij as the default: the user tries it,
and goes back by changing the setting alone, with no revert, no migration and no session lost.

Out of scope: making it the default and removing zellij, a later issue once the user judges it stable.

# Findings

Trial of 2026-12-03 in a disposable clone with a linked worktree, Claude Code 2.1.335, three Haiku sessions:

* Trust: `--bg` in a repository never trusted exits 1 with `Workspace not trusted. Run claude in <dir> once and accept
  the trust prompt, then retry.`; after the main checkout was trusted, no prompt appeared in its linked worktree.
* A session started in a linked worktree edited it in place and opened no worktree. In the main checkout,
  `--settings` with `worktree.bgIsolation` set to `none` made it edit in place too.
* The hooks ran with the process of the session as `CLAUDE_PID`: lock and wait mark were written as for an interactive
  session; an open question reads `state: blocked`, `status: waiting`, `waitingFor: input needed`.
* `claude stop` fires `SessionEnd`: lock and mark are deleted. The session stays listed by `claude agents --json --all`,
  with no `pid`.
* After about an hour idle (last turn 18:01:32, process gone by 19:02:52), the supervisor stops the process with no
  `SessionEnd`: the lock (dead process) and the mark stay. The UI ignores the mark of a dead session
  (`crates/cardinal-ui/src/source.rs`), so it would show the session as ended.
* `claude attach <id>` on a session stopped either way resumes the same session id in a new process (`SessionStart`,
  `source: resume`), which takes the lock again and keeps the hooks given by `--settings`. `Ctrl+Z` gives the terminal
  back and the session keeps running.
* `state` reads `done` for a finished turn, process alive or not: only `pid` tells them apart.
* No `zed` command opens a terminal (`zed --help`, 1.31.0): driving Zed instead was ruled out.

Documented by Claude Code, not tried: agent view is a research preview; an attached session is always fullscreen; a
short request to a Haiku-class model summarizes the row at each end of turn; a session in a worktree that already
existed asks before it commits.

Not tried: a whole issue (claim, commits), a reboot, `attach` by hand in a Zed terminal.

# Approach

1. Put the calls of `zellij.rs`, `start.rs`, `skill_tab.rs`, `end.rs` and `source.rs` behind one interface (open a
   session, list them, end one) with no change of behaviour: zellij is its first implementation.
2. The setting, zellij by default and read per person so a project imposes nothing: a key of the `[project]` table of
   `.claude/cardinal.local.toml`, an environment variable like `CARDINAL_UI_ZELLIJ`, or both. An unknown value is an
   error, never a silent default.
3. The background implementation: `claude --bg --name <stem> <message>` in the worktree (with `bgIsolation` `none` in
   the main one), `claude agents --json --all` filtered by name and `cwd`, `claude stop <id>`, each bounded in time as
   SUZ-4 bounds zellij.
4. A key that hands the terminal to `claude attach <id>` (`hand_over`, ADR 0034), also the way out of a session asleep
   after an hour: shown as such, `s` attaches to it and starts no second one.
5. Going back with sessions open: the UI in one mode still shows a live session of the other (its lock and claim do not
   depend on the mode) and ends it as SUE-4 does for a session with no pane; `s` refuses to start a second session on an
   issue whose session is asleep, and says how to attach to it.
6. State in the docs that the mode is experimental, how to turn it on and how to go back.

Estimate: 300 to 500 lines of code outside the tests, about 2,500 with tests, specs and docs, 5 deliverables.

# Specs

* A new spec of the background sessions, and of the setting.
* `specs/steering-ui-actions.md`, `specs/steering-ui-end.md`, `specs/steering-ui-merge.md`,
  `specs/steering-ui-review.md`, `specs/steering-ui-queue.md`: what depends on a tab, per mode.
* `specs/steering-ui-zellij.md` stays as it is: it holds in the zellij mode.

# Milestone

A steering UI to command

# Resources

* ADR 0031 (zellij driven from outside; a later multiplexer needs another way to open a tab), 0034 (the terminal handed
  over), 0035 (lean on Claude Code). A new ADR records the second way; it supersedes 0031 only when zellij is removed.
* `crates/cardinal-ui/src/zellij.rs`, `start.rs`, `skill_tab.rs`, `end.rs`, `source.rs`, `terminal.rs`, `bounded.rs`.
* `specs/workspace-lock.md`, `specs/session-wait.md`, `docs/steering-ui.md`.
* <https://code.claude.com/docs/en/agent-view.md>

# Hints

* The lock of a session asleep names a dead process, so it is stale and another session may take it (WSL-1): say in the
  spec whether that is accepted.
* The files under the jobs directory of Claude Code are no stable interface: read `claude agents --json` only.
* The tests of the zellij mode must pass unchanged: they prove the way back.
