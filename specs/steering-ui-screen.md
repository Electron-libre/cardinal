---
id: SUS
status: accepted
adrs: [0030]
---

# Steering UI screen

## Intent

How the screen of `cardinal-ui` (STU) draws: the colors of its roles, read from a theme file the user writes, and the
status line that shows what an action did or why it refused.

## Requirements

### Behaviour

- **SUS-1** (deterministic) `cardinal-ui`, run as a screen, must draw its panels in the roles of the theme of SUS-4: the borders in `border`, the titles in `accent`, the lines in `text` on `background`, the selected line on `selection` across the whole inner width of its panel, the help in `muted` on `surface`, the status line as SUS-2 says, and the words of the table under SUS-5 in their role, and `--print` none of these colors nor any escape sequence.
- **SUS-2** (deterministic) The status line of the screen (what an action of SUA or SUE did or why it refused, a notification that failed (STU-30), an ignored theme line (SUS-5)) must be drawn on rows of its own (SUS-3), above the help line and only while it holds a message, on `surface` across the whole width: an error (a task that failed or refused, a key that starts nothing and says why, a failed notification, an ignored theme line) in `fail`, the result of a task that succeeded in `pass`, the others (a task that runs, `quitting once the task ends…`) in `text`, each message of the line in its own role when it holds several; it keeps its message until a task or a key that starts one replaces it, a failed notification until the screen quits, a read of STU-2 leaving it as it is.
- **SUS-3** (deterministic) The status line of SUS-2 must show every one of its messages whatever the width of the terminal: a message that does not fit after the one before it starts a row of its own below it, one wider than the screen goes on over the rows under it, the line taking as many rows as its messages need, at most a third of the height of the screen (one row at least), the panels keeping the others; a line that needs more rows than that shows its errors first, the others after them as long as they fit.
- **SUS-6** (deterministic) The screen of STU-1 and `--print` must show the mark of Cardinal, ` ✦ Cardinal `, at the right end of the top border of the queue panel, against its corner, the screen drawing it in `accent`, taking no row of its own; a panel too narrow to hold its title, the mark and one cell of border between them shows its title alone.
- **SUS-7** (deterministic) A task of a key of SUA, SUM or SUE (SUA-6) that panics must end like a task that failed: the status line of SUS-2 reads `the task panicked: <message of the panic>` in `fail`, the keys of SUA-6 start a task again, `q` pressed during it quits once it has panicked and prints that line on stderr, and the screen stays drawn in the terminal until the user quits, the panic printing nothing over it.
- **SUS-8** (deterministic) A measure of STU-17 or a notification of STU-30 that panics must end like one that failed, the screen staying drawn and the panic printing nothing over it: the measure leaves the `Measures` panel showing `the measure panicked: <message of the panic>` above the last measure, as STU-19 shows a failed step, and `m` measures again; the notification leaves the status line showing `notify: the notification panicked: <message of the panic>` as STU-30 shows a failed one, the first time only.
- **SUS-9** (deterministic) On the screen, when a row of the worktrees panel (STU-7, STU-13, STU-23) is wider than the inner width of the panel, the worktree rows must fit that width instead of being cut at its border, so a terminal that is not full screen still shows whether each worktree is `free`, merged, held by a session that ended or waiting for the user: the paths cut with `…` to that width; the branch and what follows it go after the path on its row while they fit, the branch at one column, two after the widest path whose branch fits after it, on every row where it fits there (a path as wide as the panel leaves the other rows whole), the rest on rows of their own under the path, opening with two spaces, broken between the words the row separates by two spaces (the branch, `merged`, the session, its wait), a word wider than such a row starting a row of its own and broken at its spaces; the selection of SUE-1 highlights every row of the selected worktree and keeps them shown, its first row when the panel cannot hold them all. When every worktree row fits the panel, they read as STU-7 draws them, and `--print`, as wide as its longest line (STU-4), keeps one row per worktree.

### Contract

- **SUS-4** (deterministic) The theme must be read from the file the environment variable `CARDINAL_UI_THEME` names, else `<config>/cardinal-ui/theme.toml`, `<config>` the value of `XDG_CONFIG_HOME` when it is an absolute path, else `$HOME/.config`, once when `cardinal-ui` starts, and never created nor written; a missing file of `<config>` gives every role its default with no message. Each line of the file is blank, a comment opening with `#`, or `<role> = "#rrggbb"`, a comment after it or not, `<role>` one of the table under SUS-5; a role the file does not set keeps its default, and the last line that sets a role wins.
- **SUS-5** (deterministic) A line of the theme file that is none of those of SUS-4, names an unknown role, or holds a value other than `#` and six hexadecimal digits must be ignored, its role left as the lines before it set it, and named `theme: line <n> ignored: <cause>` (`<n>` from 1, `<cause>` one of `not a role = "#rrggbb" line`, `unknown role <role>`, `invalid color <value>`), and a file that cannot be read, or that `CARDINAL_UI_THEME` names and is missing, named `theme: <path>: <error>`, its roles all at their default: on the status line of the screen until a task replaces it, the first ignored line alone followed by `(+<k> more)` when there are others, and one per line on the stderr of `--print`, whose exit code they leave as STU-8 says.

  | Role | Default | Drawn on |
  |---|---|---|
  | `background` | the terminal's | the screen |
  | `surface` | the terminal's | the help line and the status line of SUS-2 |
  | `border` | the terminal's | the borders of the panels |
  | `text` | the terminal's | the lines of the panels, a message of the status line that is neither an error nor a success |
  | `muted` | ANSI dark gray | the help, `free`, `ended` and `session ended` |
  | `accent` | ANSI cyan | the titles of the panels, the mark of SUS-6, the headings of the queue (SUQ-5), the `>` of the issue `next-issue` offers, the turning mark of SUQ-4 |
  | `selection` | reversed video | the selected line (its background when set) |
  | `pass` | ANSI green | the state `ready`, `merged`, the result of a task that succeeded on the status line |
  | `fail` | ANSI red | the state `blocked`, the line of an error of STU-6 or STU-19, a problem of the issue files, an error of the status line |
  | `warn` | ANSI yellow | `on hold`, `(on hold)`, `waiting since <time>: <reason>`, the waiting mark of SUQ-4 |
  | `info` | ANSI blue | `awaits release`, `merge pending`, `measuring…` |

