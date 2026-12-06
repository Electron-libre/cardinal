---
id: RMP
status: accepted
adrs: []
---

# State of the milestones

## Intent

`roadmap` shows at a glance which milestones of the `roadmap` documents are open and how far their issues went, so
the user and the agent need not read every section of the roadmap. It reads the documents and writes nothing.

## Requirements

### Behaviour

- **RMP-1** (deterministic) `roadmap` must print one row per milestone (a `## <name>` heading outside code blocks and HTML comments, its section read without the lines inside them, REL-9, both read as CommonMark reads them: a code block is fenced or indented, inside a quote or a list item or not, its fences included; a comment runs, in an HTML block, from a `<!--` to its first `-->` after the `<!` (`<!-->` and `<!--->` are whole comments) or to the end of the block, or is an inline `<!--...-->` of a paragraph or a heading, a backtick inside it opening no code span; a `<!--` inside a code span, or that no `-->` closes in its paragraph, is text; a line is inside a code block or a comment when its first character, the markers of its quotes and list items aside, is) of the `roadmap` documents of `.claude/cardinal.toml` of the current directory, in the order of the documents then of the milestones in each, as a Markdown table of the columns `milestone`, `state`, `released`, `issues` and `document`: its name, the value of its first `State:` line, the value of its `Released:` line (empty when it has none), each read without a trailing HTML comment and with a `|` written `\|`, the issues of RMP-2 and the document as the configuration writes it.
- **RMP-2** (deterministic) The `issues` cell of a milestone must read `<open>/<listed> open`, where `<listed>` counts the distinct issue files its `Issues:` list links in the `issues` directory (an anchor of the target aside) (a URL, an anchor or another document aside, resolved against the directory of the document as CLS-8 resolves them) and `<open>` those of them that do not designate an existing file directly under `issues/done/`; a milestone with no such link reads an empty cell.
- **RMP-7** (deterministic) With `--json` (alone or with `--open`), `roadmap` must print instead of the table, or of `No milestone.`, one JSON document (RMP-8) that a program reads: the milestones of RMP-1 and RMP-4, each with its state, hold, release, goal, why, document and the issues it lists, open or not, so a tool shows them without parsing the table.

### Contract

- **RMP-3** (deterministic) A milestone with no `State:` line must show `(none)` in its `state` cell, and one whose state is not `idea`, `shaped`, `in issues` or `done` its value followed by ` (unknown)`; neither is skipped.
- **RMP-4** (deterministic) With `--open`, `roadmap` must leave out the milestones that have a `Released:` line.
- **RMP-5** (deterministic) When no milestone is left to print (no `roadmap` document readable, none holding a milestone, or every one left out by `--open`), `roadmap` must print `No milestone.` instead of the table; a document that cannot be read is left out, `roadmap` exits 0 and changes no file. A `.claude/cardinal.toml` that cannot be read or parsed is reported on stderr with exit 2.
- **RMP-6** (deterministic) A milestone whose section has a field `On hold: <reason>` (read as its `State:` line) must show its state cell of RMP-1 and RMP-3 followed by ` (on hold)`.
- **RMP-8** (deterministic) The document of RMP-7 must be one object on one line with the fields `version` (the integer `1`, raised when a later revision removes or renames a field or changes the type of its value) and `milestones` (one object per milestone, in the order of RMP-1, `[]` when none is left, with the fields of the table below).

| Field | Value |
|---|---|
| `name` | its name (RMP-1) |
| `state` | the value of its first `State:` line as RMP-1 reads it, with no ` (unknown)` nor ` (on hold)`; `null` when it has none |
| `on_hold` | the reason of its `On hold:` field (RMP-6), `""` when empty, `null` when it has none |
| `released` | the value of its `Released:` line, `null` when it has none |
| `goal` | the value of its first `Goal:` field as its `State:` line is read, followed by the non-blank lines right under it indented deeper than it that open no list item (`- `, `* `, `+ `), each trimmed, joined by one space; `null` when it has none |
| `why` | its `Why:` field, read as its `goal` |
| `document` | the document, as the configuration writes it |
| `issues` | one object `{"path", "stem", "open": true or false}` per issue file RMP-2 counts, sorted by path, each once: its path from the project root (`/` between the components), its file name without `.md`, and whether RMP-2 counts it open |

- **RMP-9** (deterministic) The `Issues:` list of a milestone that RMP-2, RMP-8 and CLS-8 read must be the lines under its first `Issues:` field that open with a space or a tab, up to the first non-blank line that does not: a blank line between two of its items (a loose list, which lets two closes rewrite neighbouring items with no merge conflict) ends none of it.

## Scenarios

- **RMP-H1** (happy; RMP-1, RMP-2, RMP-3) Given the `roadmap` documents of a project holding milestones that list
  their issues, when the user runs `roadmap`, then it prints one row per milestone in the order of the documents,
  with its state and how many of its issues are still open.

- **RMP-H2** (happy; RMP-7, RMP-8) Given the `roadmap` documents of a project, when a program runs `roadmap --json`,
  then it reads each milestone with its state and the issues it lists, open or closed, without parsing the table.

