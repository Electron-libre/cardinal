---
priority: high
why: 'on a host whose trunk is protected, the key f moves the local trunk ahead of its remote past the checks of the host, and the trunk can no longer be pushed nor pulled'
---
# Refuse the local merge of an issue when the project merges back by pull request

# Goal
With `merge_back = "pull-request"`, the trunk reaches the host only through a pull request merged there, once the
checks of the host passed; the trunk of the host may be protected (no push, required checks). Yet the key `f` and
`cardinal-ui --merge <stem>` fast-forward the local trunk to the issue branch whenever its pull request is not
`merged` (open, closed, none read). The local trunk then holds commits its remote lacks: they cannot be pushed to a
protected trunk, they skipped the checks of the host, and the next `f` on a merged pull request refuses with
`<trunk> has commits <upstream> lacks: push or drop them first` (SUM-5).

The expected outcome: when the project merges back by pull request, the UI moves the trunk of the main worktree only
by a fast-forward to its fetched upstream, once the pull request of the issue reads `merged` (SUM-5). An open pull
request, a closed one or none is a refusal that says what to do instead (`w` then `/merge-pull-request`, or `u`).
With `merge_back = "local"`, nothing changes.

# Findings
* Reported by the user on 2026-12-01: the pull-request
  mode must steer a remote repository whose `main` is protected, with no push on `main`, no local operation on a
  `main` behind `origin`, and no merge before the pipeline passes.
