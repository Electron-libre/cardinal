---
priority: high
depends_on: [refuse_the_local_merge_of_an_issue_when_the_project_merges_back_by_pull_request]
why: 'in pull-request mode, merging an issue takes four steps in two places (w, /merge-pull-request, f, e); the user wants one key, offered once the checks of the host passed'
---
# Merge a pull request with one key once its pipeline passed

# Goal
With `merge_back = "pull-request"`, bringing an issue into the trunk today takes `w` (a tab of the worktree), typing
`/merge-pull-request` there, then `f` once the pull request reads `merged` (the pull of SUM-5), then `e` to end the
worktree. The user found it too many actions (2026-12-01).

The expected outcome: the queue shows the state of the pipeline of an open pull request, `pipeline pending`, `ready to
merge` or `checks failed`, with a link to the pull request; `f` on a `ready to merge` issue starts `/merge-pull-request`
in a tab of its worktree, and is refused while the pipeline is pending or failed. Once the host merged the pull
request, the UI pulls the trunk from its remote (SUM-5) and ends the issue (SUE-1) on its own, at the next read, with
no other key.

# Findings
* Request of the user on 2026-12-01, after `refuse_the_local_merge_of_an_issue_when_the_project_merges_back_by_pull_request`:
  "f dans cardinal ui doit lancer le merge-pull-request. Cette action n'est possible que si le pipeline de pr est
  vert. Cardinal UI doit afficher pipeline pending puis passer a ready to merge quand le pipeline est ok. Il affiche
  aussi un lien vers la PR."
* Decisions taken with the user on 2026-12-01: the UI pulls and ends by itself once the pull request reads `merged`
  (no second `f`); the state of the checks comes from the same `gh pr list` call as the pull request
  (`statusCheckRollup`), within its limits of 10 seconds per call and one read a minute (SUQ-8); the link is an OSC 8
  hyperlink on `pr #<n>` in the queue, its URL in plain text in the summary `i`; the refusal of the local merge
  (SUM-6) stays as it is.
* `crates/cardinal-ui/src/review.rs` already starts a skill in a tab of the worktree of a `merge pending` issue
  (`w`, SUR-1 to SUR-4: zellij needed, the waiting session ended first); `f` can reuse it with `/merge-pull-request`.
* `skill:merge-pull-request` already waits for the checks of the host and asks the user to confirm the merge
  (ADR 0038).

# Approach
1. Read the checks: add `statusCheckRollup` and `url` to the fields of `gh pr list` (`pulls.rs`), and fold the
   rollup into one state: `pending` (a check queued or running), `failed` (a check failed, cancelled or timed out),
   `passed` (all done and successful, or no check). Candidates for a pull request with no check: `passed`, or a
   state of its own.
2. Show it in the queue after `pr #<n> open`: `pipeline pending`, `ready to merge`, `checks failed`; `pr #<n>` an
   OSC 8 link to the URL (plain in `--print`), the URL in the summary.
3. `f` in pull-request mode: on `ready to merge`, start the tab of `/merge-pull-request <stem>` as `w` starts its
   review; on `pipeline pending` or `checks failed`, refuse and say why; the help line and the palette offer `f merge`
   only on `ready to merge` (SUA-15). Decide what `w` keeps (the review alone).
4. On a read where a pull request reads `merged` and the claim is still `merge pending`: run the pull of SUM-5 then
   the end of SUE-1, once per issue, as a task of the screen (its status line), never while another task runs;
   a refusal of the pull (a dirty main worktree) is shown, not retried in a loop.

# Specs
* `specs/steering-ui-queue.md`: SUQ-8 (the state of the pipeline, the link).
* `specs/steering-ui-merge.md`: SUM-1, SUM-5, SUM-6 (what `f` does in pull-request mode, the automatic pull).
* `specs/steering-ui-review.md` (SUR) if `f` shares the start of its tab.
* `specs/steering-ui-actions.md`: SUA-15 (when `f merge` is offered); `specs/steering-ui-end.md` (SUE) for the end
  chained after the automatic pull.

# Milestone
A steering UI to command

# Resources
* `crates/cardinal-ui/src/pulls.rs`, `merge.rs`, `review.rs`, `help.rs`, `end.rs`
* `specs/steering-ui-queue.md` (SUQ-8), `specs/steering-ui-merge.md`, `specs/steering-ui-review.md`
* `docs/steering-ui.md` ("4. Merge back"), `docs/adr/0038-the-agent-merges-a-pull-request-only-on-a-confirmed-step.md`
* `files/.claude/skills/merge-pull-request/SKILL.md`

