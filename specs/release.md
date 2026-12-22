---
id: REL
status: accepted
adrs: [0030]
---

# Releasing a version

## Intent

`cardinal run release` (`just release`) prepares a numbered release of the project from its Conventional Commits: it
proposes the version, writes its section of `CHANGELOG.md` for the user to reread, and once the release is committed
creates the annotated tag `v<version>` locally. A consumer of Cardinal pins such a tag (`cardinal update --rev`) and
reads in the changelog what changed since its last pin.

## Requirements

### Behaviour

- **REL-1** (deterministic) `release` with no version must print the proposed version: from the last tag `vX.Y.Z` reachable from `HEAD`, its major raised when a commit since it is breaking (REL-2), else its minor when one is a `feat`, else its patch; with no such tag, `0.1.0`.
- **REL-6** (deterministic) `release <version>` must not commit, tag nor push, and prints the next steps: reread the section, commit, then `release <version> --tag`.
- **REL-7** (deterministic) `release <version> --tag` must create the annotated tag `v<version>` on `HEAD`, its message the changelog section of the version, and print the command that pushes it.
- **REL-8** (deterministic) `release` must never push.
- **REL-9** (deterministic) `release <version>` must list under `### Milestones`, first in the section, every milestone (a `## <name>` heading outside code blocks and HTML comments (as RMP-1 of `specs/roadmap.md` reads them), its section read without the lines inside them) of the `roadmap` documents of `.claude/cardinal.toml` whose `State:` is `done` and that has no `Released:` line, and add to each of them the line `- Released: v<version>` after its `State:` line.
- **REL-18** (deterministic) `release <version>` must leave out of `### Added` and `### Fixed` each commit whose scope (`<type>(<scope>):`, compared whole) is in the list `changelog_hidden_scopes` of `.claude/cardinal.toml` of the work tree; such a commit still counts for the proposed version (REL-1) and is still listed under `### Breaking` when it is breaking (REL-2). A commit read without the convention (REL-11) has no scope and stays listed as REL-12 says.
- **REL-14** (deterministic) With `--json` and no version, `release` must print instead of the version one JSON document (REL-15) that a program reads: the version it would number, or none when nothing awaits a release, the last version tag, the number of commits since it and the milestones it would list, so a tool shows them without parsing text; it changes no file and prints the warnings of REL-11 on stderr.

### Contract