* `specs/steering-ui-merge.md`, last SUM-5 scenario: "Given the pull request of `foo` open, when `cardinal-ui --merge
  foo` runs, then it merges the branch `foo` as SUM-1 says and fetches nothing". SUM-5 ends with: "A pull request
  that is not `merged`, or none (`gh` absent, failing, silent), leaves the merge of SUM-1."
* `crates/cardinal-ui/src/merge.rs` (`merge_branch`): only `pulls::pull(..).state == "merged"` switches to the pull
  of SUM-5; every other case runs `git merge --ff-only refs/heads/<branch>`. No source file of `cardinal-ui` reads
  `merge_back`, nor `.claude/cardinal.toml` at all.
* `docs/steering-ui.md`, "4. Merge back": `f` is documented for `"pull-request"` only once the pull request reads
  `merged`; the code does not enforce it.
* The UI never pushes the trunk (non-goal of SUM), and `u` pushes only the issue branch (SUO-3).

# Approach
1. Give the UI the `merge_back` of the project. Candidates: (a) a field of a JSON document the UI already reads
   (`cardinal run next-issue --json`, NXT-19), so it keeps reading the project only through `cardinal run` (ADR 0030);
   (b) the UI reads `[project] merge_back` of `.claude/cardinal.toml` and `.claude/cardinal.local.toml` itself. An
   unknown value: a refusal, as `issue-workflow` stops on one.
2. In `merge_branch`, when `merge_back` is `"pull-request"` (the default): a pull request `merged` runs the pull of
   SUM-5 as today; any other state, or none read (`gh` absent, failing, silent), merges nothing and says why, e.g.
   `<stem>: pull request #<n> open: merge it on the host (w, then /merge-pull-request)`, `<stem>: no pull request
   read: open it first (u)`. The key `f` and `cardinal-ui --merge` alike.
3. The help line and the palette offer `f merge` on a `merge pending` issue only when it would act (local mode, or a
   pull request `merged`).
4. Optional, to discuss at step 1: the pull of SUM-5 already fetches before it fast-forwards and refuses a trunk
   ahead of its upstream; check whether a trunk behind its upstream needs anything more (it is fast-forwarded).

# Specs
* `specs/steering-ui-merge.md`: amends SUM-1, SUM-2 and SUM-5 (the last SUM-5 scenario flips), maybe a new SUM-n for
  the refusal by mode.
* `specs/steering-ui-actions.md` (SUA-15) and `specs/steering-ui-palette.md` (SUP-1) if step 3 changes what they offer.
* `specs/next-issue.md` (NXT-19) if option 1a adds a field to its document.

# Milestone
A steering UI to command

# Resources
* `specs/steering-ui-merge.md`, `specs/steering-ui-pull-request.md`, `specs/steering-ui-queue.md` (SUQ-8)
* `crates/cardinal-ui/src/merge.rs`, `crates/cardinal-ui/src/pulls.rs`
* `docs/steering-ui.md` ("4. Merge back", "Merge an issue"), `docs/adr/0030-the-steering-ui-is-a-crate-of-its-own.md`,
  `docs/adr/0038-the-agent-merges-a-pull-request-only-on-a-confirmed-step.md`
* `files/.claude/skills/issue-workflow/details.md` ("Merge back", how the skill reads `merge_back`)

# Hints
* A `gh` that fails or is silent must not fall back to the local merge in pull-request mode: that fallback is the
  defect.
* `u` stays allowed in local mode (non-goal of SUO): only `f` changes.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
With `merge_back = "pull-request"` (or no key), `f` and `cardinal-ui --merge` move the trunk only by the pull of SUM-5
once the pull request reads `merged`; anything else is a refusal naming `w` or `u`. The UI learns `merge_back` from a
new field of `next-issue --json` (option 1a, ADR 0030). A trunk behind its upstream needs nothing more: the pull
fetches then fast-forwards it. Local mode is unchanged.

## Plan
1. [x] `next-issue --json` prints `merge_back`: the string of `[project]` as written, `"pull-request"` when absent,
   `null` when unreadable; verified by `crates/cardinal/tests/next_issue_json.rs`; makes true NXT-19. (autonomous)
2. [x] The merge refuses in pull-request mode: `source::Queue` reads `merge_back`, `merge_branch` pulls on a merged
   pull request and refuses an open, closed or unread one and an unknown mode; the fake documents of
   `tests/merge.rs` declare `"local"`; verified by `crates/cardinal-ui/tests/merge_pulled.rs`; makes true SUM-1,
   SUM-5, SUM-6. (autonomous)
3. [x] The help line and the palette offer `f merge` only when it would act (`Keys::of`); verified by a test of
   `help.rs` and `--print`; makes true SUA-15 (SUP-1 follows SUA-15). (autonomous)
4. [x] Docs over the issue and fixes of the `high` review: `docs/workflow.md` (`f` by mode), `docs/architecture.md`
   (the skill still reads `merge_back`), the SUM-6 messages (`w` only in zellij, `null` worded), `next_issue.rs` root;
   verified by `merge_pulled.rs`, `next_issue_json.rs`; makes true SUM-6. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 60a5ac853b8ec935a6888ee89d63b24713aed71e
- A document of `next-issue --json` with no `merge_back` (an older `cardinal`) reads as `"pull-request"`, the default (1 a).

## Summary of deliverable 1

done: `next-issue --json` prints `merge_back` after `next`; docs `usage.md`, `architecture.md` (who reads the key).

| check | result |
|---|---|
| tests | `next_issue_json` 20 passed |
| lint | project-check passed |
| specs | NXT-19 amended, traced; spec `draft` until SUM-6 and SUA-15 are traced |
| docs | `docs/usage.md`, `docs/architecture.md` |
| code review | low: no findings |

red: NXT-19: `left: Null, right: "pull-request"` (no field in the document).
Code review: no findings
not verified: none
decisions needed: none

## Summary of deliverable 2

done: `merge_branch` refuses in pull-request mode unless the pull request reads `merged`, and refuses an unknown
`merge_back` before any pull; `source::MergeBack` read from `next-issue --json`; the fake documents of the local-merge
tests declare `"local"`; `docs/steering-ui.md`; `specs/next-issue.md` and `specs/steering-ui-merge.md` accepted.

| check | result |
|---|---|
| tests | `cardinal-ui` all passed (`merge_pulled` 10) |
| lint | project-check passed |
| specs | SUM-6 traced; SUM-1, SUM-5 traced by the existing tests |
| docs | `docs/steering-ui.md` ("4. Merge back", "Merge an issue") |
| code review | low: no findings |

red: SUM-6: `assertion left == right failed: left Some(0), right Some(1)`: the branch was merged into the trunk.
Code review: no findings
not verified: `f` on the screen against a real protected host (the `--merge` path it shares is tested)
decisions needed: none

## Summary of deliverable 3

done: `Keys::of` offers `f merge` on a `merge pending` issue only in local mode or once its pull request reads
`merged`; the help-line tests of `print_help.rs` and `pulls.rs` follow; `docs/steering-ui.md`; `specs/steering-ui-actions.md`
accepted.

| check | result |
|---|---|
| tests | `cardinal-ui` all passed |
| lint | project-check passed |
| specs | SUA-15 traced (help.rs internal, `print_help.rs`, `pulls.rs`) |
| docs | `docs/steering-ui.md` (help line) |
| code review | low: no findings |

red: SUA-15: `assertion left == right failed: open true; left [true], right [false]` (`f merge` offered on an open pull request).
Code review: no findings
not verified: the palette on a real terminal (it reads the same `Keys`, SUP-1)
decisions needed: none

## Summary of deliverable 4

done: docs updated over `60a5ac85..HEAD`; fixes of the `high` review (see below).

| check | result |
|---|---|
| tests | `merge_pulled` 10, `next_issue_json` 20 passed |
| lint | project-check passed |
| specs | SUM-6 messages reworded, still traced |
| docs | `docs/workflow.md`, `docs/architecture.md` |
| code review | high over the issue: 6 nits; low on this deliverable: see below |

red: none (wording of messages already tested; the test changed with the code).

`high` findings:
1. Fixed: the open pull request message named `w`, which acts only in zellij.
2. Fixed: `null` was worded `unreadable` though a key of another type gives it too.
3. Fixed: `docs/architecture.md` dropped `merge_back` from the skills row.
4. Fixed: `next_issue.rs` spelled the imported `ProjectTable` and a root fallback unlike `order`.
5. Not fixed, decision 1 a: a `"local"` project on a `cardinal` older than NXT-19 is refused and pointed to `u`.
6. not filed: the skill's pull-request branch with no `gh` or remote still prints a manual `git merge --ff-only` for the
   user; no real case of it on a protected trunk, and that merge is the user's, not the UI's.
Code review: low on this deliverable: no findings
not verified: none
decisions needed: none

Done: every deliverable committed; awaiting the agreement to close.
