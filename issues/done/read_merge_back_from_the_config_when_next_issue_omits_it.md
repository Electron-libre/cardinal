---
priority: medium
why: 'a project set to merge back locally but pinned to an older revision cannot merge from the UI at all; cardinal update works around it'
---
# Read merge_back from the config when next-issue omits it

# Goal
`cardinal-ui` learns how a project merges an issue back from the `merge_back` field of `next-issue --json`
(NXT-19). The tools of a project pinned to a revision older than that field print no `merge_back`, and SUM-6 reads
its absence as `"pull-request"`, even when the `[project]` table of `.claude/cardinal.toml` says `"local"`. The key
`f` then refuses the local merge and asks for a pull request the project does not want.

The expected outcome: when the document of `next-issue --json` has no `merge_back`, the UI takes the one written in
`.claude/cardinal.toml` (`"pull-request"` when the file or the key is missing), so a project set to `"local"` merges
locally whatever revision its tools are pinned to. A document that holds the field is read as today.

# Findings
* Reported by the user on 2026-12-01: in a consumer project set to `merge_back = "local"`, `f` in `cardinal-ui`
  asks to open a pull request instead of merging.
* That project pins `rev = "bd4d260"` in `.claude/cardinal.toml`; its `merge_back = "local"` was added by hand
  later, without `cardinal update`.
* `cardinal run next-issue --json` there prints only `version`, `next` and `issues`: `next-issue` writes
  `merge_back` since `d7ceda59`, which `bd4d260` does not hold.
* `crates/cardinal-ui/src/source.rs` (`MergeBack::of`): a document with no `merge_back` gives
  `MergeBack::PullRequest`, as SUM-6 says ("or the document has no such field (the tools of an older `cardinal`)").
  `merge_branch` (`crates/cardinal-ui/src/merge.rs`) then ends in `not_merged`:
  `<stem>: no pull request read for <branch>: open it first (u)`.
* The same `Queue::merge_back` drives the help line (`f merge`, SUA-15) and the automatic pull of SUM-8.

# Approach
1. In `MergeBack::of` (or where `source::queue` builds the `Queue`), when the document has no `merge_back`, read the
   `[project]` table of `.claude/cardinal.toml` of the project root with the rules of NXT-19 (missing file or key:
   `"pull-request"`; unreadable file or non-string key: `Unknown(None)`), so SUM-6, SUA-15 and SUM-8 all see it.
2. Optionally, when that fallback was taken, name the cause in the refusals of SUM-6 (`the tools of this project are
   older than merge_back: cardinal update`), so the user knows the pin is old.

The UI reads no `.claude/cardinal.toml` today (the done issue below); decide at step 1 whether reading it directly
is acceptable or whether another route (the installed `cardinal`) is preferred.

# Specs
* `specs/steering-ui-merge.md`: amend SUM-6 (the case of a document with no `merge_back`) and its scenario
  "Given a document of `next-issue --json` with no `merge_back`…".

# Milestone
A steering UI to command

# Resources
* `specs/steering-ui-merge.md` (SUM-6, SUM-8), `specs/next-issue.md` (NXT-19), `specs/steering-ui-actions.md`
  (SUA-15).
* `crates/cardinal-ui/src/source.rs` (`MergeBack`, `queue`), `crates/cardinal-ui/src/merge.rs` (`merge_branch`).
* `crates/cardinal/src/tools/next_issue.rs` (`merge_back`): the reading rules to mirror.
* `issues/done/refuse_the_local_merge_of_an_issue_when_the_project_merges_back_by_pull_request.md`.

# Hints
* `cardinal-ui` does not link the `cardinal` crate: `ProjectTable` is not reachable as is; `cardinal-state` is the
  crate both share (ADR 0033).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
When `next-issue --json` prints no `merge_back` (tools pinned before NXT-19 wrote it), `cardinal-ui` reads it from the
`[project]` table of `.claude/cardinal.toml` of the project root, with the rules of NXT-19, in `source::queue`, so
SUM-6, SUM-8 and SUA-15 all see it. Out of scope: step 2 of the Approach (naming the old pin in the refusal), moot
once the fallback reads the config.

## Plan
1. [x] Fall back on the config: `MergeBack::of` takes the project root and, with no field in the document, parses
   `.claude/cardinal.toml` with the `toml` crate added to `cardinal-ui` (cardinal-state depends on `std` only);
   verified by `crates/cardinal-ui/tests/merge_pulled.rs` (config `local` merges, `1` refused, no file keeps the
   pull-request refusal); makes true SUM-6. (autonomous)

## Decisions
- Mode: autonomous
- Config read: the `toml` crate in `cardinal-ui`, read directly (not `cardinal-state`, which depends on `std` only; not the installed `cardinal`, whose old pin is the cause)
- Base commit: 25ba0b6d366c30a377e143d2a2bfe65d54c86a7d

## Summary of deliverable 1
- done: `MergeBack::of` reads `.claude/cardinal.toml` of the project root when the document has no `merge_back`; spec SUM-6 amended and accepted; `docs/steering-ui.md`, `docs/architecture.md` updated.
- red: SUM-6: `merge needs zellij: run cardinal-ui in a zellij session` (a config `merge_back = 1` was read as `"pull-request"`).
- Code review: no findings (the root `queue` reads the config from is the one `next-issue` runs in, the same file it reads).
2. [x] Fixes of the `high` review of the issue: doc of `MergeBack`, second reader named in `docs/architecture.md`,
   unit test of the cases of the file (bad TOML, `project` not a table, no key, another value, field of the document
   first); verified by `the_merge_back_of_the_config_follows_the_rules_of_next_issue`; makes true SUM-6. (autonomous)

## Summary of deliverable 2
- done: the three `nit` findings of the `high` review fixed.
- red: none (the test covers code already written).
- Code review high: 4 findings; 3 fixed; not fixed: sharing the rule through `cardinal-state` (decision 1 a of the
  plan: `cardinal-state` depends on `std` only; `docs/architecture.md` now names the second reader).
- Code review low: no findings.
