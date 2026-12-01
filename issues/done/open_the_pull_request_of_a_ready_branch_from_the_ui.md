---
priority: medium
depends_on: [show_the_pull_request_of_an_issue_in_the_ui]
why: 'the issue session already opens the pull request in pull-request mode; the key covers the branch it could not'
---
# Open the pull request of a ready branch from the UI

# Goal
An issue closed on its branch may have no pull request: the session stopped with no `gh` or no remote, the user
stopped it, or the project merges back locally but wants this branch reviewed on the host. The user then pushes and
opens the pull request by hand. The expected outcome: one key of `cardinal-ui` on a `merge pending` issue with no
pull request pushes its branch and opens its pull request to the trunk.

# Findings
* "Merge back" step 3 (`files/.claude/skills/issue-workflow/details.md`): in `pull-request` mode the session runs
  `git push -u <remote> <branch>`, opens the pull request titled after the issue with the summary of the deliverables
  as its body, and with no remote or no CLI of the host prints what is left to the user.
* STU-3: the UI writes no git ref and changes the project only through the starts, merges and ends it lists; a push
  writes to the remote.

# Approach
1. Choose who opens it: (a) the UI runs `git push -u` and `gh pr create` itself, the title from the issue, the body
   from the `done:` lines of `## Tracking`; (b) the UI starts a session in the worktree of the branch whose skill
   does step 3 of "Merge back" alone.
2. Refuse, saying why: not `merge pending`, a pull request already open, no remote the trunk tracks, no `gh`.
3. The key, `cardinal-ui --open-pr <stem>` (name to choose), the help line and the palette.

# Specs
* `specs/steering-ui-actions.md` or a new `specs/steering-ui-pull-request.md`; amends STU-3 and SUA-15.

# Milestone
Review and merge a pull request by the agent

# Resources
* `files/.claude/skills/issue-workflow/details.md` ("Merge back"), `specs/steering-ui.md` (STU-3)
* `crates/cardinal-ui/src/merge.rs` (an action of the UI that writes, with its refusals)

# Hints
* Never push a branch the trunk cannot fast-forward to without saying so: the rebase is the issue session's.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

Done: every deliverable committed; left: the close of the issue.

## Understanding
The UI itself (option a) pushes the branch of a `merge pending` issue with no pull request (or only a closed one) and
opens its pull request with `gh pr create`: title from the issue, body from its `- done:` items. Out of scope: the
rebase, a fetch, updating an open pull request. Requirements: SUO (new), amends STU-3, SUA-6, SUA-15, SUP-1.

## Plan
1. [x] Move the tests of `keys.rs` (796 lines) to `keys/tests.rs`, no change of behaviour; verified by `just check`;
   makes room for the key of deliverable 3. (autonomous)
2. [x] `cardinal-ui --open-pr <stem>` in a new `open_pr.rs` (refusals, push, `gh pr create`, a `pulls` read that
   tells "none" from "gh failed"); verified by `tests/open_pr.rs` (a bare remote, a fake `gh`); makes true SUO-2,
   SUO-3, STU-3. (autonomous)
3. [x] The key `u`, its help line and palette entry, run as a task; verified by the tests of `keys`, `help.rs`,
   `palette.rs` and a `--print` of the help line; makes true SUO-1, SUA-6, SUA-15, SUP-1. (autonomous)
4. [x] The fixes of the `high` review: why a push failed, why `gh` cannot list, the pull requests read again after an
   opening, a title past the front matter; verified by `tests/open_pr.rs`, `open_pr.rs`, `pulls.rs`; makes true SUO-2,
   SUO-3, STU-3. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: b527bc0271ccfd9008ad1283e03d7e366aa7cdd1
- The UI pushes and runs `gh pr create` itself, no session (1 a).
- Key `u` (2 a); flag `--open-pr <stem>` (4 a).
- A branch lacking commits of the trunk's upstream is refused, pointing at `rebase-issue` (3 a).

## Deliverable 1: the tests of `keys.rs` moved
- done: the `tests` module of `keys.rs` moved, unchanged, to `keys/tests.rs` (`keys.rs` 796 → 348 lines); the
  drafts of SUO and the amendments of STU-3, SUA-6, SUA-15, SUP-1 committed with it.

