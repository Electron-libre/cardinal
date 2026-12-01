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