## Scenarios

- **SUS-H1** (happy; SUS-1, SUS-4) Given a theme file that sets `border = "#112233"`, when the screen draws, then the
  borders of the panels are `#112233`, the selected line has the background of `selection` up to the right border of
  its panel, and the state `ready` of an issue is drawn in `pass`.
- **SUS-H2** (happy; SUS-2) Given a merge of SUM-1 refused because the rebase of its branch met a conflict, then the status
  line reads why in `fail` on `surface` across the whole width; given a merge that succeeds, it reads
  `merged <stem> (<branch>) into <trunk>` in `pass`.
- **SUS-H3** (happy; SUS-6) Given an 80×24 terminal, when the screen draws, then the top border of the queue panel
  reads ` Queue ` at its left and ` ✦ Cardinal ` at its right in `accent`, and the queue keeps every row it had.
- **SUS-H4** (happy; SUS-9) Given a linked worktree whose path is 60 characters long, on a branch of 40 characters,
  held by a session waiting for the user, when the user opens `cardinal-ui` in a terminal 80 columns wide, then the
  row of that worktree reads its path, and the rows under it its branch, its session and
  `waiting since <HH:MM>: <reason>`; when they select it, all its rows are highlighted; `cardinal-ui --print` keeps
  them on one row.
- (SUS-7) Given a start whose task panics with `boom`, then the status line reads `the task panicked: boom` in
  `fail`, the screen is still drawn, and `s` on a ready issue starts its task.
- (SUS-7) Given a merge whose task panics after the user pressed `q`, then the screen quits and prints `the task
  panicked: <message>` on stderr once the terminal is given back.
- (SUS-8) Given a measure that panics with `boom`, then the `Measures` panel reads `the measure panicked: boom`
  above the last measure, the screen is still drawn, and `m` starts a measure again.
- (SUS-8) Given a notification that panics with `boom`, then the status line reads `notify: the notification
  panicked: boom` in `fail`, once.
- (SUS-1) Given the same theme file, when `cardinal-ui --print` runs, then its output holds no escape sequence.
- (SUS-4) Given no theme file, then every role has its default and no `theme:` line is shown.
- (SUS-4) Given `XDG_CONFIG_HOME` set to `config` (a relative path) and no `CARDINAL_UI_THEME`, then the theme is read
  from `$HOME/.config/cardinal-ui/theme.toml`.
- (SUS-4) Given two lines that set `accent`, then the last one is drawn.
- (SUS-5) Given a theme file whose line 3 reads `accent = "blue"`, when `cardinal-ui --print` runs, then stderr holds
  `theme: line 3 ignored: invalid color "blue"`, its other roles are applied and its exit code is that of its panels.
- (SUS-5) Given a line `shadow = "#000000"`, then it is named `unknown role shadow` and ignored.
- (SUS-5) Given `accent = "#111111"` then `accent = "blue"`, then the second line is named and `accent` is drawn
  `#111111`.
- (SUS-5) Given a `CARDINAL_UI_THEME` naming a missing file, then `theme: <path>: <error>` is shown.
- (SUS-5) Given a `CARDINAL_UI_THEME` naming a directory, then `theme: <path>: <error>` is shown and every role keeps
  its default.
- (SUS-5) Given three ignored lines, when the screen starts, then its status line names the first with `(+2 more)`.
- (SUS-2) Given no message, then no status line is drawn and the panels keep its row.
- (SUS-2) Given a merge that succeeded, then a notification that fails, then the status line reads the merge in
  `pass` followed by `notify: <cause>` in `fail`.
- (SUS-2) Given a refused merge, when a read of STU-2 ends, then the status line still reads the refusal.
- (SUS-3) Given an 80-column screen whose status line reads three ended worktrees of 28 columns each, then a notification
  that fails, then the line takes two rows and the second reads `notify: <cause>` in `fail`.
- (SUS-3) Given a screen 9 rows high and a status line whose messages need six rows, then it takes 3 rows, its
  errors on the first.
- (SUS-6) Given `cardinal-ui --print`, then its first line ends with ` ✦ Cardinal ┐` and holds no escape sequence.
- (SUS-6) Given a queue panel 20 columns wide, then its top border reads ` Queue ` and no mark.

## Non-goals

- Recovering the reads of the panels from a panic of their thread (STU-2): the screen quits with an error, the
  terminal given back.
- A drawing of the compass of `docs/logo/` over several rows, or the mark on the screen of the measures (SUC-6).
- The layout of the panels and the defaults of the roles of SUS-5: they may change without a requirement.
- Reading the theme again while the screen runs, other color forms than `#rrggbb` (ANSI names, 256-color indexes),
  bold or italic per role, or a theme template for a given generator: the generator writes the file.
