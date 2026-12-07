---
id: SUM
status: accepted
adrs: [0022, 0030, 0031]
---

# Steering UI merge

## Intent

The key `f` and the flag `--merge` of `cardinal-ui` (STU) bring an issue closed on its branch into the trunk by a
fast-forward, rebasing first a branch another merged issue left behind (RBI), once the session that only waits for that merge
ended, each refused with its reason when the
project is not ready for it; when it merges back by pull request, the screen rebases and pushes a pull request in
conflict with its base by itself. The end of what the merge left is SUE.

## Requirements

### Behaviour

- **SUM-8** (deterministic) When a read of the screen (not `--print`) shows an issue a claim `merge pending` takes, its pull request read `merged` (SUQ-8) and the `merge_back` of that read `"pull-request"`, and no task runs (SUA-6), the screen must start on that issue the task of `f` by itself, the pull of SUM-5 then the end of SUE-1, its line `pulling <stem>…` on the status line while it runs, then its result, at most once per issue in a run of the screen: a pull that refuses or fails (a dirty main worktree) is shown and never started again by itself; `f` starts it again. Two such issues are pulled one after the other, one per read.
- **SUM-10** (deterministic) When a read of the screen (not `--print`) shows an issue a claim `merge pending` takes, its pull request read `open` and `conflicting` (SUQ-12), the `merge_back` of that read `"pull-request"`, and no task runs (SUA-6), the screen must start on that issue the rebase of SUM-9 by itself, its line `rebasing <stem>…` on the status line while it runs, then its result, at most once per head of that pull request (its `headRefOid`) in a run of the screen: a rebase that refuses or meets a conflict is shown and never started again by itself on that head, and a pull request in conflict again after another merge, its head the pushed one, is rebased again; the pull of SUM-8 goes first, one task per read, and the read after a rebase that pushed asks `gh` again (STU-3).
- **SUM-1** (deterministic) The key `f` on the issue selected in the queue, when a claim in the state `merge pending` takes it (CLM-7), must fast-forward the trunk (the branch of the main worktree, the first one `git worktree list --porcelain` lists) to the branch of that claim with `git merge --ff-only refs/heads/<branch>` run in the main worktree, then run `cardinal check` there, and say on the status line `merged <stem> (<branch>) into <trunk>`, or, when the pull request of that branch was merged on the host, bring the trunk up to its remote branch as SUM-5 says, the only way it moves the trunk when the project merges back by pull request (SUM-6); on another issue, or when SUM-2 refuses, it merges nothing and says why on the status line.

### Contract

- **SUM-2** (deterministic) `cardinal-ui --merge <stem>` must do the merge of SUM-1 on the issue `<stem>` and exit 0, or print on stderr why it does not and exit 1, running no `git merge` when: `<stem>` is not open or no claim in the state `merge pending` takes it (`<stem>: not merge pending`); `<branch>` does not hold `issues/done/<stem>.md` (`<branch> does not hold the close of <stem>: commit it first`); the repository is bare (`no main worktree: the repository is bare`); the main worktree has no branch checked out (`main worktree not on a branch`); `git status --porcelain` lists anything there (`main worktree has uncommitted changes or untracked files`); its lock (STU-7) names a session whose process runs (`session <id> works in the main worktree`); the trunk is not an ancestor of `<branch>` and SUM-3 refuses or fails (its line); a git command it runs fails (its command, its exit code and the first line of its stderr). A `cardinal check` that fails after the merge keeps the merge, exits 1 and prints `merged <stem> (<branch>) into <trunk>; cardinal check: exit <n>: <first line of its stderr>`, the line that names the install it needs. The key `f` shows the same message on the status line.
- **SUM-3** (deterministic) When the trunk is not an ancestor of `<branch>` once every other check of SUM-2 passed, the merge must first run `cardinal run rebase-issue <stem>` (RBI-1) in the main worktree, then `cardinal run project-check` in the worktree that has `<branch>` checked out, then the checks of the main worktree of SUM-2 again, and fast-forward only once all pass, saying `rebased and merged <stem> (<branch>) into <trunk>`; a `rebase-issue` that exits non-zero merges nothing and its first stderr line is the message (a conflict leaves the rebase aborted, RBI-3); a `project-check` that exits non-zero keeps the rebase, merges nothing and says `rebased <branch> onto <trunk>; project-check: exit <n>: <first line of its stderr>`.
- **SUM-4** (deterministic) Before the `rebase-issue` of SUM-3, when the lock (STU-7) of the worktree that has `<branch>` checked out names a session whose process runs, that the wait mark of SWT-3 of that worktree names, and `git status --porcelain` lists nothing there, the merge ends that session with the steps of SUE-4 that come before its `worktree release` (its tab or its pane closed, else `SIGHUP`, then the wait of 10 seconds), then run `rebase-issue`; a session no wait mark names, or one in a worktree `git status --porcelain` lists anything in, is not ended, and the refusal of `rebase-issue` (RBI-4) is the message. A step of that end that fails merges nothing, its line after what the steps before it did; once the session ended, a refusal or a failure of what follows (SUM-2, SUM-3) starts with what the end did (`closed tab <stem>; ended session <id>; <line>`, or `ended session <id>; <line>`), so the user knows the session must be resumed to settle it. The end of SUE-1 chained after the merge then finds the tab closed and the session ended.

