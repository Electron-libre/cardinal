# Steering UI

`cardinal-ui` is a terminal screen to steer a project of Cardinal: its queue of issues under their milestones, the
worktrees and the Claude Code session that works in each, the usage limits of the Claude plan and the trend of the
measures. Run in a [zellij](https://zellij.dev) session, it also acts: it starts the session of an issue in a tab of
its own, merges an issue closed on its branch, cleans up what a merged issue left, and opens the release, the review
of the priorities, the audit of the code or the cut of a milestone, each in a tab where `claude` runs the skill. An experimental [setting](#background-sessions-experimental) runs the
sessions in the background of Claude Code instead, with no zellij.

![cardinal-ui: the queue of issues by milestone, then the worktrees](images/steering-ui/screen.svg)

It is optional: the agent and the `cardinal` binary never need it. Everything it does, a `cardinal run` tool or a
skill does too; it gathers them on one screen for who runs several sessions at once.

This page is a guide first ([install](#install), [tutorial](#tutorial), [keys](#keys)), then the
[reference](#reference) of each panel and action. Its specs: [steering-ui.md](../specs/steering-ui.md) and the
`steering-ui-*.md` next to it; its design: [architecture.md](architecture.md#the-steering-ui).

## Install

No release binary is published for it yet: build it with Rust.

```sh
cargo install --git https://github.com/Electron-libre/cardinal.git cardinal-ui
# or, in a clone of Cardinal:
just install-ui
```

| Needs | For | Without it |
|---|---|---|
| `cardinal` on the `PATH`, the project pinned to a revision whose tools print `--json` | every panel | the panel shows the error of the tool |
| [zellij](https://zellij.dev) | `s`, `v`, `p`, `a`, `c`: the tabs where `claude` runs | the screen reads, merges and cleans up, but starts nothing, unless the [background sessions](#background-sessions-experimental) are on |
| [glow](https://github.com/charmbracelet/glow), else `$PAGER`, else `less` | `o`: read an issue or a milestone | |
| `$VISUAL` or `$EDITOR`, else `xdg-open` | `O`: edit it | |
| `notify-send` | a desktop notification when a session starts to wait | the screen still shows the wait |

The usage limits of the plan come from Claude Code itself, which hands them to its status line: name `cardinal tool
status-line` as the `statusLine` of your user settings (`~/.claude/settings.json`), once for every project:

```json
"statusLine": { "type": "command", "command": "cardinal tool status-line" }
```

Each answer of a session then shows `5h 42% · 7d 13%` in Claude Code and records it for the screen.

## Tutorial

The captures come from a demo project, `shop`, with four milestones and a few issues; two sessions work in
worktrees of their own.

### 1. Open the screen

Start zellij, then the screen in the main worktree of the project:

```sh
zellij                 # or attach to the session you already use
cd ~/code/shop && cardinal-ui
```

The screen at the top of this page is what it shows on the demo project.

| You see | Means |
|---|---|
| `■ Checkout  in issues  6/6 open` | a milestone of the `roadmap` documents: its state, then its open issues over the listed ones |
| `■ Catalogue  done  awaits release v0.1.0` | a milestone done and not released yet: `v` starts its release |
| `└─ pay_by_card` | an issue under the one it depends on, in the order `next-issue` gives |
| `>` | the issue `next-issue` offers, where the screen opens; `n` selects it again |
| `ready`, `blocked`, `on hold` | the state of the issue: free to start, waiting on an open dependency, deferred |
| a spinner before the stem | the session of its claim works |
| `‖` before the stem | its session waits for you (a stop, a question, a permission prompt) |
| `claimed in <worktree>` | a session claimed the issue there; `, session ended` once that session quit (`session asleep`: a background one that `Enter` reopens) |
| `tab` | a tab of the current zellij session bears its name |
| `waiting since 14:43: stop` | in the worktrees, the session waits since then, and why |
| `5h used 38% · resets 16:47 …` | the usage limits of the plan, as the status line last recorded them |

The screen reads the project again every 2 seconds (`r` now). The help line at the bottom offers only the keys that
would act on the selection; `q` quits.

### 2. Read before acting

Move with the arrows (or `j`, `k`). `i` unfolds the goal of the selected issue under the queue; on the heading of a
milestone, its state, goal and why. The panel follows the selection until `i` folds it again.

![i on an issue: its goal under the queue](images/steering-ui/summary.svg)

![i on a milestone: its state, goal and why](images/steering-ui/milestone.svg)

`o` opens the whole document in a viewer (the issue file, or the roadmap of a milestone), `O` in your editor; the
screen comes back when the program exits.

### 3. Start an issue

Select a `ready` issue nothing takes and press `s`. The screen takes a worktree of its pool for it, next to the main one
(`cardinal run worktree lend <stem>`: `<main worktree>-1`…, on a branch `<stem>`), then a zellij tab named after it running
`claude "/issue-workflow issues/<stem>.md"`. The status line says `started <stem> in <worktree>`, and the issue now
shows its branch and `tab`.

Switch to that tab: the session claims the issue, prepares its plan and stops for your validation, as
[`issue-workflow`](workflow.md#inside-issue-workflow) always does. Back on the screen, the issue shows `‖` and the
worktree `waiting since …` while the session waits, and a desktop notification names the branch when the wait
starts. Start as many issues as you want sessions: each gets its worktree and its tab.

The whole round in motion: the summaries, the worktrees, the palette, then `s` on `show_the_delivery_date`:

![cardinal-ui: a tour of the queue, the summaries, the worktrees, the palette, then the start of an issue](images/steering-ui/tour.gif)

`s` on an issue whose session ended (`, session ended`: quit, crashed) resumes it instead: a new tab in the worktree of
its claim, whose session takes the claim back.

### 4. Merge back

What happens once the agent closes an issue on its branch depends on `merge_back` in `.claude/cardinal.toml`:

| `merge_back` | The issue shows | Then |
|---|---|---|
| `"pull-request"` (default) | `merge pending` and `pr #<n> open  pipeline pending`, then `ready to merge` once its checks passed (`checks failed` otherwise), until the host merged the pull request; `conflicting` once another merge left it in conflict with its base | the screen rebases a `conflicting` one onto its base and pushes it by itself (`f` opens `/merge-pull-request` on a conflict it cannot settle); `f` on a `ready to merge` issue: a tab of its worktree runs `/merge-pull-request`, which merges on the host once you confirm (`w` reviews the pull request first if you want); once it reads `pr #<n> merged`, the screen pulls the trunk from its remote and cleans up by itself at its next read (`f` on the issue, or `e` on its worktree once the trunk holds it, does it again after a refusal) |
| `"local"` | `merge pending` | `f` on the issue: the screen fast-forwards the trunk of the main worktree to the branch, rebased first when another issue was merged since, then cleans up |

An issue `merge pending` with no pull request (its session found no `gh` or no remote, or the project merges back
locally but wants this branch reviewed on the host): `u` on the issue pushes its branch and opens its pull request, then
`w` as above.

`f` refuses, saying why on the status line, when the project merges back by pull request and the pull request of the
issue is open with its pipeline pending or its checks failed (`w` to fix them), closed or not read (`u`), or `merge_back` holds another value, and
when the main worktree is dirty or detached, a live session holds it, the
rebase meets a conflict it cannot settle, or the project check fails on the rebased branch.

### 5. Clean up

Once the trunk holds the close of an issue, its worktree shows `merged`. `e` on it ends what the issue left: the
session and its tab, then the worktree and its branch. `E` does it for every merged worktree at once. Either refuses a
worktree with uncommitted changes or whose session still works.

### 6. Plan, review and release from the screen

These keys open a tab in the main worktree running a skill, which stops for your validation as it would in any
session:

| Key | When | Opens |
|---|---|---|
| `c` | on the heading of a milestone `shaped` or `idea` | `claude "/create-issue cut the milestone <name> into issues"`, a tab named after the milestone |
| `p` | the queue lists an open issue | `claude /prioritize-issues`, the review of `priority` and `depends_on` |
| `a` | always | `claude /audit-code`, the audit of the whole repository |
| `v` | a milestone `awaits release` | `claude /release`; the push of the tag stays yours |

Each needs a clean main worktree that no live session holds, and refuses while its tab still runs.

### 7. Find a command

`:` opens the palette of every command that would act now, with its key. Type to filter, `Enter` runs the highlighted
one, `Esc` closes it.

![The command palette](images/steering-ui/palette.svg)

### 8. Watch the trend

`g` switches to the charts of the measures: the median input per session and the cached share over the last groups
of Cardinal revisions, the fixes after per issue and the findings per review by milestone, then a band per done issue
(time, tokens, tool calls, fixes, findings; `t` picks the series). `g` again shows the same numbers as a table, a third
`g` (or `Esc`) goes back to the panels.

![The charts, measured on the Cardinal repository itself](images/steering-ui/charts.svg)

The measure reads the Claude Code transcripts, about a minute each reader on a long history: the screen shows the
last measure at once, measures again in the background when it is over an hour old, and on `m`. The numbers are
trends with their sample, never a pass or a fail: [`skill:evaluate-harness`](evaluation.md) reads the rest.

## Keys

| Key | Where | Does |
|---|---|---|
| `↑` `↓`, `k` `j` | panels | move the selection |
| `Tab` | panels | switch between the queue and the worktrees |
| `n` | panels | select the issue `next-issue` offers |
| `i` | an issue or a milestone | fold or unfold its summary |
| `o`, `O` | an issue or a milestone | read its document in the viewer, edit it in the editor |
| `Enter` | a claimed issue or a worktree, with background sessions | attach the terminal to its session |
| `s` | a ready issue, in zellij | start its session in a worktree and a tab, or resume one that ended |
| `f` | an issue `merge pending` | merge its branch into the trunk, or pull the trunk when its pull request was merged on the host (the screen also does it by itself), then clean up; on a pull request `ready to merge` or `conflicting`, start `/merge-pull-request` in a tab of its worktree (zellij) |
| `w` | an issue `merge pending` whose pull request is open, in zellij | review the pull request in a tab of its worktree |
| `u` | an issue `merge pending` with no pull request, or only a closed one | push its branch and open its pull request to the trunk |
| `e` | a merged worktree | end its session and tab, remove the worktree and its branch |
| `E` | any | `e` on every merged worktree |
| `c` | a milestone `shaped` or `idea`, in zellij | cut it into issues in a tab |
| `p` | in zellij | review the priorities in a tab |
| `a` | in zellij | audit the code in a tab |
| `v` | a milestone awaits its release, in zellij | prepare the release in a tab |
| `:` | panels | the command palette |
| `g` | any | panels → charts → table of the measures → panels |
| `t` | charts | the next series of the band `by issue` |
| `m` | charts, table | measure again |
| `r` | any | read the project again |
| `Esc` | any | close the palette, go back to the panels, or quit from the panels |
| `q`, `Ctrl+C` | any | quit (once the running task ended) |

## Command line

Each action runs from a shell too, the project of the current directory, exit 1 when nothing was done:

| Option | Does |
|---|---|
| (none) | the screen |
| `--print` | prints the screen once as text, the table of the measures under the worktrees (exit 1 when a panel could not be read) |
| `--start <stem>` | `s` (from a shell of the zellij session) |
| `--merge <stem>` | `f` |
| `--review <stem>` | `w` |
| `--open-pr <stem>` | `u` |
| `--rebase <stem>` | the rebase the screen runs by itself on a pull request `conflicting` |
| `--end <stem>`, `--end-merged` | `e`, `E` |
| `--release`, `--prioritize`, `--audit`, `--cut <milestone>` | `v`, `p`, `a`, `c` |

| Variable | Replaces |
|---|---|
| `CARDINAL_UI_CARDINAL` | the `cardinal` of the `PATH` |
| `CARDINAL_UI_ZELLIJ` | the `zellij` of the `PATH` |
| `CARDINAL_UI_CLAUDE` | the `claude` of the `PATH`, for the background sessions |
| `CARDINAL_UI_GH` | the `gh` of the `PATH`, which reads and opens the pull requests |
| `CARDINAL_UI_VIEWER` | the viewer of `o` (`glow -p`, else `$PAGER`, else `less`) |
| `VISUAL`, `EDITOR` | the editor of `O` (else `xdg-open`) |
| `CARDINAL_UI_NOTIFY` | `notify-send`, run with the title `<branch> waits` and the reason |
| `CARDINAL_UI_THEME` | the theme file, `$XDG_CONFIG_HOME/cardinal-ui/theme.toml` by default |
| `XDG_CACHE_HOME` | where the usage limits and the measures go, read only when it is an absolute path; `~/.cache` by default |

## Troubleshooting

| You see | Do |
|---|---|
| `start needs zellij: run cardinal-ui in a zellij session` (or `release`, `prioritize`, `audit`, `cut`) | run the screen inside zellij |
| `.claude/cardinal.local.toml: …` and exit 1 | fix the `ui_sessions` or the syntax of that file in the main worktree |
| `claude --bg: exit 1: Workspace not trusted…` | run `claude` once in the main worktree and accept the prompt; the worktree just lent stays on its branch: hand it back (`cardinal run worktree release <path> --force`) before `s` again |
| `<stem>: session asleep: claude attach <id>` | run that command: the session goes on there |
| a panel holds the error of a tool, or a `version` other than 1 | the project is pinned to a revision without `--json`: `cardinal update` |
| `limits unknown` on the worktrees | set the `statusLine` of the user settings ([Install](#install)), then let a session answer once |
| `<command>: no answer after 5 s (zellij session renamed?)` | zellij did not answer: check that the session runs, then `r` |
| a key does nothing | the help line and the palette list only the keys that would act; pressed anyway, a key says why on the status line |
| `the measure panicked`, `notify: …`, `theme: line <n> ignored` | the status line names the cause; the screen goes on |

## Reference

What follows is the detail of each panel and action, as the specs state it.

### The panels

`cardinal-ui` shows the project of the current directory (the root of its work tree) in one terminal screen, in two
panels (the measures have a screen of their own, below):

| Panel | Read from | Each line |
|---|---|---|
| Queue | `cardinal run next-issue --json`; `cardinal run roadmap --open --json`, the released milestones left out; `cardinal run release --json` when one of them is `done`, again only once `HEAD`, a tag or the roadmap changed | a section per milestone, in the order of the roadmap, then the milestones it does not list, then `No milestone`: a heading after `■ `, an empty line above it but the first, in `accent` and bold on the screen (name, state, `(on hold)` after it, then `awaits release v<version>` when `release` would list it, the version it proposes, bare when it proposes none, open issues over the listed ones), then its open issues as a tree, each under the first open issue of its milestone it depends on (`├─ `, `└─ `); per issue, in aligned columns, `>` before the issue offered, a spinner before the stem while the session of its claim works (`⠿` in `--print`) or `‖` while its worktree waits for the user, stem, priority, state, what takes it (`claimed in <worktree>`, `, session ended`, `merge pending`, a branch), `pr #<n> open`, `merged` or `closed` after `merge pending` for the newest pull request of its branch, an open one followed by `pipeline pending`, `ready to merge`, `checks failed` or `conflicting`, `pr #<n>` a link to the pull request in a terminal that supports OSC 8 hyperlinks (plain in `--print`), `tab` when a tab of the current zellij session bears its stem, `also after <stems>` for its other open dependencies; on a screen narrower than an issue row, the stems cut with `…` so the priority and the state stay shown, and what follows the state on rows under the stem that carry its tree on, all of them highlighted when the issue is selected (`--print` keeps one row per issue); the errors of the tools above the sections, the problems of the issue files under them, after `!` |
| Worktrees | `git worktree list` and the lock of each (`workspace-lock`) | path, branch (`merged` after it when the trunk holds the close of the issue of that name), the session holding the lock (`ended` when its process is gone) or `free`, then `waiting since <HH:MM>: <reason>` (its date before it when not today) while that session waits for the user (the mark of the `session-wait` hooks); on a screen narrower than a worktree row, the paths cut with `…` and the branch and what follows it on rows under the path, all of them highlighted when the worktree is selected (`--print` keeps one row per worktree) |

The top border of the queue ends with the mark ` ✦ Cardinal ` in `accent`, on the screen and in `--print`, left out when
the panel is too narrow to hold it next to its title.

It reads the project again every 2 seconds and on `r`, on a thread of its own so a slow `cardinal run` (a build of
a local source) never keeps a key from being answered, and quits on `q`, `Esc` (from the panels) or `Ctrl+C`. A tool
that fails, prints no JSON or a `version` other than 1 (a project pinned to a revision without `--json`) shows its
error in its panel. The `cardinal` it runs is the one on the `PATH`, or the program `CARDINAL_UI_CARDINAL` names;
`next-issue` still drops the claims of the issues the trunk closed, as it does for the agent.

### Summaries and documents

`i` unfolds, between the queue and the worktrees, a panel titled with the title of the selected issue that holds its
goal (the `# Goal` section of the issue file of this work tree, its code blocks left out, a row per paragraph and list
item, wrapped, at most a third of the screen, then `pr: <url>` for an issue whose pull request was read), or, on the heading of a milestone, titled with its name and holding its
state (with the reason of its hold), its `Goal:` and its `Why:`, and folds it again; folded when the screen starts, it
follows the selection and waits while the selection is in the worktrees.

`o` on an issue or the heading of a milestone hands the terminal to a viewer of its Markdown document (the issue file,
in the worktree of the session that takes it when it holds one, or the `roadmap` document of the milestone), and `O`
to an editor, the screen drawn again once the program exits, a task running meanwhile ([ADR
0034](adr/0034-the-steering-ui-hands-its-terminal-to-the-viewer-and-the-editor.md)): the viewer is the command of
`CARDINAL_UI_VIEWER`, else `glow -p`, else `$PAGER`, else `less`; the editor `$VISUAL`, else `$EDITOR`, else
`xdg-open`; one that exits non-zero leaves `<program>: exit <n>` on the status line, and a `Ctrl+C` typed in it stays
its own.

### Usage limits

The usage limits of the Claude plan (the 5-hour and the weekly one) come from Claude Code alone, which hands them to
its status line command ([specs/status-line.md](../specs/status-line.md)): `cardinal tool status-line`, the installed
binary, runs in any directory, a project of Cardinal or not.

After each answer of a session, it prints `5h 42% · 7d 13%` in Claude Code and records both limits in
`~/.cache/cardinal-ui/usage.json` (under `XDG_CACHE_HOME` when it is absolute), one file for every project since the
limits belong to the account, never moving a limit back to the older answer of another session; an input with no
limit (no subscription, no answer yet) leaves the file as it was. It reads no credential and reaches no network.

The top border of the worktrees panel ends with them, read again with the project, on the screen and in `--print`:
`5h used 42% · resets 14:30 · 7d used 13% · resets Mon 09:00 · read 12:40` (local time, the weekday before a reset
that is not today, `read` the time the file was written, its date before it when not today); a limit the file lacks
or whose reset has passed reads `5h unknown`, a missing or unreadable file `limits unknown`; a border too narrow for
them leaves out the `read` time, then shows its title alone, and `--print` widens to hold them.

### Notifications

While the screen runs, a worktree that starts to wait for the user (a new mark, or one of another session or time)
sends one desktop notification, `<branch> waits` with the reason as its body, through `notify-send` or the program
`CARDINAL_UI_NOTIFY` names, run with these two arguments; the waits found by the first read send nothing, and a
program that fails, or a notification that panics (`notify: the notification panicked: <message>`), shows
`notify: <cause>` on the status line the first time only. `--print` notifies nothing. A project that turns off the
feature `session-wait` shows no session waiting.

### Start an issue

Run in a zellij session, it starts the work of an issue (ADR 0031): select it in the queue (arrows, `j`, `k`) and
press `s` (the selection follows its issue across the reads, and `q` during a start quits once it ended; it also
rests on the heading of a milestone `roadmap` lists, where `s` and `f` act on nothing). The screen opens on the issue
`next-issue` offers, and `n` selects it again from anywhere, the worktrees panel included (`n: no issue is ready to
start` when it offers none).

A ready issue nothing takes gets a worktree of the pool (`cardinal run worktree lend <stem>`: the first free one of
`<main worktree>-1` to `<main worktree>-<n>`, `n` the `worktree_pool` of `[project]`, 3 by default, else the next one
opened; on a branch `<stem>` cut from the trunk, ADR 0040) and a zellij tab named after it, running `claude "/issue-workflow issues/<stem>.md"`; the session
claims the issue at step 0 of `issue-workflow` and its validation stops stay in Claude Code. A ready issue whose claim
names a session that ended (quit, crashed) is resumed instead: the tab opens in the worktree of the claim, with no
`worktree lend`, and the new session takes the claim back; when `git worktree list` no longer lists that worktree,
nothing starts and the status line names `cardinal run issue-claim --release <stem>`, which frees the claim; nor does
it start while a live session holds the lock of that worktree. The status line says what started or why nothing did
(outside zellij, an issue taken or not ready, the failed step). `cardinal-ui --start <stem>` does the same from a shell
of the zellij session (exit 1 when nothing started).

It lists the tabs with `zellij action list-tabs --json`, through the `zellij` on the `PATH` or the program
`CARDINAL_UI_ZELLIJ` names, each call addressed to the session the UI runs in by the name zellij records for it now
(its `session-metadata.kdl`, found from the `zellij --server` the UI descends from), so a session renamed since its
pane opened still answers; the `ZELLIJ_SESSION_NAME` of the pane when that record cannot be found. A `zellij` call
that has not answered within 5 seconds is killed and fails with `<command>: no answer after 5 s (zellij session
renamed?)`: the read shows no `tab`, a key says it on the status line.

It reads the pull request of each `merge pending` branch with `gh pr list --head <branch> --state all --json
number,state,url,statusCheckRollup,mergeable,headRefOid,baseRefName --limit 1`, through the `gh` on the `PATH` or the program `CARDINAL_UI_GH` names,
again only once the set of those branches changed or a minute passed, as the host limits its calls. A `gh` that is
missing, not logged in, fails or has not answered within 10 seconds shows no pull request and no error. The checks of
an open pull request fold into one state of its pipeline: `checks failed` when one failed, was cancelled or timed out,
else `pipeline pending` while one is queued or running, else `ready to merge` (all passed, or none). An open pull
request the host reads in conflict with its base shows `conflicting` instead (`mergeable` `CONFLICTING`; `UNKNOWN`
while the host computes it shows the pipeline).

### Merge an issue

An issue closed on its branch with `merge_back = "local"` waits `merge pending` until the trunk holds the close. `f`
on it in the queue, or `cardinal-ui --merge <stem>`, merges it, from any worktree of the project: in the main
worktree, `git merge --ff-only <branch>` (the branch of its claim), then `cardinal check`, whose failure keeps the
merge and prints the line naming the install it needs (exit 1). It merges nothing (exit 1, saying why) when the issue
is not `merge pending`, its branch does not hold the commit of its close yet (`issues/done/<stem>.md`), the repository
is bare, the main worktree is detached, has uncommitted changes or untracked files, or a live session holds its lock.

When the trunk is not an ancestor of the branch (another issue was merged since), it first runs `cardinal run
rebase-issue <stem>`, then `cardinal run project-check` in the worktree of the branch, and merges only once both pass
(`rebased and merged ...`); its session is ended first when it only waits. A conflict `rebase-issue` cannot settle, a
live session in that worktree or a pushed branch merges nothing, the rebase aborted, and a failing project check keeps
the rebase but merges nothing. The status line says what was merged or why nothing was. The next read drops the claim
(CLM-6).

When the pull request of the branch was merged on the host (`gh` reads it `merged`), it pulls the trunk instead:
`git fetch` of the remote the trunk tracks (no password prompt, 60 s at most), then `git merge --ff-only` to its
branch there, then `cardinal check` (`pulled <stem>
(pr #<n>) into <trunk> from <remote branch>`). It pulls nothing when the trunk tracks no remote branch, the remote
branch does not hold the close of the issue, the branch of the issue has commits the remote lacks (made after its pull
request was merged), or the trunk has commits the remote lacks (push or drop them first). A
squash or a rebase on the host leaves the branch out of the trunk's history: the end below still counts it merged,
by the rule of `worktree close`.

With `merge_back = "pull-request"` (or no key), that pull is the only way `f` and
`--merge` move the trunk: a pull request open, closed or not read (`gh` absent, failing or silent) merges nothing and
says what to do instead (wait for its checks, `w` to fix them, or `u`), so the trunk never gets commits its protected
remote would refuse. On a pull request open whose checks passed (`ready to merge`), or `conflicting` whatever its
checks, `f` and `--merge` instead open, in
zellij, a tab `merge-<stem>` in the linked worktree of its branch running `claude "/merge-pull-request <stem>"`, with
the guards and the end of the waiting session of `w` below (`started the merge of <stem> in <path>`): the merge on the
host stays the skill's, confirmed by the user; the UI never runs `gh pr merge`. Once a read shows the pull request
`merged`, the screen runs that pull and the end of the worktree by itself, `pulling <stem>…` on the status line, when no
other task runs, one issue per read and once per issue while it runs: a pull refused (a dirty main worktree) is shown
once, then waits for `f`. `--print` pulls nothing. The UI reads the key from the `merge_back` of `next-issue --json`, or from `.claude/cardinal.toml` itself
when tools pinned to an older revision print none; a value other than `"local"` and
`"pull-request"` merges nothing.

### Rebase a conflicting pull request

`cardinal-ui --rebase <stem>`, on an issue `merge pending` whose pull request reads `open` and `conflicting` in a
project that merges back by pull request, rebases its branch onto the base of the host and replaces the pushed branch:
in the linked worktree of the branch, it ends the session that only waits there (as `f` does before a rebase), fetches
the base alone (`git fetch --quiet <remote> <baseRefName>`, `<remote>` the one the trunk tracks), then runs
`cardinal run rebase-issue <stem> --onto <remote>/<base> --push`, which settles the lines both sides added at one
place and the adjacent lines each side changed, and pushes with a lease. It prints what the tool printed
(`settled <file>; rebased <branch> onto origin/main; pushed <branch> to origin/<branch>`). A conflict the tool cannot
settle, or its refusal, exits 1 with its line followed by `; /merge-pull-request <stem> settles it (f)`: `f` opens that
skill in a tab of the worktree. It refuses, rebasing nothing, a pull request not in conflict (`UNKNOWN` while the host
computes it included), none read, a local `merge_back`, a trunk that tracks no remote branch, a tab `merge-<stem>` or
`review-<stem>` still open, a worktree with uncommitted changes, or a session at work in the worktree. Neither the
fetch nor `rebase-issue` and its push ask for a password; `rebase-issue` is killed after 10 minutes.

The screen runs that rebase by itself at a read that shows such a pull request, when no other task runs, after the
pulls of merged pull requests and one task per read, `rebasing <stem>…` on the status line: once per head of the
pull request, so a conflict it cannot settle is shown once and waits for `f`, and a pull request in conflict again
after another merge, its head the one pushed, is rebased again. A tab `merge-<stem>` or `review-<stem>` still open on
the issue is never ended: the rebase is refused while it runs. `--print` rebases nothing.

### End a merged worktree

Once the trunk holds the close of an issue, the UI ends what the issue left: `f` does it right after a merge whose
`cardinal check` passed; for an issue merged by hand, `e` on its worktree (`Tab` moves the selection to the worktrees
panel, the arrows within it; `s` and `f` act on the queue), or `cardinal-ui --end <stem>`, does it alone. From any
other worktree of the project, it ends the session of the linked worktree on the branch `<stem>` and its tab, then hands the
worktree back (`cardinal run worktree release <path>`, run in the main worktree): a worktree of the pool is detached
at the trunk for the next issue and its branch deleted, any other removed with its branch; after `f`, the worktree of
the branch of the claim.

In a zellij session, the tab named `<stem>` whose pane runs `claude /issue-workflow issues/<stem>.md` (the one `s`
opened, found with `zellij action list-panes --json --all`) is closed, or that pane alone when the tab holds others,
and so are the tabs `review-<stem>` and `merge-<stem>` of `w` and `f`; a
session with no such pane (its command exited, or a zellij without `list-panes`) gets `SIGHUP`, unless its process
started after the lock was written: that number was taken by another process, which gets no signal. Either way
`claude` runs its `SessionEnd` hooks before it exits; the end waits at most 10 seconds for it.

It ends nothing (exit 1, saying why) when no linked worktree is on that branch, the main worktree is detached, the
trunk lacks `issues/done/<stem>.md`, the branch has commits the trunk lacks (made after its close was merged; a squash or a rebase on the host counts as
merged, by the rule of `worktree close`), git cannot tell whether it is merged, the
worktree is locked by `git worktree lock` (its directory gone or not), has uncommitted changes or untracked files,
holds another worktree (one under an ignored directory, which `git status` does not list), the UI runs inside it, or
its session is at work (it runs and does not wait for the user). A worktree whose directory was removed by hand skips
the checks that run in it (its session is still read from the lock its git directory keeps), and `worktree release`
removes it and its branch, leaving the other worktrees whose directory is gone. A step that fails stops the end and
names what the steps before it did.

`E`, whatever is selected, or `cardinal-ui --end-merged`, runs that end on every linked worktree marked `merged` (the
trunk holds the close of its branch), one after the other, going on after one it refuses: it says `ended <branch>` or
`kept <branch>: <why>` for each (on the status line, parted by ` | `, or one line each on stdout, exit 1 when it kept
one), or `no merged worktree`. A worktree that now serves another, open issue is not `merged` and stays.

### Release, priorities, audit and cut

Each opens a zellij tab in the main worktree running `claude` on a skill, which keeps its own stops. Each opens
nothing (exit 1, saying why) outside zellij, when the repository is bare, or the main worktree is detached, has
uncommitted changes or untracked files or a live session holds its lock, when the project turned the skill off, or
while its tab still runs that `claude` (`zellij action list-panes`).

| Key, option | Tab | Runs | Also refused when |
|---|---|---|---|
| `v`, `--release` | `release` | `claude /release`: `skill:release` keeps the version, its reread, its review and the tag; one release covers every milestone awaiting it, so `v` needs no selection | `cardinal run release --json`, run in the main worktree, lists no milestone and is not `prepared` (a release committed but not tagged waits for its tag), or fails; with the skill off, run the steps `cardinal run release` prints |
| `p`, `--prioritize` | `prioritize` | `claude /prioritize-issues`: the skill proposes the changes of `priority` and `depends_on`, waits for the user and commits them; the UI writes no front matter itself | `cardinal run next-issue --json`, run there, lists no open issue or fails |
| `a`, `--audit` | `audit` | `claude /audit-code`: the skill audits the repository, proposes its findings, waits for the user and writes the issues they validate | the main worktree has no `skill:audit-code` (`run cardinal sync`) |
| `c` on a milestone, `--cut <milestone>` | the name of the milestone | `claude "/create-issue cut the milestone <milestone> into issues"`: the skill proposes the issues, agrees the goal of an `idea` one with the user, waits for their agreement and commits them | `cardinal run roadmap --open --json`, run there, lists no milestone of that name or fails, or its state is neither `shaped` nor `idea` |

### Review of a pull request

`w` on an issue of the queue, or `cardinal-ui --review <stem>`, on an issue closed on its branch (`merge pending`) whose
pull request is open, opens a zellij tab `review-<stem>` in the linked worktree that has that branch checked out,
running `claude "/review-pull-request <stem>"`: the skill reviews the pull request, fixes and pushes; its report names
the `/merge-pull-request` the user then types in the same tab, where the merge waits for their confirmation. The session
of the issue that only waits for the user in that worktree (its wait mark, a clean worktree) is ended first, its tab
closed, as before the rebase of a merge; the line then starts with what that end did. Nothing opens (exit 1, saying why)
outside zellij, on an issue not `merge pending`, a branch no linked worktree has checked out or whose directory is gone,
a pull request merged, closed or not read (`gh pr list --head <branch>`, 10 s), a worktree without
`skill:review-pull-request`, a `review-<stem>` tab still running that `claude`, or a session at work there (no wait
mark) or a dirty worktree. The end of the worktree (`e`) closes that tab too.

### Pull request of a ready branch

`u` on an issue of the queue, or `cardinal-ui --open-pr <stem>`, on an issue closed on its branch (`merge pending`) that has no pull request, or only a
closed one, pushes that branch to the remote the trunk tracks (`git push -u`, no prompt, 60 s) then opens its pull
request to the trunk with `gh pr create`: titled after the issue, its body the `- done:` items of its tracking; the
line names the URL. It serves the branch whose issue session could not open it (no `gh`, no remote, a project that
merges back locally but wants this branch reviewed on the host). Nothing is pushed (exit 1, saying why) on an issue not
`merge pending`, a branch without the close, a detached main worktree, a trunk that tracks no remote branch, a branch
the trunk's upstream, as last fetched, is not an ancestor of (rebase it first: the UI rebases nothing), a pull request
open or merged, or a `gh` that cannot list them; a failed `gh pr create` is named after the push it follows.

### Help line, palette and status line

`s`, `f`, `w`, `u`, `e`, `c`, `E`, `v`, `p` and `a` start nothing, and show no refusal, while a start, a merge, an end, a
release start, a review start, the opening of a pull request, an audit start or a cut start runs, and `q` then quits once it ended, printing the
result of that task.

The help line under the panels offers `: commands`, the arrows, `Tab` and `q`, then `i` on an issue or a milestone of
the queue, `n` while the issue `next-issue` offers is not selected, and only the keys of the tasks that would act on
what is selected: `s` on an issue it would start (in zellij), `f` on an issue `merge pending` (with `merge_back = "pull-request"`, once its pull request reads `merged`, or `ready to merge` or `conflicting` in zellij), `w` on one whose pull request is open (in zellij), `u` on one with
no pull request or only a closed one, `e` on a merged
worktree, `c` on a milestone it would cut (in zellij), none of them while a task runs; a key it leaves out still
refuses with its reason when pressed, and `--print` shows the line of the issue the screen opens on. The keys that act
whatever the selection (`E` while a worktree is merged, `v` while a milestone awaits its release in zellij, `p` while
the queue lists an open issue in zellij, `a` in zellij, `r` and `g`) are listed in the palette.

`:` opens over the panels the command palette: the commands of the help line, `o open` and `O edit` after `i summary`
on a row whose document is found, then `E`, `v`, `p` and `a` under the same conditions, then `r refresh`, `g charts`
and `q quit`, each with its key; typing filters them by name (whatever the case, `Backspace` widens again), the arrows
move the highlight (the list scrolls on a short screen), `Enter` runs the highlighted one as its key would, `Esc`
closes it; while it is open, the letters go to the filter and only `Ctrl+C` quits.

What an action did or why it refused, a failed notification and an ignored theme line go on the status line, rows of
its own above the help line, drawn only while it holds a message and kept until a task, or a key that starts one,
replaces it (a failed notification until the screen quits): an error in `fail`, a task done in `pass`, a task that
runs and `quitting once the task ends…` in `text`; a task that panics shows `the task panicked: <message>` as an error
and frees the keys, the screen going on. On a narrow terminal it wraps: a message that does not fit after the one
before it goes to the row below, up to a third of the screen, the errors first when even that is too few rows.

### Measures and charts

A measure runs `cardinal run session-metrics` and `delivered-quality <main worktree> --summary` (the repository its
sessions resolve to), its rows per issue kept in `issues.tsv`, into
`$XDG_CACHE_HOME/cardinal-ui/<project>-<hash of its path>` (under `~/.cache` when it is unset or not absolute), outside the project since
the rows name projects and issues, then `cardinal-report --project <project> --last 4 --json`, the same with `--last
12` for the charts (`revisions.json`) and `cardinal-report --by milestone --json` beside them. The readers take about
a minute each on a long history of transcripts, so the screen shows the last measure at once and measures again, on a
thread of its own, when it starts and the last one is over an hour old, and on `m` of the charts and the measures
screens: `measuring…` heads the table meanwhile, and a failed step shows its error above the last measure, whose files
stay as they were, a measure that panics `the measure panicked: <message>`, `m` measuring again. `--print` measures
first when the measure is over an hour old.

`g` switches the screen to four bar charts of the last measure, then to the table of the measures, then back to the
panels ([specs/steering-ui-charts.md](../specs/steering-ui-charts.md)):

- The charts draw the median input per session and the cached share over the last twelve groups of revisions, the
  fixes after per issue and the findings per review per milestone (the issues of no milestone left out), each bar
  from zero with its number and its sample, a group `too few` unbarred, a chart too tall for the terminal showing its
  newest rows.
- Under them, the band `by issue` draws from `issues.tsv` the time, input tokens, tool calls, fixes after and
  findings of each done issue, one column per issue in the order of the closes, the newest on the right, with the
  largest and the last value of each series and the days of the first and last issue drawn, an empty cell (no
  session, or no counted review for the findings) a `·`, as many series as the terminal holds (at least one) from the
  one `t` picks.
- The table reads `measured <HH:MM>`, then per group of the last four groups of revisions of the project its sessions
  and the medians of input tokens (with the share read from cache), output tokens, peak context (with the sessions it
  rests on) and validations, or `too few`, and per milestone its done issues, the fixes after per issue, the findings
  per review (with the reviews counted) and the input tokens per issue (with the issues of known tokens).

On both, `Esc` goes back to the panels, `q`, `r` and `m` work, `t` on the charts, and the other keys wait; on the
panels, `m` does nothing. The numbers are trends with their sample, never a pass or a fail: `skill:evaluate-harness`
reads the rest of the report.

### Theme

It draws in the colors of a theme file, read once when it starts and never written: the file `CARDINAL_UI_THEME`
names, else `$XDG_CONFIG_HOME/cardinal-ui/theme.toml` (`~/.config/...` when unset or relative), one `<role> =
"#rrggbb"` line per role, blank lines and `#` comments allowed, so a theme generator can write it:

```toml
background = "#1e1e2e"
accent = "#89b4fa"   # titles, the mark, the issue offered
```

| Role | Default | Drawn on |
|---|---|---|
| `background`, `text` | the terminal's | the screen, the lines of the panels, a message of the status line that is neither an error nor a success |
| `surface` | the terminal's | the help line and the status line above it |
| `border` | the terminal's | the borders of the panels |
| `muted` | dark gray | the help, `free`, `ended` |
| `accent` | cyan | the titles, the `>` of the issue offered |
| `selection` | reversed video | the selected line, across its panel (its background when set) |
| `pass`, `fail`, `warn`, `info` | green, red, yellow, blue | `ready`, `merged` (a worktree, a pull request) and a task done on the status line; `blocked` and the errors, those of the status line included; `on hold`, the waits and a pull request `closed`; `awaits release`, `merge pending`, a pull request `open`, `measuring…` |

A role the file does not set keeps its default, an ANSI color that follows the palette of the terminal; with no file,
it draws in those. A line it cannot read (not such a line, an unknown role, a color other than `#rrggbb`) is ignored,
its role left as the lines before it set it, and named `theme: line <n> ignored: <cause>`; a file it cannot read, or a
missing one `CARDINAL_UI_THEME` names, is named `theme: <path>: <error>`, every role at its default; both go on the
status line of the screen (the first one, with `(+<k> more)`) and on the stderr of `--print`, which prints no color
and whose exit code it leaves as it is.

### Background sessions (experimental)

By default the sessions run in zellij tabs. With this in `.claude/cardinal.local.toml` of the main worktree (personal,
ignored by git), they run as background sessions of Claude Code, with no zellij
([ADR 0039](adr/0039-the-steering-ui-may-run-its-sessions-in-the-background.md)):

```toml
[project]
ui_sessions = "background"   # "zellij", or no key, to go back
```

The setting is read when the screen starts; another value stops it (exit 1). Going back is the setting alone: a
session still running shows as before, and `e`, `E`, `f` and `w` end it with `SIGHUP`.

| | zellij tabs | background sessions |
|---|---|---|
| `s`, `v`, `p`, `a`, `c`, `w`, `f` start | a tab running `claude <message>` | `claude --bg --name <tab name> <message>`, its edits in place (`bgIsolation` `none` in the main worktree) |
| you reach it | the tab | `Enter` on its issue or worktree (`claude attach`); `Ctrl+Z` gives the screen back, the session goes on |
| it is ended | the tab or pane closed, else `SIGHUP` | `claude stop`, else `SIGHUP` |
| a second one is refused | a tab still runs it | a session of that name runs in that directory |
| a call is bounded to | 5 s | 5 s (`claude agents`, `claude stop`), 30 s (`claude --bg`) |

Claude Code stops the process of a session idle for about an hour. It then reads `asleep`: `Enter`, or `s` on its
issue, reopens it. Meanwhile its lock names a dead process, so another session may take the worktree. `s` never starts
a second session on an issue whose session is asleep: with zellij tabs, and from `--start`, it names `claude attach
<id>`. A `v`, `p`, `a`,
`c`, `w` or `f` starts a new one, the one asleep staying in the list of Claude Code.

It is experimental: background sessions are a research preview of Claude Code, an attached one is always fullscreen,
and a short request to a Haiku-class model sums up the row at each end of a turn. Claude Code asks for the repository
to be trusted first (run `claude` in it once).

### What it writes

Apart from a start (of an issue, a release, a review, an audit or a cut), a merge, an end and its cache of measures,
it writes nothing (it reads its theme file, never creates it).

The specs: [steering-ui.md](../specs/steering-ui.md), its queue in
[steering-ui-queue.md](../specs/steering-ui-queue.md), its actions in
[steering-ui-actions.md](../specs/steering-ui-actions.md), the merge in
[steering-ui-merge.md](../specs/steering-ui-merge.md), the end in [steering-ui-end.md](../specs/steering-ui-end.md),
the charts in [steering-ui-charts.md](../specs/steering-ui-charts.md), the theme and the status line in
[steering-ui-screen.md](../specs/steering-ui-screen.md), the palette in
[steering-ui-palette.md](../specs/steering-ui-palette.md), the documents in
[steering-ui-documents.md](../specs/steering-ui-documents.md), the calls to zellij in
[steering-ui-zellij.md](../specs/steering-ui-zellij.md), the background
sessions in [steering-ui-background.md](../specs/steering-ui-background.md); the decisions in ADR
[0030](adr/0030-the-steering-ui-is-a-crate-of-its-own.md), [0031](adr/0031-the-steering-ui-drives-zellij-from-outside.md),
[0033](adr/0033-the-cli-and-the-ui-share-the-rules-of-the-worktree-state.md),
[0034](adr/0034-the-steering-ui-hands-its-terminal-to-the-viewer-and-the-editor.md) and
[0039](adr/0039-the-steering-ui-may-run-its-sessions-in-the-background.md).