- (RMP-1) Given `roadmap = ["ROADMAP.md", "ROADMAP-done.md"]`, `ROADMAP.md` holding `Next` (`in issues`) and `ROADMAP-done.md` holding `Old` (`done`, released `v1.0.0`), when `roadmap` runs, then it prints the row of `Next` before the row of `Old`, the latter reading `v1.0.0` and `ROADMAP-done.md`.
- (RMP-2) Given milestone `Next` listing `issues/done/a.md` (existing), `issues/b.md`, `https://example.com/c.md` and `docs/d.md`, then `issues/b.md#goal` again, when `roadmap` runs, then its `issues` cell reads `1/2 open`.
- (RMP-1) Given milestone `Next` whose line `- State: shaped <!-- see` is followed by the item `- Issues:` listing `issues/a.md`, and a later heading `## Later`, when `roadmap` runs, then the rows of `Next` and `Later` are printed and the `issues` cell of `Next` reads `1/1 open`.
- (RMP-1) Given milestone `Next` whose section opens with a line ```` ``<!--`` opens a comment ```` followed by `- State: shaped`, when `roadmap` runs, then the `state` cell of `Next` reads `shaped`: the `<!--` is in a code span.
- (RMP-1) Given a line `<!--`, then a line ``use `-->` here``, then a heading `## B`, when `roadmap` runs, then the row of `B` is printed: the comment ends at the `-->` of the code-like text.
- (RMP-1) Given milestone `A` whose `- State: idea` is followed by a line `<!-->`, then the item `- Issues:` listing `issues/a.md`, then a line `<!--->` and a heading `## B`, when `roadmap` runs, then the `issues` cell of `A` reads `1/1 open` and the row of `B` is printed: both are whole comments.
- (RMP-1) Given milestone `A` whose section holds a paragraph `Example:`, a blank line, the indented line `    - State: done`, a blank line and `- State: idea`, when `roadmap` runs, then the state cell of `A` reads `idea`: the indented line is code.
- (RMP-1) Given a line `Shape: <!--`, then a heading `## B`, when `roadmap` runs, then the row of `B` is printed: the unclosed `<!--` is text.
- (RMP-1) Given milestone `A` followed by the HTML block `<details>`, `<!--`, `## B`, `-->`, `</details>`, then a blank line and a heading `## C`, when `roadmap` runs, then only the rows of `A` and `C` are printed: the comment of the block hides `## B`.
- (RMP-1) Given milestone `A` with no `State:` line, followed by the heading `## <!-- renamed --> Later` and `- State: shaped`, when `roadmap` runs, then the state cell of `A` reads `(none)`: the first character of the heading is outside the comment.
- (RMP-3) Given milestone `Draft` with no `State:` line and milestone `Odd` with `- State: paused`, when `roadmap` runs, then their state cells read `(none)` and `paused (unknown)`.
- (RMP-3) Given milestone `Later` with `- State: shaped <!-- by a reviewer -->`, when `roadmap` runs, then its state cell reads `shaped`.
- (RMP-6) Given milestone `Later` with `- State: shaped` and `- On hold: after the release`, when `roadmap` runs, then its state cell reads `shaped (on hold)`.
- (RMP-4) Given `Old` released and `Next` not, when `roadmap --open` runs, then only `Next` is printed.
- (RMP-5) Given a configuration naming a missing `ROADMAP-done.md` and a `ROADMAP.md` with no milestone, when `roadmap` runs, then it prints `No milestone.` and exits 0.

- (RMP-8) Given milestone `Next` with `- State: paused`, `- On hold: later` and listing `issues/b.md` and `issues/done/a.md` (both existing), when `roadmap --json` runs, then its row reads `"state":"paused"`, `"on_hold":"later"`, `"released":null` and `issues` `[{"path":"issues/b.md","stem":"b","open":true},{"path":"issues/done/a.md","stem":"a","open":false}]`.
- (RMP-8) Given milestone `Next` with `- Goal: make a` then the indented line `  work well <!-- soon -->`, then `- State: shaped`, and no `Why:` line, when `roadmap --json` runs, then its row reads `"goal":"make a work well"` and `"why":null`.
- (RMP-8) Given milestone `A` with the indented items `  - Goal: ship it`, `  - Why: users` and `  - State: shaped`, and milestone `B` with `- Goal:` then the lines `  make it work` and `  - not this`, when `roadmap --json` runs, then `A` reads `"goal":"ship it"` and `"why":"users"`, and `B` `"goal":"make it work"`.
- (RMP-8) Given milestone `Next` listing `issues/a.md` and `issues/sub/a.md`, when `roadmap --json` runs, then `issues` holds both, told apart by their `path`.
- (RMP-7) Given `Old` released and `Next` not, when `roadmap --json --open` runs, then `milestones` holds `Next` only.
- (RMP-7) Given no milestone, when `roadmap --json` runs, then it prints `{"version":1,"milestones":[]}` and exits 0.
- (RMP-9) Given milestone `Next` with `- Issues:`, then `  - [a](issues/a.md)`, a blank line, `  - [b](issues/done/b.md)` (existing), a blank line and `  - [c](issues/c.md)`, then a blank line and the paragraph `See [d](issues/d.md).`, when `roadmap --json` runs, then its `issues` holds `a`, `b` and `c`, and not `d`.

## Non-goals

- Checking the milestones: a wrong state is shown, not reported as an error, and the exit code says nothing of it.
- Dates, goals or the titles of the issues in the table: the row stays one line (`--json` holds the goal and the why).
- Changing a state: `close-issue` sets `done` (CLS-8), `release` sets `Released:` (REL-9).