- **SUM-5** (deterministic) When the newest pull request whose head is `<branch>`, read by the merge itself as SUQ-8 reads it, is `merged`, the merge of SUM-1 and SUM-2 must, once `<stem>` is merge pending and the main worktree passes the checks of SUM-2 (bare, not on a branch, dirty, locked), bring the trunk up to the remote branch it tracks instead of merging `<branch>`: `git fetch --quiet <remote>` in the main worktree (`<remote>` the remote the trunk tracks, with no prompt on the terminal, `GIT_TERMINAL_PROMPT=0` and ssh in batch mode, killed after 60 seconds: `git fetch --quiet <remote>: no answer after 60 s`), then `git merge --ff-only --quiet <upstream>`, then `cardinal check`, saying `pulled <stem> (pr #<n>) into <trunk> from <upstream>` (`<upstream>` the short name of the branch the trunk tracks, `origin/main`); it runs no fetch when the trunk tracks no remote branch (`<trunk> tracks no remote branch: set its upstream first`), and no `git merge` when, after the fetch, `<upstream>` does not hold `issues/done/<stem>.md` (`<upstream> does not hold the close of <stem>`) `<branch>` is not merged into `<upstream>` by the rule of PAR-6, as after a commit made once its pull request was merged (`<branch> has commits <upstream> lacks: push them and merge them on the host first`) or git cannot tell (`git cannot tell whether <branch> is merged into <upstream>`), or the trunk has commits `<upstream>` lacks (`<trunk> has commits <upstream> lacks: push or drop them first`); a git command that fails is its line (SUM-2), and a `cardinal check` that fails keeps the pull, exits 1 and prints `pulled <stem> (pr #<n>) into <trunk> from <upstream>; cardinal check: exit <n>: <first line of its stderr>`. It neither requires `<branch>` to hold the close, nor rebases it (SUM-3), nor ends its session first (SUM-4); the end of SUE-1 is chained after it as after a merge. A pull request that is not `merged`, or none (`gh` absent, failing, silent), leaves the merge of SUM-1 when the project merges back locally, and is refused by SUM-6 otherwise.