- **REL-2** (deterministic) A commit must count as breaking when its subject marks it (`<type>!:` or `<type>(<scope>)!:`), when its message has a footer line starting `BREAKING CHANGE:` or `BREAKING-CHANGE:`, or when it changes a file named in the list `release_breaking_files` of `.claude/cardinal.toml`.
- **REL-3** (deterministic) `release <version>` must refuse, with a non-zero exit and no file changed, a version that is not `X.Y.Z` (numbers without a leading zero, an optional leading `v`), one whose tag `v<version>` exists, one that `CHANGELOG.md` already has a section for, and, once a version tag exists, one lower than the version REL-1 proposes, and any version when no commit follows that tag.
- **REL-4** (deterministic) `release <version>` must write in `CHANGELOG.md`, above its first `## ` section other than `## [Unreleased]` (at its end when it has none), a section `## [<version>] - <YYYY-MM-DD>` (today's date) holding, in this order and each only when not empty, `### Breaking`, `### Added` and `### Fixed`: one line `- <description>` per non-merge commit since the last version tag, the breaking ones under Breaking, the other `feat` under Added, the other `fix` under Fixed; the commits of the other types, and those of a hidden scope (REL-18), are not listed. With no version tag yet, the section holds the single line `First numbered release.` instead of these subsections. A missing `CHANGELOG.md` is created with the header of the seeded one.
- **REL-5** (deterministic) When `.claude/cardinal.toml` names a `release_version_command`, `release <version>` must run it (`sh -c`, from the root of the work tree) with the version as last argument after writing the changelog, and when it fails exit non-zero with `CHANGELOG.md` and the `roadmap` documents (the archive of REL-13 included, removed when this release created it) as they were before.
- **REL-10** (deterministic) `release <version> --tag` must refuse, with a non-zero exit and no tag, when the work tree has uncommitted changes or untracked files, when `CHANGELOG.md` of `HEAD` has no section for the version, or when the tag exists.
- **REL-11** (deterministic) `release` must read each commit since the last version tag with the convention of its own revision: a commit whose `.claude/cardinal.toml` (`.claude/harness.toml` before its rename, ADR 0015), as of that commit, turns off the feature `conventional-commits` counts as breaking only when it changes a file of `release_breaking_files`, with no commit type nor `BREAKING CHANGE:` footer read, and is otherwise neither a `feat` nor a `fix`; a commit with no readable configuration follows the convention. When it proposes a version (no argument) or prepares one (`release <version>`) and a commit since the last tag is read without the convention, it prints to stderr the warning `release: conventional-commits is off: the version is proposed from release_breaking_files only`, followed, when `release_breaking_files` lists no file, by the line `release: release_breaking_files lists no file: the commits written with conventional-commits off are a patch`; its stdout with no version stays the version alone.
- **REL-12** (deterministic) `release <version>` must list each non-merge commit since the last version tag read without the convention (REL-11) that is not breaking under a subsection `### Changed`, after `### Fixed`, one line `- <subject>` (the whole subject) per commit, oldest first; the lines of `### Breaking` for such commits hold the whole subject too. The commits read with the convention stay listed as REL-4 says.
- **REL-13** (deterministic) When `.claude/cardinal.toml` names a `roadmap_archive` (a path from the root of the work tree), `release <version>` must, after REL-9, move each milestone of the other `roadmap` documents that has a `Released:` line, its whole section (from its heading to the next milestone heading, REL-9's grammar), to the end of the archive, in the order of those documents, leaving the other milestones and their order unchanged; it creates a missing archive with a short header, and rewrites the relative link targets of a moved section when the archive is in another directory. A `roadmap_archive` that `roadmap` does not list is refused, with a non-zero exit and no file changed. With no `roadmap_archive`, no milestone moves.
- **REL-15** (deterministic) The document of REL-14 must be one object on one line with the fields of the table below, `version` raised when a later revision removes or renames a field or changes the type of its value.

| Field | Value |
|---|---|
| `version` | the integer `1` |
| `proposed` | the version REL-1 proposes, `"X.Y.Z"`; `null` when a version tag exists and no commit follows it, or when its tag `v<version>` exists (REL-3) |
| `prepared` | `true` when the `CHANGELOG.md` of the work tree already has a section for `proposed` (REL-4: `release <version> --tag` is the step left), else `false`, `false` when `proposed` is `null` |
| `last` | the last version tag reachable from `HEAD` (REL-1) without its `v`, `"X.Y.Z"`; `null` when there is none |
| `commits` | the number of non-merge commits since that tag, of all the non-merge commits of `HEAD` when there is none |
| `milestones` | one object per milestone REL-9 would list, in the order of the `roadmap` documents then of their headings, with the fields `name` (its name) and `document` (the path of its document as `roadmap` of `.claude/cardinal.toml` names it); `[]` when none; listed even when `proposed` is `null` |

- **REL-16** (deterministic) `release --json` must be refused, with a non-zero exit, nothing on stdout and no file changed, when it is given a version or `--tag`, or when `.claude/cardinal.toml` cannot be read or parsed, or names a `roadmap_archive` that REL-13 refuses.
- **REL-17** (deterministic) `release`, in each of its forms (no version, a version, `--tag`, `--json`), must print to stderr, for each milestone of the `roadmap` documents (REL-9's grammar) whose `State:` is `in issues` and that `close-issue --relink` would set `done` (CLS-11 of `specs/close-issue.md`: once its links are rewritten, a non-empty `Issues:` list, every issue closed), each once, the warning `release: milestone <name> in <document> has every issue closed but is in issues: run cardinal run close-issue --relink`; it changes neither its stdout nor its exit code, and the milestone is not listed (REL-9).
- **REL-19** (deterministic) `release <version>` must print to stderr, for each scope of `changelog_hidden_scopes` that `commit-check` would refuse (neither built in nor in `commit_scopes`), the warning `release: changelog_hidden_scopes names the unknown scope <scope>`, its stdout and its exit code unchanged; with the feature `conventional-commits` off, no scope is known nor refused and nothing is printed.
- **REL-20** (deterministic) `release <version>` must refuse, with a non-zero exit and no file changed, a `changelog_hidden_scopes` that is not a list of strings.

## Scenarios

- **REL-H1** (happy; REL-1, REL-4, REL-6, REL-7, REL-8) Given a project with a version tag and a `feat` commit since
  it, when the user runs `release`, then it proposes the next minor version; when they run `release <version>`,
  then the changelog gets the section of that version and nothing is committed; once they commit it and run
  `release <version> --tag`, then the annotated tag is created locally and nothing is pushed.

- **REL-H2** (happy; REL-14, REL-15) Given a project with a `done` milestone not released yet and a `feat` commit
  since its last version tag, when the steering UI runs `release --json`, then it reads that a release awaits, the
  version it would number, the milestone it would list and the number of commits, and no file changed.

- **REL-H3** (happy; REL-1, REL-4, REL-18) Given `changelog_hidden_scopes = ["site"]`, the tag `v0.2.0` and since it
  the commits `feat(site): add a page`, `fix(site): repair a menu` and `fix: repair a save`, when the user runs
  `release`, then it proposes `0.3.0`; when they run `release 0.3.0`, then the section holds only `### Fixed` with
  `- repair a save`.

- (REL-1) Given the tag `v0.2.0` and since it the commits `fix: a` and `feat(x): b`, when `release` runs, then it prints `0.3.0`.
- (REL-1) Given the tag `v1.4.2` and since it only `docs: a` and `fix: b`, when `release` runs, then it prints `1.4.3`.
- (REL-2) Given `release_breaking_files = ["cardinal-format"]` and since the tag `v0.2.0` a commit `feat: raise the format` that changes `cardinal-format`, when `release` runs, then it prints `1.0.0` and `release 0.3.0` is refused.
- (REL-3) Given the tag `v0.2.0` and since it a `feat`, when `release 0.2.1` runs, then it is refused and `CHANGELOG.md` is unchanged; `release 0.3.0` and `release 1.0.0` are accepted.
- (REL-3) Given the tag `v0.3.0` on `HEAD`, when `release 0.3.1` runs, then it is refused: nothing to release.
- (REL-4) Given a `CHANGELOG.md` whose first section is `## [Unreleased]` above `## [0.2.0]`, when `release 0.3.0` runs, then its section lands between them.
- (REL-4) Given no version tag and any commits, when `release 0.2.0` runs, then the section `0.2.0` holds only `First numbered release.`.
- (REL-4) Given the commits `feat!: drop the old flag`, `feat: add a flag`, `fix: repair a link` and `chore: tidy` since the last tag, when `release` writes the section, then Breaking holds `- drop the old flag`, Added `- add a flag`, Fixed `- repair a link`, and `tidy` is not listed.
- (REL-11) Given `disabled = ["conventional-commits"]`, the tag `v0.2.0` and since it the commits `feat: a` and `Add b`, when `release` runs, then it prints `0.2.1` and warns on stderr.
- (REL-11) Given `disabled = ["conventional-commits"]`, `release_breaking_files = ["format"]` and since the tag `v0.2.0` a commit `Raise the format` that changes `format`, when `release` runs, then it prints `1.0.0`.
- (REL-11) Given the tag `v0.2.0`, since it a commit `feat!: drop the old API`, then a commit that turns off `conventional-commits`, then `Add b`, when `release` runs, then it prints `1.0.0` and warns on stderr.
- (REL-11) Given `disabled = ["conventional-commits"]`, no `release_breaking_files` and a commit since the last tag, when `release` runs, then both warning lines are printed on stderr.
- (REL-12) Given `disabled = ["conventional-commits"]` and since the last tag the commits `Raise the format` (changing a listed file), `Add a flag` and `fix: repair a link`, when `release 1.0.0` runs, then Breaking holds `- Raise the format`, Changed `- Add a flag` and `- fix: repair a link`, and there is no Added nor Fixed.
- (REL-12) Given the tag `v0.2.0`, since it `feat!: drop the old API` and `feat: add a`, then a commit `chore: turn the convention off` that turns off `conventional-commits`, then `Add b`, when `release 1.0.0` runs, then Breaking holds `- drop the old API`, Added `- add a`, Changed `- chore: turn the convention off` and `- Add b`.
- (REL-18) Given `changelog_hidden_scopes = ["site"]` and since the last tag `feat(site)!: drop the old address`, when `release` writes the section, then Breaking holds `- drop the old address`.
- (REL-18) Given `changelog_hidden_scopes = ["site"]` and since the last tag `feat(website): add a map` and `feat: add a site`, when `release` writes the section, then Added holds both.
- (REL-18) Given `changelog_hidden_scopes = ["site"]` and since the last tag only `fix(site): repair a menu`, when `release` writes the section, then it holds its heading and no subsection.
- (REL-19) Given `commit_scopes = ["site"]` and `changelog_hidden_scopes = ["site", "docs", "hots"]`, when `release <version>` runs, then stderr warns of `hots` only and the section is written.
- (REL-9) Given `ROADMAP.md` with a milestone `done` released as `v0.2.0`, one `done` with no `Released:` line and one `in issues`, when `release 0.3.0` runs, then only the second is listed and gains `- Released: v0.3.0`.
- (REL-9) Given `ROADMAP.md` whose milestone `Real` (`in issues`) holds a fenced block with the lines `## Fake` and `- State: done`, followed by an HTML comment holding a template milestone `## Template` with `- State: done`, when `release 0.3.0` runs, then no milestone is listed and `ROADMAP.md` is unchanged.
- (REL-13) Given `roadmap = ["ROADMAP.md", "ROADMAP-done.md"]`, `roadmap_archive = "ROADMAP-done.md"`, no archive yet and a `ROADMAP.md` with the milestones `Old` (released `v0.2.0`), `New` (`done`, not released) and `Later` (`in issues`), when `release 0.3.0` runs, then `ROADMAP.md` holds only `Later`, and the archive, created with its header, holds `Old` then `New` with `- Released: v0.3.0`.
- (REL-13) Given `roadmap_archive = "ROADMAP-done.md"` and `roadmap = ["ROADMAP.md"]`, when `release 0.3.0` runs, then it is refused and no file changed.
- (REL-13) Given `roadmap_archive = "docs/done.md"` and a released milestone of `ROADMAP.md` linking `issues/done/a.md`, when `release` moves it, then its link in the archive is `../issues/done/a.md`.
- (REL-10) Given `release 0.3.0` ran and its changes are not committed yet, when `release 0.3.0 --tag` runs, then it is refused and no tag exists.

- (REL-15) Given the tag `v0.2.0`, since it the commits `fix: a` and `feat: b`, and `ROADMAP.md` holding `Old` (`done`, released `v0.2.0`) and `New` (`done`), when `release --json` runs, then it prints `{"version":1,"proposed":"0.3.0","prepared":false,"last":"0.2.0","commits":2,"milestones":[{"name":"New","document":"ROADMAP.md"}]}` and `ROADMAP.md` is unchanged.
- (REL-15) Given the tag `v0.3.0` on `HEAD`, when `release --json` runs, then it prints `"proposed":null`, `"last":"0.3.0"` and `"commits":0`, and exits 0.
- (REL-15) Given no version tag and two commits, when `release --json` runs, then it prints `"proposed":"0.1.0"`, `"last":null` and `"commits":2`.
- (REL-15) Given no version tag and `release 0.1.0` run and committed, when `release --json` runs, then it prints `"proposed":"0.1.0"` and `"prepared":true`.
- (REL-14) Given `disabled = ["conventional-commits"]` and a commit since the last tag, when `release --json` runs, then its stderr holds the warnings of REL-11 and its stdout one JSON line.
- (REL-16) Given a `.claude/cardinal.toml` that is not TOML, when `release --json` runs, then it exits non-zero and prints nothing on stdout.
- (REL-16) Given a `feat` since the last tag, when `release --json 0.3.0` or `release --json --tag` runs, then it exits non-zero, prints nothing on stdout and `CHANGELOG.md` is not created.
- (REL-17) Given `ROADMAP.md` with milestone `Both` (`in issues`) whose two issues are in `issues/done/`, when `release` runs, then stderr names `Both` and `close-issue --relink`, stdout is the version alone, and `Both` is not listed by `release 0.3.0`.

## Non-goals

- Pushing the tag or the branch, or creating a GitHub release: the user pushes.
- Rewording the commit subjects for the consumers: the user rereads and edits the section before the tag.
- Writing the version into a manifest itself: the project's `release_version_command` does it.
- Hiding a scope from anything but the changelog: `commit-check` still accepts it and the version still follows it.
- Hiding commits by type, path or message, or one commit alone: the user edits the section they reread.
- Pre-release and build suffixes (`1.0.0-rc.1`).
- Previewing the changelog section in the JSON document: `release <version>` writes it for the user to reread.