| check | result |
|---|---|
| tests | `just check` passes, no test changed |
| lint, project check | pass |
| specs | `check-specs`: no line on SUO but its draft state |
| docs | none (no behaviour) |
| code review | see below |

- red: none (a move).
- Code review: no findings.
- not verified: nothing.
- decisions needed: none.

## Deliverable 2: `--open-pr <stem>`
- done: `cardinal-ui --open-pr <stem>` (`open_pr.rs`) refuses as SUO-2 says, then pushes the branch (`git push -u`, no
  prompt, 60 s) and runs `gh pr create` with the title and the `- done:` items of the closed issue; `merge.rs` shares
  the read of the trunk's upstream (`merge::upstream`) and the no-prompt git run (`merge::remote_git`) with the fetch
  of SUM-5; `pulls::list` tells "none" from "gh failed"; SUO-3 names the title of an issue with no heading; docs:
  `docs/steering-ui.md`, `docs/architecture.md`, `README.md`.

| check | result |
|---|---|
| tests | `tests/open_pr.rs` 10 pass, `open_pr.rs` 1 unit test; `merge_pulled`, `pulls` unchanged and passing |
| lint, project check | pass |
| specs | `check-specs`: no line on SUO but its draft state |
| docs | updated |
| code review | see below |

- red: SUO-H1, SUO-2, SUO-3: the 10 tests of `tests/open_pr.rs` failed with exit `Some(2)` (the usage line:
  `--open-pr` unknown).
- Code review: no findings.
- not verified: a real `gh` and a real host (fakes and a local bare remote only).
- decisions needed: none.

## Deliverable 3: the key `u`
- done: `u` on a `merge pending` issue with no pull request read, or only a closed one, runs the opening of
  deliverable 2 as a task (`opening the pull request of <stem>…`); `u pull request` on the help line after `w review`
  and in the palette; `u` off an issue of the queue says `u acts on an issue of the queue: select one` (shared with
  `w`); SUO, STU, SUA and SUP `accepted`; docs: the keys, the merge back and the command line of
  `docs/steering-ui.md`.

| check | result |
|---|---|
| tests | `help.rs`, `palette.rs`, `keys/tests.rs`, `open_pr.rs` and `tests/print_help.rs` pass |
| lint, project check | pass |
| specs | `check-specs`: no line on the specs changed |
| docs | updated |
| code review | see below |

- red: SUO-1: the tests failed to compile (`help::Keys` has no field `open_pr`, no `Action::OpenPr`).
- Code review: no findings.
- not verified: the key pressed in a real terminal (`--print` and the internal tests only).
- decisions needed: none.

## Deliverable 4: the fixes of the `high` review
- done: a failed push names why, not its `To <url>` line (`merge::remote_git`, the fetch of SUM-5 too); `gh cannot
  list` adds the failure of `gh pr list` (`pulls::list` returns it); an opened pull request makes the next read ask
  `gh` again (`pulls::forget`); the title skips the front matter; SUO-2, SUO-3 and STU-3 amended, a non-goal added
  (no force-push).

| check | result |
|---|---|
| tests | `tests/open_pr.rs` 11 pass, `open_pr.rs`, `pulls.rs` unit tests pass |
| lint, project check | pass |
| specs | `check-specs`: no line on the specs changed |
| docs | the specs; the guide's wording still holds |
| code review | see below |

- red: SUO-2, SUO-3: `gh cannot list the pull requests of foo` without its cause; `git push …: exit 1: To <remote>`
  without `(non-fast-forward)`; STU-3, SUO-3: `forget` and the front matter skip missing (did not compile, wrong title).
- Code review (`high`): 7 findings.
  - push rejected after a rebase of a pushed branch: not fixed by a force-push (a history rewrite the UI must not do
    unasked); the failure now names `(non-fast-forward)`, a non-goal says so.
  - push failure showing `To <url>`: fixed.
  - `GIT_SSH_COMMAND` overriding `core.sshCommand`: not filed: code reading only, already true of the fetch of SUM-5,
    no real case seen.
  - help line stale for a minute after an opening: fixed.
  - `gh` failure cause dropped: fixed.
  - a fork whose `gh` default repository differs from the pushed remote: not filed: code reading only, no real case.
  - a `# ` comment in the front matter taken as the title: fixed.
- Code review (`low`): no findings.
- not verified: a real host (fakes and a local bare remote only).
- decisions needed: none.