- **SUM-6** (deterministic) When the `merge_back` read by the merge is `"pull-request"`, that of the document of `next-issue --json` (NXT-19), or, when the document has no such field (the tools of an older `cardinal`), the `merge_back` of the `[project]` table of `.claude/cardinal.toml` of the project root read with the rules of NXT-19 (`"pull-request"` when the file or the key is missing, as `null` when the file cannot be read or parsed or the key is not a string), the one the screen also reads for SUM-8 and SUA-15, the merge of SUM-1 and SUM-2 must, once `<stem>` is merge pending, move the trunk only by the pull of SUM-5, and otherwise exit 1 and say why with no `git merge`, no fetch and no rebase: the newest pull request of `<branch>` (SUQ-8) reads `open` with its pipeline passed (SUQ-10), or `open` and `conflicting` (SUQ-12) whatever its pipeline, where it starts the merge of SUM-7 instead, `open` with its pipeline pending (`<stem>: pull request #<n> open, pipeline pending: wait for its checks`), `open` with its checks failed (`<stem>: pull request #<n> open, checks failed: fix them first (/review-pull-request in its worktree, w in zellij)`) or `closed` (`<stem>: pull request #<n> closed: open a new one (u)`), or none is read, `gh` absent, failing or silent included (`<stem>: no pull request read for <branch>: open it first (u)`). A `merge_back` other than `"local"` and `"pull-request"` merges nothing either (`merge_back "<value>" of .claude/cardinal.toml is neither "local" nor "pull-request"`, or `merge_back of .claude/cardinal.toml is not a string, or the file cannot be read` for `null`). With `"local"`, SUM-1 to SUM-5 apply unchanged.
- **SUM-7** (deterministic) When the project merges back by pull request (SUM-6) and the newest pull request of `<branch>` reads `open` with its pipeline passed (`ready to merge`, SUQ-10), or `open` and `conflicting` (SUQ-12) whatever its pipeline, `f` and `cardinal-ui --merge <stem>` must start in the linked worktree that has `<branch>` checked out, in a new zellij tab named `merge-<stem>`, an interactive `claude` whose first message is `/merge-pull-request <stem>`, with `zellij action new-tab --cwd <worktree path> --name merge-<stem> -- claude "/merge-pull-request <stem>"`, and say `started the merge of <stem> in <worktree path>` (exit 0), so the merge on the host stays with `skill:merge-pull-request`, confirmed by the user (ADR 0038); it opens no tab and says why (exit 1) as SUR-2 says for the review, its lines naming `merge` and the skill `merge-pull-request` (`merge needs zellij: run cardinal-ui in a zellij session`, `<stem>: no linked worktree on branch <branch>`, `<stem>: worktree <path> gone`, `the skill merge-pull-request is turned off`, `a tab merge-<stem> is already open`, `session <id> works in <path>`), and ends first the session that only waits there as SUR-3 says. The UI runs no `gh pr merge` itself.
- **SUM-9** (deterministic) `cardinal-ui --rebase <stem>` must, when `<stem>` is merge pending, the project merges back by pull request (SUM-6) and the newest pull request of `<branch>` (SUQ-8) reads `open` and `conflicting` (SUQ-12), in the linked worktree that has `<branch>` checked out: end the session that only waits there as SUM-4 says, fetch the base of that pull request alone into its remote-tracking branch whatever the fetch refspec of the remote, `git fetch --quiet <remote> +refs/heads/<baseRefName>:refs/remotes/<remote>/<baseRefName>` (`<remote>` the remote the trunk tracks, SUM-5, with no prompt and killed after 60 seconds as SUM-5 says), then run there `cardinal run rebase-issue <stem> --onto <remote>/<baseRefName> --push` (RBI-8), with no prompt either (`GIT_TERMINAL_PROMPT=0` and ssh in batch mode) and killed after 600 seconds (`cardinal run rebase-issue: no answer after 600 s`), and print what it did, the lines of the end of SUM-4 then the lines `rebase-issue` printed (`settled <file>`, `rebased <branch> onto <remote>/<base>`, `pushed <branch> to <upstream>`), joined by `; `, and exit 0; the key of SUM-10 shows that line. It exits 1 and prints why, fetching and rebasing nothing, when: `<stem>` is not merge pending (`<stem>: not merge pending`); the `merge_back` is not `"pull-request"` (`<stem>: the rebase of a pull request needs merge_back "pull-request"`); no pull request is read, or it does not read `open` and `conflicting` (`<stem>: pull request #<n> is not in conflict`, `<stem>: no pull request read for <branch>`); no linked worktree has `<branch>` checked out or its path is gone (the lines of SUM-7); the trunk tracks no remote branch (the line of SUM-5); a session of `merge-pull-request` or `review-pull-request` runs on `<stem>` (`a tab merge-<stem> is already open`, `a tab review-<stem> is already open`), never ended; `git status --porcelain` lists anything in that worktree (`worktree <path> has uncommitted changes or untracked files`), its waiting session left; a session no wait mark names works in that worktree (`session <id> works in <path>`); the fetch fails (its line). A `rebase-issue` that exits non-zero (a conflict it cannot settle, RBI-3, its rebase aborted; a refusal of RBI-4 or RBI-9; a refused push, RBI-8, the branch left rebased) exits 1 with its first stderr line followed by `; /merge-pull-request <stem> settles it (f)`, after what the end of SUM-4 did. It never pushes but by `rebase-issue --push`, never pushes the trunk and never runs `gh pr merge`.

