---
id: SUR
status: accepted
adrs: [0022, 0030, 0038]
---

# Steering UI review

## Intent

The key `w` and the flag `--review` of `cardinal-ui` (STU) start the review of the open pull request of an issue
closed on its branch: a session of `skill:review-pull-request` in the worktree of that branch, whose merge then waits
for the user in the same tab.

## Requirements

### Behaviour

- **SUR-1** (deterministic) In a zellij session, the key `w` on the issue selected in the queue, when a claim in the state `merge pending` takes it and its pull request reads `open` (SUQ-8), must start in the linked worktree that has the branch of that claim checked out, in a new zellij tab named `review-<stem>`, an interactive `claude` whose first message is `/review-pull-request <stem>`, so the review, its fixes and their push stay with `skill:review-pull-request`, whose report names the `/merge-pull-request` the user then types in the same tab; the session of the issue still waiting for the user in that worktree is ended first (SUR-3); on the heading of a milestone or with the worktrees panel selected, it starts nothing and says `w acts on an issue of the queue: select one`; on another issue, or when SUR-2 refuses, it starts nothing and says why on the status line. The help line (SUA-15) and the palette (SUP-1) offer `w review` in a zellij session on such an issue, none while a task runs (SUA-6).

### Contract

- **SUR-2** (deterministic) `cardinal-ui --review <stem>` must start the session of SUR-1 and exit 0, printing `started the review of <stem> in <worktree path>`, or print on stderr why it does not and exit 1, opening no tab, with the first of these that holds: outside a zellij session (`review needs zellij: run cardinal-ui in a zellij session`); `<stem>` is not open or no claim in the state `merge pending` takes it (`<stem>: not merge pending`); no linked worktree has `<branch>`, the branch of that claim, checked out (`<stem>: no linked worktree on branch <branch>`); the directory of that worktree is gone (`<stem>: worktree <path> gone`); the newest pull request of `<branch>`, read with the `gh pr list` of SUQ-8 bounded to 10 seconds, is merged or closed (`<stem>: pull request #<number> <state>, not open`), or there is none or `gh` cannot tell (`<stem>: no open pull request read for <branch>`); that worktree has no `.claude/skills/review-pull-request/SKILL.md`, the project having turned the skill off (`the skill review-pull-request is turned off`); a tab named `review-<stem>` holds a terminal pane running the `claude` of SUR-4 that has not `exited` (read from `list-panes`, one that fails counting as no such pane) (`a tab review-<stem> is already open`); the lock (STU-7) of that worktree names a session whose process runs and that SUR-3 does not end (`session <id> works in <path>`); a step that fails (its command, its exit code and the first line of its stderr). The key `w` shows the same message on the status line.
- **SUR-3** (deterministic) Once every other check of SUR-2 passed, when the lock (STU-7) of the worktree names a session whose process runs, that the wait mark of SWT-3 of that worktree names, and `git status --porcelain` lists nothing there, the start must end that session with the steps of SUE-4 that come before its `worktree release` (its tab or its pane closed, else `SIGHUP`, then the wait of 10 seconds), then open the tab, its line starting with what the end did (`closed tab <stem>; ended session <id>; started the review of <stem> in <path>`); a session no wait mark names, or one in a worktree `git status --porcelain` lists anything in, is not ended and SUR-2 refuses; a step of that end that fails opens no tab, its line after what the steps before it did.
- **SUR-4** (deterministic) The tab of SUR-1 must be opened with `zellij action new-tab --cwd <worktree path> --name review-<stem> -- claude "/review-pull-request <stem>"`, the `zellij` of SUA-10, run once every check of SUR-2 passed and the end of SUR-3 done.

## Scenarios

- **SUR-H1** (happy; SUR-1, SUR-2, SUR-3, SUR-4) Given the UI in a zellij session, an issue `foo` closed on the branch
  `foo` of a clean linked worktree, its claim `merge pending`, its pull request `#12` open, and its session waiting
  for the user in the tab `foo`, when the user selects `foo` and presses `w`, then the tab `foo` is closed, its session
  ended, and a tab `review-foo` runs `claude "/review-pull-request foo"` in the worktree of `foo`.
- (SUR-2) Given no `ZELLIJ` variable, when `cardinal-ui --review foo` runs, then it prints `review needs zellij` on
  stderr, exits 1 and runs neither `gh` nor `zellij`.
- (SUR-2) Given a ready issue `bar` nothing takes, when `cardinal-ui --review bar` runs, then it exits 1 with `bar:
  not merge pending` and runs no `gh`.
- (SUR-2) Given `foo` `merge pending` on a branch no linked worktree has checked out, when `cardinal-ui --review foo`
  runs, then it exits 1 with `foo: no linked worktree on branch foo`.
- (SUR-2) Given the pull request `#12` of `foo` merged, when `cardinal-ui --review foo` runs, then it exits 1 with
  `foo: pull request #12 merged, not open`; given no pull request, or a `gh` that exits 1, with `foo: no open pull
  request read for foo`; neither opens a tab.
- (SUR-2) Given the directory of the worktree of `foo` removed by hand, when `cardinal-ui --review foo` runs, then
  it exits 1 with `foo: worktree <path> gone` and runs no `gh`.
- (SUR-2) Given a worktree of `foo` with no `.claude/skills/review-pull-request/SKILL.md`, when `cardinal-ui --review
  foo` runs, then it exits 1 with `the skill review-pull-request is turned off`.
- (SUR-2) Given a tab `review-foo` whose pane runs `claude "/review-pull-request foo"`, when `cardinal-ui --review foo`
  runs, then it exits 1 with `a tab review-foo is already open` and ends no session; given that pane exited, it opens
  the tab.
- (SUR-3) Given the worktree of `foo` locked by a session whose process runs with no wait mark, when `cardinal-ui
  --review foo` runs, then it exits 1 with `session <id> works in <path>` and the session still runs; given a waiting
  session and an untracked file in that worktree, the same.
- (SUR-3) Given a waiting session whose process ignores `SIGHUP`, when `cardinal-ui --review foo` runs, then it exits
  1 with `session <id> still runs after 10 s` and opens no tab.
- (SUR-4) Given a `zellij new-tab` that fails, when `cardinal-ui --review foo` runs, then it exits 1 naming `zellij
  action new-tab`.
- (SUR-1) Given the selected issue `merge pending` with its pull request open, in a zellij session, then the help line
  reads `…  q quit  i summary  f merge  w review`; with its pull request merged, or none read, or outside zellij, it
  offers no `w review`, and `w` still says why when pressed.

## Non-goals

- Merging the pull request from a key: the session of SUR-1 offers `/merge-pull-request` once its review is done, and
  the merge waits for the user's confirmation there (ADR 0038).
- Reviewing a pull request whose branch no linked worktree has checked out, or opening that worktree: the user opens
  it, as the review runs where the branch is checked out.
- Pulling the trunk after a merge on the host, so the end of SUE-1 finds its close: the user's step.