# Hints
* The UI never merges on the host itself: the merge stays the skill's, confirmed by the user (ADR 0038).
* An automatic pull must not run on every read of 2 seconds: once per pull request read `merged`, and only when the
  main worktree passes the checks of SUM-2.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
In pull-request mode, the queue shows the pipeline of an open pull request; `f` on `ready to merge` opens a tab
`merge-<stem>` running `/merge-pull-request <stem>` in the issue's worktree; once the host merged it, the screen pulls
and ends the issue by itself. Out of scope: merging on the host from the UI, the local merge, `w` (it keeps the review).

## Plan
1. [x] Pipeline state: `gh pr list` reads `url,statusCheckRollup`, folded into `pipeline pending`, `ready to merge`
   or `checks failed` after `pr #<n> open` in the queue (screen and `--print`); verified by `tests/pulls.rs` (fake
   `gh`) and an internal test of the fold; makes true SUQ-8, SUQ-10. ~300 lines. (autonomous)
2. [x] `f` starts `/merge-pull-request`: in pull-request mode, `f` and `--merge` on `ready to merge` open the tab
   `merge-<stem>` with the guards and the end of the waiting session the review already has (the start of `review.rs`
   shared), refuse on `pipeline pending` and `checks failed`; the help line and the palette offer `f merge` on
   `ready to merge` in zellij; verified by a binary test with fake `gh` and `zellij` and the help tests; makes true
   SUM-6, SUM-7, SUA-15. ~500 lines. (autonomous)
3. [x] Automatic pull and end: a read showing a pull request `merged` starts the task of `f` on its issue when no
   task runs, once per issue in a run of the screen, `pulling <stem>…` on the status line; verified by an internal
   test of the choice of the issue and of the once-only rule (the loop needs a real terminal); makes true SUM-8.
   ~200 lines. (autonomous)
4. [x] Link: `pr #<n>` an OSC 8 hyperlink on the screen (the cells of the drawn buffer rewritten, ratatui 0.29 has
   no hyperlink), plain in `--print`; `pr: <url>` in the summary `i`; verified by a test of the buffer and
   `tests/print_screen.rs`; makes true SUQ-9; specs back to `accepted`. ~200 lines. (autonomous)
