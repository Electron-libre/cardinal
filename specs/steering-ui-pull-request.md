---
id: SUO
status: accepted
adrs: [0022, 0038]
---

# Steering UI pull request

## Intent

The key `u` and the flag `--open-pr` of `cardinal-ui` (STU) push the branch of an issue closed on it that has no pull
request and open its pull request to the trunk, so the user need not push and open it by hand when the issue session
could not.

## Requirements

### Behaviour

- **SUO-1** (deterministic) The key `u` on the issue selected in the queue, when a claim in the state `merge pending` takes it and no pull request is read for its branch, or only a closed one (SUQ-8), must push the branch of that claim to the remote the trunk tracks and open its pull request to the trunk, titled after the issue, with the work of its deliverables as its body, the status line then naming the pull request opened; on the heading of a milestone or with the worktrees panel selected, it does nothing and says `u acts on an issue of the queue: select one`; on another issue, or when SUO-2 refuses, it pushes nothing and says why on the status line. The help line (SUA-15) and the palette (SUP-1) offer `u pull request` on such an issue, none while a task runs (SUA-6).

### Contract

- **SUO-2** (deterministic) `cardinal-ui --open-pr <stem>` must do what SUO-1 says and exit 0, printing `pushed <branch> to <remote>; opened <url>`, or print on stderr why it does not and exit 1, with the first of these that holds, pushing nothing before the push of SUO-3: `<stem>` is not open or no claim in the state `merge pending` takes it (`<stem>: not merge pending`); `<branch>`, the branch of that claim, does not hold `issues/done/<stem>.md` (`<branch> does not hold the close of <stem>: commit it first`); the main worktree is not on a branch (`main worktree not on a branch`); the trunk, the branch of the main worktree, tracks no remote branch (`<trunk> tracks no remote branch: set its upstream first`); `<upstream>`, the remote branch the trunk tracks as last fetched (no fetch is run), is not an ancestor of `<branch>` (`<upstream> has commits <branch> lacks: rebase it first (cardinal run rebase-issue <stem>)`); the newest pull request of `<branch>`, read with the `gh pr list` of SUQ-8 bounded to 10 seconds, is open or merged (`<stem>: pull request #<number> <state> already`); that `gh` cannot run, exits non-zero, does not answer or prints no list it reads (`gh cannot list the pull requests of <branch>: <why>`, `<why>` its command, its exit code and the first line of its stderr, `gh pr list: no answer after 10 s` or `gh pr list: no list read`); a step of SUO-3 that fails (its command, its exit code and the first line of its stderr that does not start with `To `, the line where `git push` names the remote before why it failed, or `<command>: no answer after <n> s`), the failure of `gh pr create` after `pushed <branch> to <remote>; `. The key `u` shows the same message on the status line.
- **SUO-3** (deterministic) Once every check of SUO-2 passed, the action must run, in the main worktree, `git push --quiet -u <remote> refs/heads/<branch>:refs/heads/<branch>` (`<remote>` the remote the trunk tracks, with no prompt on the terminal, `GIT_TERMINAL_PROMPT=0` and ssh in batch mode, killed after 60 seconds), then `gh pr create --base <base> --head <branch> --title <title> --body <body>` (the `gh` of SUQ-8, killed after 60 seconds), `<base>` the name of the trunk's upstream on its remote (`main` for `origin/main`), `<title>` the text of the first `# ` heading of `issues/done/<stem>.md` on `<branch>` after its front matter (`<stem>` when it has none), `<body>` the items of that file that start with `- done:`, each with its indented continuation lines, in their order, one per paragraph (empty when there is none); `<url>` is the last line `gh pr create` prints on stdout; once it is opened, the next read of the pull requests (STU-3) asks `gh` again.

## Scenarios

- **SUO-H1** (happy; SUO-1, SUO-2, SUO-3) Given an issue `foo` closed on the branch `foo` whose claim is `merge
  pending`, the trunk `main` tracking `origin/main`, an ancestor of `foo`, and no pull request for `foo`, when the user
  selects `foo` and presses `u`, then `foo` is pushed to `origin`, a pull request from `foo` to `main` titled after
  the issue and listing its `done:` items is opened, and the status line reads `pushed foo to origin; opened <url>`.
- (SUO-2) Given a ready issue `bar` nothing takes, when `cardinal-ui --open-pr bar` runs, then it exits 1 with `bar:
  not merge pending` and runs neither `git push` nor `gh`.
- (SUO-2) Given `foo` whose branch does not hold `issues/done/foo.md`, when `cardinal-ui --open-pr foo` runs, then it
  exits 1 with `foo does not hold the close of foo: commit it first`.
- (SUO-2) Given a trunk that tracks no remote branch, when `cardinal-ui --open-pr foo` runs, then it exits 1 with
  `main tracks no remote branch: set its upstream first` and pushes nothing.
- (SUO-2) Given `origin/main` holding a commit `foo` lacks, when `cardinal-ui --open-pr foo` runs, then it exits 1
  with `origin/main has commits foo lacks: rebase it first (cardinal run rebase-issue foo)` and pushes nothing.
- (SUO-2) Given the pull request `#12` of `foo` open, when `cardinal-ui --open-pr foo` runs, then it exits 1 with
  `foo: pull request #12 open already`; given it closed, it pushes and opens a new one; given a `gh` that exits 1,
  it exits 1 with `gh cannot list the pull requests of foo: gh pr list: exit 1: <its stderr>` and pushes nothing.
- (SUO-3) Given a push the remote refuses, as a `foo` pushed then rebased, when `cardinal-ui --open-pr foo` runs, then
  it exits 1 naming `git push` and why (`(non-fast-forward)`), and runs no `gh pr create`; given a `gh pr create` that exits 1, it exits 1 with `pushed foo to origin; ` followed
  by its failure.
- (SUO-3) Given `issues/done/foo.md` with two `- done:` items, one over two lines, then the body of the pull request
  holds both items, the second with its continuation line, and nothing else of the file.
- (SUO-1) Given the selected issue `merge pending` with no pull request read, then the help line reads `…  f merge  u
  pull request`; with its pull request open or merged, it offers no `u pull request`, and `u` still says why when
  pressed.

## Non-goals

- Rebasing the branch before the push: the rebase is the issue session's, or the merge's (SUM-3).
- Fetching the remote before the checks: the trunk's upstream is read as last fetched, the host tells a stale one.
- Updating a pull request already open: the push of the issue session does it.
- Force-pushing a branch the remote holds otherwise, as one pushed then rebased: the push fails and names why; the
  rewrite of a pushed branch is the user's.
- Any host other than the one `gh` reaches, or a project whose `merge_back` is `local` refusing the key: the user
  presses it to have this branch reviewed on the host.
- Ending the issue session waiting in the worktree of the branch: the push changes nothing there.