## Scenarios

- **SUM-H1** (happy; SUM-1, SUM-2) Given an issue `foo` closed on branch `foo` of a linked worktree, its claim
  `merge pending`, and a clean main worktree on `trunk` with no live session, when the user selects `foo` and presses
  `f`, then `trunk` points at the commit of `foo`, `cardinal check` ran in the main worktree, the status line reads
  `merged foo (foo) into trunk`, and the next read no longer lists `foo` (CLM-6).
- **SUM-H2** (happy; SUM-1, SUM-3) Given an issue `foo` closed on branch `foo` of a clean linked worktree no
  session runs in, its claim `merge pending`, and a commit on `trunk` that `foo` lacks, when the user selects `foo` and
  presses `f`, then `foo` is rebased onto `trunk`, the project check ran in its worktree, `trunk` points at the
  rebased `foo`, and the status line reads `rebased and merged foo (foo) into trunk`.
- **SUM-H3** (happy; SUM-1, SUM-3, SUM-4) Given the issue `foo` of SUM-H2 whose session waits for the user in
  the tab `foo` the UI opened, when the user presses `f` on it, then the tab `foo` is closed and the session ended
  before `foo` is rebased, the trunk points at the rebased `foo`, the worktree is removed, and the status line reads
  `rebased and merged foo (foo) into trunk; ended foo`.
- **SUM-H4** (happy; SUM-1, SUM-5) Given an issue `foo` closed on branch `foo`, its claim `merge pending`, its pull
  request `#12` squash-merged on the host, and a clean main worktree on `trunk` tracking `origin/trunk`, when the user
  presses `f` on `foo`, then `trunk` points at `origin/trunk`, `cardinal check` ran, the worktree of `foo` is removed
  and the status line reads `pulled foo (pr #12) into trunk from origin/trunk; ended foo`.
- **SUM-H5** (happy; SUM-7, SUM-8) Given `merge_back` `"pull-request"`, the issue `foo` `merge pending` in a zellij
  session, its pull request `#12` open and its checks passed, when the user selects `foo` and presses `f`, then a tab
  `merge-foo` runs `claude "/merge-pull-request foo"` in the worktree of `foo`; once the host merged `#12`, the next
  read pulls the trunk from `origin/trunk` and ends `foo`, the status line reading `pulled foo (pr #12) into trunk
  from origin/trunk; ended foo`, with no other key.
- **SUM-H6** (happy; SUM-9, SUM-10) Given `merge_back` `"pull-request"`, the issues `foo` and `bar` `merge
  pending`, their pull requests open, and `bar` adding a line to the same list of `ROADMAP.md` as `foo`, when the user
  merges the pull request of `foo` on the host, then the screen pulls `foo` (SUM-8), the next read shows `pr #13 open
  conflicting` on `bar` once the host computed it, and the screen rebases `bar` onto `origin/trunk` and pushes it with
  no key, the status line reading `settled ROADMAP.md; rebased bar onto origin/trunk; pushed bar to origin/bar`.
- (SUM-2) Given a ready issue `bar` nothing takes, when `cardinal-ui --merge bar` runs, then it exits 1 with `bar:
  not merge pending` and the trunk is unchanged.
- (SUM-2) Given a tracked file modified, or an untracked file, in the main worktree, when `cardinal-ui --merge foo`
  runs, then it exits 1 saying the main worktree has uncommitted changes or untracked files, and runs no merge.
- (SUM-2) Given `close-issue` run on `foo` but its move not committed yet, when `cardinal-ui --merge foo` runs, then
  it exits 1 with `foo does not hold the close of foo: commit it first` and the trunk is unchanged.
- (SUM-2) Given a tag `foo` on an older commit than the branch `foo`, when it merges, then the trunk points at the
  branch.