5. [x] Docs and high review: the docs reread on the whole issue, the findings of `/code-review high` fixed; verified by
   `tests/end.rs` and the internal tests of `link.rs` and `pull_by_itself.rs`; makes true SUE-4 (the merge tab). (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 778afac5cb3aa20b3bd8ca78cc8bd703c8b57c19
- A pull request with no check reads `ready to merge` (answer 1 a).
- `steering-ui-actions.md` stays under `spec_max_bytes` by dropping its two notes of moved happy paths, which only closed issues cite (answer 2 a).

## Deliverable 1: pipeline state

done: `gh pr list` reads `url,statusCheckRollup`; an open pull request shows `pipeline pending`, `ready to merge` or
`checks failed` in the queue (screen and `--print`), in the roles `info`, `pass`, `fail`.

| check | result |
|---|---|
| tests | `just check` green |
| lint | clean |
| specs | SUQ-10 traced (binary + internal fold); SUQ, SUM, SUA `draft` until deliverable 4 |
| docs | `docs/steering-ui.md`, `docs/architecture.md` |
| code review | see below |

red: SUQ-10: `bad call: pr list --head a --state all --json number,state,url,statusCheckRollup --limit 1` (the row of
`a` read `merge pending (a)`, no `pr #12 open  pipeline pending`).

Code review: no findings.

## Deliverable 2: `f` starts `/merge-pull-request`

done: in pull-request mode, `f` and `--merge` on a pull request `ready to merge` open the tab `merge-<stem>` in the
issue's worktree (the start of `review.rs` shared, its guards and the end of the waiting session), and leave the
worktree for the later pull; `pipeline pending` and `checks failed` are refused with their reason; the help line and
the palette offer `f merge` on `ready to merge` in zellij.

| check | result |
|---|---|
| tests | `just check` green |
| lint | clean (the help test split under `too_many_lines`) |
| specs | SUM-6, SUM-7, SUM-H5 (its tab half), SUA-15 traced |
| docs | `docs/steering-ui.md`, `docs/architecture.md` |
| code review | see below |

red: SUM-6, SUM-7, SUM-H5, SUA-15: `--merge foo` exited 1 with `foo: pull request #12 open: merge it on the host first
(...)` on a pull request ready to merge; the help line offered no `f merge` there.

Code review: 1 finding.
- `main.rs`: `merge_branch(..)?` returns an error before `end::after_merge`: no change needed, `after_merge` passes an
  error through unchanged (its first line is `merged?`).

## Deliverable 3: automatic pull and end

done: at a read that shows a `merge pending` issue whose pull request reads `merged` in pull-request mode, the screen
starts the task of `f` on it (`pulling <stem>…`) when no task runs and it is not quitting, one issue per read, once
per issue in a run (`pull_by_itself.rs`, `Keys::pulled`).

| check | result |
|---|---|
| tests | `just check` green |
| lint | clean |
| specs | SUM-8 traced (internal: the loop needs a real terminal) |
| docs | `docs/steering-ui.md`, `docs/architecture.md` |
| code review | see below |

red: SUM-8: `no field pulled on type help::Keys` (and no module `pull_by_itself` before it).

not verified: the loop itself in a real terminal (the start at a read is three lines in `terminal.rs`).

Code review: no findings.

## Deliverable 4: link

done: `pr #<n>` is written as an OSC 8 hyperlink over the cells the frame drew it in, after each draw of the panels
(`link.rs`; a Ratatui cell cannot hold the escape sequence, ratatui#902); `--print` stays plain; the summary `i`
ends with `pr: <url>`; SUQ, SUM and SUA back to `accepted`.

| check | result |
|---|---|
| tests | `just check` green |
| lint | clean (the loop of `terminal.rs` kept under `too_many_lines`: `links`, `PullByItself::at_read`) |
| specs | SUQ-9 traced; SUQ, SUM, SUA `accepted` |
| docs | `docs/steering-ui.md`, `docs/architecture.md` |
| code review | see below |

red: SUQ-9: `find` and `write` found and wrote nothing, `of` gave no link (stubs); `text` of the summary had no
`pr: <url>`.

not verified: the click on the link in a real terminal (zellij passes OSC 8 through only in its recent versions).

Code review: no findings.

## Deliverable 5: docs and high review

done: `README.md` and the key table of `docs/steering-ui.md` name the merge by `f`; the end closes the tab
`merge-<stem>` too (SUE-4 amended); a link keeps the modifiers of its cell (the reversed video of the selected row);
an address with a control character is no link; an issue pulled with `f` is not pulled again by a read started before
its end; the doc of `Keys::merge` names SUM-7; SUM-H5 traced on the test of the pull by itself too.

| check | result |
|---|---|
| tests | `just check` green |
| lint | clean |
| specs | SUE-4 amended and traced (`the_merge_tab_of_the_issue_closes_with_its_tab`) |
| docs | `README.md`, `docs/steering-ui.md`, `docs/architecture.md` |
| code review | see below |

red: SUE-4: the end left the tab `merge-foo` open (no `close-tab-by-id 6`); SUQ-9: no `ESC [7m` before the link,
the hostile address made a link; SUM-8: `no method named pressed`.

Code review (high, on the issue): 8 findings.
- important, `end.rs`: the tab `merge-<stem>` stayed open after the end: fixed.
- important, `link.rs`: the link dropped the modifiers of the selected row: fixed.
- important, `terminal.rs`: a read started before an `f` ended could pull the same issue again: fixed (`pressed`).
- important, `pull_by_itself.rs`: a pull that fails for a passing reason (a `gh` that fails once, the merge session
  still at work for the end) is not retried by itself: not fixed, the once-only rule is the decision taken with the
  user on 2026-12-01 (no retry loop); `f` or `e` does it, and the trunk, once pulled, takes the issue out of the queue.
  not filed: no real case yet.
- nit, `pulls.rs`: an empty `statusCheckRollup` reads `ready to merge`, also before the host queued its checks, and a
  draft reads `open`: not fixed, answer 1 a; `skill:merge-pull-request` waits for the checks and stops on a draft.
  not filed: no real case yet.
- nit, `link.rs`: an address with a control character: fixed.
- nit, `help.rs`: the doc of `Keys::merge`: fixed.
- nit, `tests/review.rs`: SUM-H5 traced on its first half only: the test of the pull by itself cites it too.

Code review (low, on the deliverable): 1 finding.
- important, `pull_by_itself.rs`: `pressed` recorded an `f` that only started the merge of a pull request ready to
  merge (SUM-7), so the pull by itself never ran once it was merged: fixed, only an `f` on an issue the read shows
  merged is recorded; tested.

Code review (low, after the fix): no findings.
