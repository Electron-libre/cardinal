---
id: CLS
status: accepted
adrs: []
---

# Closing an issue

## Intent

`close-issue` moves a finished issue to `issues/done/`; the documents of the repository that cite it must still
point at it afterwards, whether they name it from the root or by a relative Markdown link. The agent and the user
rely on it at every close, and `--relink` repairs the references to issues closed before.

## Requirements

### Behaviour

- **CLS-1** (deterministic) After `close-issue issues/<stem>.md`, every path `issues/<stem>.md` that starts a word (after the start of the text, a space or one of `` `"'([<{=,: ``) in a text file of the repository must read `issues/done/<stem>.md`.
- **CLS-5** (deterministic) `close-issue --relink` must rewrite the references of CLS-1 and CLS-2 for every issue file in `issues/done/`.
- **CLS-7** (deterministic) After moving an issue, `close-issue` must print on stdout, as its last line or lines, the next issue `next-issue` would offer once the closed one is gone (`Next: issues/<stem>.md` and its title, NXT-1, NXT-7 and PAR-4), or `No open issue.`, `Every open issue is taken.` or the `No ready issue: …` line of NXT-12 when there is none; `--relink` prints none.
- **CLS-8** (deterministic) After moving an issue, `close-issue` must set to `done` the `State:` line of each milestone (a `## <name>` heading outside code blocks and HTML comments (as RMP-1 of `specs/roadmap.md` reads them), its section read without the lines inside them) of the `roadmap` documents of `.claude/cardinal.toml` (of the parent of the `issues` directory) whose `State:` is `in issues`, whose `Issues:` list (RMP-9 of `specs/roadmap.md`, loose or not) links at least one issue, and whose every link of that list to the `issues` directory (a URL or another document aside), resolved against the directory of the document once rewritten (CLS-2), designates an existing file of `issues/done/` (for a close it stages, CLS-9, a file of the index, as REV-20 reads it), changing no other line and printing `milestone <name> done in <document>` for each, whether that list links the closed issue or not (two closes merged from two branches leave such a milestone); any other milestone (another state, an issue still open, an empty list) stays as it is.

### Contract

- **CLS-2** (deterministic) After `close-issue issues/<stem>.md`, the target of every Markdown link of a `.md` file (`[text](target)`, `![text](target)` or a reference definition `[label]: target`, as `CommonMark` reads them, in a quote or a list item or not) that, resolved against the directory of that file, is the closed issue file must point at the issue in `issues/done/`, keeping its relative form and its `#anchor` (`../issues/foo.md#goal` becomes `../issues/done/foo.md#goal`).
- **CLS-3** (deterministic) `close-issue` must not rewrite a link target that holds a directory before `issues/` (`../issues/foo.md`, `docs/issues/foo.md`) when that target, resolved against the directory of its file, is not the closed issue file.
- **CLS-4** (deterministic) After `close-issue issues/<stem>.md`, every relative Markdown link target of the moved file must designate from `issues/done/` the file or directory it designated from `issues/`, keeping its `#anchor` and its trailing `/`.
- **CLS-6** (deterministic) `close-issue` must not rewrite a Markdown link written in an inline code span (on one line or over several, as in CommonMark) or a code block (fenced or indented, inside a quote or a list item or not, as `CommonMark` reads them), nor the text of a footnote (`[^1]: text`), nor a link inside an HTML comment or an HTML block, nor text `CommonMark` reads as no Markdown link (an autolink `<https://...>`, escaped brackets `\[a\](x)`).
- **CLS-9** (deterministic) When it moves a tracked issue with `git mv`, `close-issue` must stage in the index the moved issue, whole (its last tracking included), and each other tracked file it rewrites (CLS-1, CLS-2, CLS-8) that matched `HEAD`, in the index and the work tree, before the close, its name never read as a glob; it must print, before the lines of CLS-7, `staged before the close: <file> (a bare `git commit` takes it too)` for each other file the index already held changed, then `staged: commit the close with `git commit` (no `git add` of issues/<stem>.md: git mv staged its removal)`. A rewritten file that held changes, staged or not, or every one when git cannot tell, is left unstaged and named once in `not staged: <file> (it held changes of yours)`. When git refuses to stage, `close-issue` says so on stderr, prints no `staged:` line and exits 1. An untracked issue (a plain rename) stages nothing and prints none of these lines; `--relink` stages nothing.
- **CLS-10** (deterministic) When the `.claude/cardinal.toml` of the repository root or of the parent of the `issues` directory exists but cannot be read or parsed, or its `skipped_dirs` or `roadmap` of the `[project]` table is not a list of strings, `close-issue` (with `--relink` too) must exit 1 with an error on stderr naming the file, and the key when one is at fault, before moving or rewriting any file; a missing file or key is read as an empty list.
- **CLS-11** (deterministic) `close-issue --relink` must set `done` the milestones CLS-8 names, read once its references are rewritten, and print `milestone <name> done in <document>` for each, changing no other line of the roadmap.

## Scenarios

- **CLS-H1** (happy; CLS-1, CLS-9) Given a finished issue that other documents cite, when the agent runs
  `close-issue`, then the issue moves to `issues/done/` with `git mv` and every citation points at its new path.

- (CLS-2) Given `docs/a.md` holding `[a](../issues/foo.md)` and `docs/adr/b.md` holding `[b](../../issues/foo.md)`, when `close-issue issues/foo.md` runs, then they read `[a](../issues/done/foo.md)` and `[b](../../issues/done/foo.md)`.
- (CLS-2) Given `issues/bar.md` holding `[foo](foo.md)`, when `close-issue issues/foo.md` runs, then it reads `[foo](done/foo.md)`.
- (CLS-3) Given `README.md` at the root holding `[x](../issues/foo.md)` (outside the repository) and `[y](docs/issues/foo.md)`, when `close-issue issues/foo.md` runs, then both are unchanged.
- (CLS-4) Given `issues/foo.md` holding `[bar](bar.md)`, `[q](gone.md#top)` and `[old](done/old.md)`, when `close-issue issues/foo.md` runs, then `issues/done/foo.md` holds `[bar](../bar.md)`, `[q](../gone.md#top)` and `[old](old.md)`.
- (CLS-4) Given `issues/foo.md` holding `[c](done/)` and `[o](../../out.md)` (outside the repository), when `close-issue issues/foo.md` runs, then `issues/done/foo.md` holds `[c](./)` and `[o](../../../out.md)`.
- (CLS-6) Given `issues/foo.md` holding `` `[e](bar.md)` `` and a fenced block with `[f](bar.md)`, when `close-issue issues/foo.md` runs, then both are unchanged in `issues/done/foo.md`.
- (CLS-6) Given `issues/foo.md` holding a fenced block inside a quote (`> ```` then `> [g](bar.md)`) and an indented code block with `[h](bar.md)`, when `close-issue issues/foo.md` runs, then both are unchanged in `issues/done/foo.md`.
- (CLS-2) Given `docs/a.md` holding a quote `> [z]: ../issues/foo.md` and a list item `- [w]: ../issues/foo.md`, when `close-issue issues/foo.md` runs, then they read `> [z]: ../issues/done/foo.md` and `- [w]: ../issues/done/foo.md`.
- (CLS-6) Given `docs/a.md` holding `<!-- [c](../issues/foo.md) -->`, an HTML block `<div>[d](../issues/foo.md)</div>` and `\[e\](../issues/foo.md)`, when `close-issue issues/foo.md` runs, then the three are unchanged.
- (CLS-7) Given `issues/foo.md` of priority `high` and `issues/bar.md` of priority `low` titled `Bar`, when `close-issue issues/foo.md` runs, then its output ends with `Next: issues/bar.md` and `Bar`; closing `issues/bar.md` then ends with `No open issue.`.
- (CLS-1) Given `docs/a.md` holding `` `issues/foo.md` `` (a path from the root), when `close-issue issues/foo.md` runs, then it reads `` `issues/done/foo.md` ``.
- (CLS-10) Given a `.claude/cardinal.toml` that does not parse, when `close-issue issues/foo.md` runs, then it exits 1 naming the file, and `issues/foo.md` and the documents citing it are unchanged.
- (CLS-10) Given `skipped_dirs = "vendor"` (a string, not a list), when `close-issue issues/foo.md` runs, then it exits 1 naming `skipped_dirs`, and no file moves.

- (CLS-8) Given `ROADMAP.md` with milestone `One` (`in issues`) listing `issues/foo.md` and `issues/done/bar.md`, milestone `Two` (`in issues`) listing `issues/foo.md` and `issues/baz.md` (open), and milestone `Three` (`shaped`) listing `issues/foo.md`, when `close-issue issues/foo.md` runs, then only `One` reads `- State: done` and the output names it.
- (CLS-8) Given milestone `Four` (`in issues`) whose issues are all in `issues/done/` but that does not list the closed issue, when `close-issue issues/foo.md` runs, then `Four` reads `- State: done` and the output names it.
- (CLS-8) Given milestone `Nine` (`in issues`) listing `issues/a.md` and `issues/b.md`, a branch that closes `issues/a.md` and another that closes `issues/b.md`, both merged, when `close-issue issues/c.md` runs on the merge, then `Nine` reads `- State: done`.
- (CLS-11) Given milestone `Ten` (`in issues`) whose issues are all in `issues/done/`, when `close-issue --relink` runs, then `Ten` reads `- State: done` and the output names it; a milestone with an open issue keeps `in issues`.
- (CLS-8) Given milestone `Seven` (`in issues`) listing `issues/foo.md`, with a fenced block holding a line `## Example` between its `State:` line and its `Issues:` list, and an HTML comment holding a template milestone `## Template` (`in issues`) listing `issues/foo.md`, when `close-issue issues/foo.md` runs, then `Seven` reads `- State: done` and the comment keeps `in issues`.
- (CLS-8) Given milestone `Eight` (`in issues`) whose loose `Issues:` list holds `issues/foo.md`, a blank line and `issues/bar.md` (open), when `close-issue issues/foo.md` runs, then `Eight` keeps `in issues`; closing `issues/bar.md` then sets it `done`.
- (CLS-9) Given a tracked `issues/foo.md` cited by a clean `docs/a.md`, when `close-issue issues/foo.md` runs and then `git commit -m close` with no `git add`, then the commit holds the move and the rewrite of `docs/a.md`, and the work tree is clean.
- (CLS-9) Given `docs/a.md` citing `issues/foo.md` and holding an unstaged edit of the user, when `close-issue issues/foo.md` runs, then `docs/a.md` stays unstaged and the output names it.
- (CLS-9) Given a clean `docs/n[ab].md` citing `issues/foo.md` and an unstaged edit of `docs/na.md`, when `close-issue issues/foo.md` runs, then `docs/n[ab].md` is staged and `docs/na.md` is not.

## Non-goals

- Links in HTML (`<a href>`), in files other than Markdown beyond the root form of CLS-1, and URLs (`https://...`).
- Bare file names outside a Markdown link (`` `foo.md` `` in prose).
- Checking that the other links of the repository resolve.
- Releasing a milestone set `done` (`release`, REL-9) or proposing it: the agent proposes it on the line CLS-8 prints.