- (SUM-2) Given the main worktree detached, when `cardinal-ui --merge foo` runs, then it exits 1 with `main worktree
  not on a branch`.
- (SUM-2) Given a lock of the main worktree naming a session whose process runs, when `cardinal-ui --merge foo`
  runs, then it exits 1 naming that session; given one whose process ended, it merges.
- (SUM-3) Given a line changed differently on `trunk` and on `foo`, when `cardinal-ui --merge foo` runs, then it
  exits 1 with the conflict line of RBI-3, `foo` and `trunk` are unchanged and no rebase is in progress.
- (SUM-4) Given the worktree of `foo` locked by a session whose process runs with no wait mark, when
  `cardinal-ui --merge foo` runs on a diverged `foo`, then it exits 1 with `session <id> works in <path>`, the session
  still runs and nothing is rewritten.
- (SUM-4) Given a waiting session in the worktree of `foo` and an untracked file there, when `cardinal-ui --merge
  foo` runs on a diverged `foo`, then the session still runs and it exits 1 with the line of RBI-4 naming that
  worktree.
- (SUM-4) Given a waiting session with no tab of the UI and a rebase that meets a conflict, when `cardinal-ui --merge
  foo` runs, then the session got `SIGHUP` and ended, and it exits 1 with `ended session <id>; ` and the conflict line.
- (SUM-4) Given a waiting session whose process ignores `SIGHUP`, when `cardinal-ui --merge foo` runs on a diverged
  `foo`, then it exits 1 with `session <id> still runs after 10 s` and runs no `rebase-issue`.
- (SUM-3) Given a project check that exits 1 after the rebase, when `cardinal-ui --merge foo` runs, then `foo` holds
  `trunk`, `trunk` is unchanged, and it exits 1 with `rebased foo onto trunk; project-check: exit 1:` and its line.
- (SUM-2) Given a `cardinal check` that exits 1 with `the installed cardinal cannot run the hook ...: install it
  with ...`, when `cardinal-ui --merge foo` runs, then the trunk holds `foo`, and it exits 1 printing `merged foo
  (foo) into trunk; cardinal check: exit 1:` and that line.
- (SUM-2) Given `cardinal-ui` run in a linked worktree, when it merges, then the trunk of the main worktree moves and
  the linked worktree is unchanged.

- (SUM-5) Given the pull request of `foo` merged and a trunk that tracks no remote branch, when `cardinal-ui --merge
  foo` runs, then it exits 1 with `trunk tracks no remote branch: set its upstream first` and runs no fetch.
- (SUM-5) Given the pull request of `foo` merged and a local commit on `trunk` the remote lacks, when `cardinal-ui
  --merge foo` runs, then it exits 1 with `trunk has commits origin/trunk lacks: push or drop them first` and the
  trunk is unchanged.
- (SUM-5) Given the pull request of `foo` merged, then a commit on `foo` that the remote lacks, when `cardinal-ui
  --merge foo` runs, then it exits 1 with `foo has commits origin/trunk lacks: push them and merge them on the host
  first` and the trunk is unchanged.
- (SUM-5) Given the pull request of `foo` merged and a remote trunk without `issues/done/foo.md`, when `cardinal-ui
  --merge foo` runs, then it exits 1 with `origin/trunk does not hold the close of foo` and the trunk is unchanged.
- (SUM-5, SUM-6) Given `merge_back` `"local"` and the pull request of `foo` open, when `cardinal-ui --merge foo` runs,
  then it merges the branch `foo` as SUM-1 says and fetches nothing.
- (SUM-6) Given `merge_back` `"pull-request"` and the pull request `#12` of `foo` open with a check running, when
  `cardinal-ui --merge foo` runs, then it exits 1 with `foo: pull request #12 open, pipeline pending: wait for its
  checks`, fetches nothing and the trunk is unchanged; with a check failed, it exits 1 with `foo: pull request #12
  open, checks failed: fix them first (/review-pull-request in its worktree, w in zellij)`; given it closed, it exits 1 with `foo: pull request #12 closed: open a
  new one (u)`.
