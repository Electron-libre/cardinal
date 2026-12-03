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

* `specs/steering-ui-background.md` (SUB): the background sessions and the setting.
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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-03

## Understanding
A second way to run the UI sessions, `claude --bg`, chosen by a personal setting; zellij stays the default and its tests
pass unchanged. Out of scope: changing the default, removing zellij.
The spec keeps the per-mode rules in SUB; the other specs only point to it.

## Plan
1. [x] Interface: `sessions.rs` holds open, running and end, zellij its first implementation, no change of behaviour (spec and ADR drafts committed here); verified by the zellij tests unchanged; about 350 lines of code and 220 of specs. Makes true nothing new. (autonomous)
2. [x] Setting and start: `sessions/mode.rs` and `background.rs` (start, list, bounds), the starts and the keys offered; gathers first, in a disposable clone, whether `--bg` survives the kill of its process group; verified by `tests/background_start.rs` with a fake `claude`; about 800 lines; makes true SUB-1, SUB-2, SUB-6 to SUB-8, SUB-10, SUB-13, SUB-15, SUB-16, SUB-H1. (autonomous)
3. [x] End: `claude stop` in the steps of SUE-4, for `e`, `E`, `f` and `w`; gathers first whether `SIGHUP` ends a background session for good; verified by `tests/background_end.rs`; about 400 lines; makes true SUB-5, SUB-14, SUB-H2. (autonomous)
4. [x] Asleep and attach: the list at the read, `asleep`, `Enter`, `s` on a session asleep, the refusal of `--start`; a module `attach.rs`; gathers first, in a pty, that `Ctrl+Z` makes `claude attach` exit; verified by `tests/background_attach.rs` and internal tests of the keys; about 800 lines; makes true SUB-3, SUB-4, SUB-9, SUB-11, SUB-12, SUB-H3, STU-3. (autonomous)
5. [x] Docs: `docs/steering-ui.md`, `docs/architecture.md`, README: experimental, how to turn it on and go back; verified by `just check`; about 120 lines. (autonomous)
6. [x] The `high` review of the whole issue and its fixes; verified by `tests/background_attach.rs` and the tests of `attach.rs`. (autonomous)

Total about 2,700 lines. No file planned passes 800 lines: new code goes in the modules named, `source.rs` (661) and `help.rs` (666) get a few lines.

## Decisions
- Mode: autonomous
- Base commit: 6cb3e448eb1b22b893f0a356c568ec53fe4d607c
- Setting: the key `ui_sessions` of the personal file only, no environment variable.
- Attach key: `Enter`.
- The stale lock of a session asleep is accepted (WSL-1): another session may take the worktree.
- A skill session asleep never blocks a new one; only a running one does.
- Trial of 2026-12-03 (2.1.335, two Haiku sessions in a disposable trusted clone): `--bg` answers in 0.6 s, its daemon runs in a session of its own; `SIGHUP` ends a background session for good (not started again within 20 s); `Ctrl+Z` makes `claude attach` exit 0, it is not suspended. SUB stays as validated.

## Summaries

1. done: the zellij calls of the starts and the ends sit behind the trait `Sessions` (`sessions.rs`, `sessions/tabs.rs`). red: none, no behaviour changed: the zellij tests pass unchanged. Code review: no findings (it read the diff of `crates/` only; the specs and docs were reread by the agent). Not verified: nothing. Decisions needed: none.
2. done: the setting `ui_sessions`, the starts by `claude --bg` and their refusals. red: SUB-1, SUB-2, SUB-6, SUB-7, SUB-8, SUB-10, SUB-13, SUB-15, SUB-16, SUB-H1: `start needs zellij: run cardinal-ui in a zellij session` (the tests were written after the code; seen red with the setting not read, all 10 failing). Checks: tests, lint, specs green. Not verified: a real `claude --bg` (the disposable clone is not trusted by Claude Code, the user must accept the prompt): the gather of this deliverable was not run before it; run since, its result is in Decisions. Decisions needed: none here. Code review: 2 findings. `Background::end` ends nothing yet: no change, `end.rs` sends `SIGHUP` to the live session of the lock and waits for it before `worktree close`, and deliverable 3 replaces it. A `main_worktree` that fails leaves `bgIsolation` out: not fixed, every start in the main worktree has just read it with the same call (`free_main_worktree`).
3. done: the ends stop the background sessions of the issue (`claude stop`), else `SIGHUP`. red: SUB-14: `left: "worktree close\n" right: "claude agents --json --all\nclaude stop s1\nworktree close\n"`; SUB-5, SUB-2 and SUB-H2 passed before the code (the way back was already true). Not verified: the UI itself against a real background session. Decisions needed: none. Code review: 2 findings. A list that cannot be read counts as no session: not fixed, SUB-14 says so, as SUE-4 says of a `list-panes` that fails. An entry with no `id` or `sessionId` is dropped: not fixed, every background entry read on this machine (7, two of them seconds old) has both.
4. done: `asleep` in the rows, `Enter` and `s` attach, the refusal of `--start` in either mode. red: SUB-4, SUB-12: `claimed in …, session ended` in place of `session asleep`, `left: Some(0) right: Some(1)` on `--start`; SUB-9, SUB-10, STU-3 and the zellij half of SUB-12 passed before the code (no call was made yet); the internal tests of SUB-3, SUB-11, SUB-H3 were written with the code, not seen red. Verified by hand on a real session in a pty (Claude Code 2.1.335): `--audit` starts it, a second is refused (by the lock), `Enter` draws it, `Ctrl+Z` gives the screen back. Not verified: a session asleep after an hour, attached from the UI; a reboot; a whole issue. Decisions needed: none. Fixtures of the unit tests gained the field `asleep`, no assertion changed. Code review: 1 finding, fixed (the session of a lock reads `asleep` only in its own directory, as `attach` looks for it; a test case covers it). `screen.rs` stays over the file limit (808 before, 810): one field of the view.
5. done: the pages name the setting, how to turn it on and go back, and that it is experimental; ADR 0039 accepted. red: none, no test. Not verified: the captures of `docs/images/` show the zellij mode, unchanged. Code review: no findings. Decisions needed: none.
6. done: the `high` review of the issue, 10 findings. Fixed: an entry with no name is kept (seen on this machine); a claim and a resume also find the session its lock names; `s` attaches to the session asleep itself, and refuses while another works in the worktree (SUA-5); a resume is refused next to a running session of the issue; `Enter` lists from the project, not from a directory gone; the list is kept 10 s between the reads (0.13 s of CPU per call); `w in zellij` left out in the background mode. Not fixed: `Enter` may block the screen up to 5 s, the bound SUB-10 sets as SUZ-2 does for zellij, 0.13 s measured; the SIGPIPE of a process `--bg` leaves behind: the real daemon runs in a session of its own and went on after the UI exited (trial); not filed: neither was met. Amended in SUB: SUB-4, SUB-9, SUB-12, SUB-13 (the conditions above). red: SUB-12: `--start` `left: Some(0) right: Some(1)` next to a running session; SUB-4: `session asleep` absent for a renamed session; the unit test of `attach.rs` was written with the code, not seen red. Code review: no findings. Not verified: as deliverable 4. Decisions needed: none.
- Side effect: a background session `8a7bdd26` (20:46, ended) is listed in this worktree, probably started by `claude --bg --help` at the preparation; left as is, `claude rm` may remove the worktree.