- (SUM-6) Given a document of `next-issue --json` with no `merge_back`, a project with no `.claude/cardinal.toml` and
  a `gh` that fails, when `cardinal-ui --merge foo` runs, then it exits 1 with `foo: no pull request read for foo:
  open it first (u)` and the trunk is unchanged.
- (SUM-6) Given a document of `next-issue --json` with no `merge_back` and `merge_back = "local"` in the `[project]`
  table of `.claude/cardinal.toml`, when `cardinal-ui --merge foo` runs, then it merges the branch `foo` as SUM-1
  says; with `merge_back = 1` there, it exits 1 with `merge_back of .claude/cardinal.toml is not a string, or the file
  cannot be read`.
- (SUM-6) Given `merge_back` `"squash"`, when `cardinal-ui --merge foo` runs, then it exits 1 with `merge_back
  "squash" of .claude/cardinal.toml is neither "local" nor "pull-request"` and the trunk is unchanged.
- (SUM-7) Given the pull request of `foo` ready to merge outside zellij, when `cardinal-ui --merge foo` runs, then it
  exits 1 with `merge needs zellij: run cardinal-ui in a zellij session` and opens no tab.
- (SUM-7) Given a tab `merge-foo` still running its `claude`, when `f` is pressed again, then it says `a tab
  merge-foo is already open`.
- (SUM-8) Given the pull request of `foo` merged and a dirty main worktree, when the screen reads, then the status
  line says `main worktree has uncommitted changes or untracked files` once, and the next reads start nothing.
- (SUM-8) Given a task running when the pull request of `foo` reads `merged`, then the pull starts at the first read
  after that task ended.
- (SUM-9) Given a line of `README.md` changed differently on `origin/trunk` and on `foo` whose pull request reads
  conflicting, when `cardinal-ui --rebase foo` runs, then it exits 1 with `foo: conflict in README.md: rebase
  aborted, settle it in <path>; /merge-pull-request foo settles it (f)`, `foo` and `origin/foo` are unchanged.
- (SUM-9) Given the pull request of `foo` open and `mergeable` `MERGEABLE` or `UNKNOWN`, when `cardinal-ui --rebase
  foo` runs, then it exits 1 with `foo: pull request #12 is not in conflict` and fetches nothing.
- (SUM-9) Given `merge_back` `"local"`, when `cardinal-ui --rebase foo` runs, then it exits 1 naming `merge_back` and
  fetches nothing.
- (SUM-9) Given a session that waits in the worktree of `foo`, when `cardinal-ui --rebase foo` runs on a conflicting
  pull request it settles, then the session ended first and the line starts with `ended session <id>; `; given a
  session at work there, it exits 1 with `session <id> works in <path>` and rebases nothing.
- (SUM-9) Given a tab `merge-foo` running `claude "/merge-pull-request foo"` whose session waits for the user's
  confirmation, when `cardinal-ui --rebase foo` runs, then it exits 1 with `a tab merge-foo is already open`, the
  session still runs and nothing is rebased; given an untracked file in the worktree of a waiting session, it exits 1
  naming that worktree and the session still runs.
- (SUM-9) Given a remote whose fetch refspec covers only `trunk` and a pull request based on `release`, when
  `cardinal-ui --rebase foo` runs, then `origin/release` is the commit of the remote before `rebase-issue` runs.
- (SUM-10) Given a rebase of `foo` that met a conflict, when the next reads show the same head still conflicting, then
  the screen starts nothing; once a new head is pushed and reads conflicting, it rebases it again.
- (SUM-7) Given the pull request of `foo` conflicting with a check failed, in zellij, when the user presses `f`, then
  a tab `merge-foo` runs `claude "/merge-pull-request foo"`.

## Non-goals

- Settling in the UI a conflict `rebase-issue` refuses (RBI-3), rebasing in a worktree a running session holds (a waiting one is ended first, SUM-4), ending a session at work,
  merging a pull request on the host from the UI (the skill does, on the user's confirmation), merging anything but a fast-forward, pulling a trunk whose pull request is not merged on the host, or pushing the trunk: the conflict is the issue session's, the push the user's. Rebasing by itself a pull request
  of a project that merges back locally, or one the host reads `UNKNOWN`, or retrying a head the rebase refused.
