---
priority: high
why: 'A review that read nothing passes the gate as a clean one, and an issue now rests on a single review: 14 of 749 reviews started from a base commit read that commit instead.'
---
# Hand the review a target it cannot read as a commit

# Goal
The line `cardinal run review-target <base>` prints (`'<base>' -- ':/' <exclusions>`) means "the work tree against
`<base>`". Handed to `/code-review` as step 4 of `skill:issue-workflow` asks, it can be read as "the commit `<base>`".
The review then covers none of the issue and returns no finding, while the gate records it as started from `<base>`
with every changed file seen, so `close-issue` accepts it. The outcome: the target can only be read as the diff
against `<base>`, and a review that read another scope, or an empty one, is noticed before the issue closes.

# Findings
Review of the issue `leave_the_commits_of_some_scopes_out_of_the_changelog` on 2026-12-22 (base `7f93e110`, change
`9b72fa65`: 10 files, 9 of them outside `issues/`), three runs by separate agents:

| Args of `code-review` | What it reviewed | What the marker recorded |
|---|---|---|
| `high '7f93e110' -- ':/' <exclusions>` (the line as printed) | the commit `7f93e110` itself, which only adds a file under the excluded `issues/`: it said the scope was empty and returned no finding | not noted; by REV-26, the base `7f93e110` and every file changed since |
| `high 7f93e110..HEAD` | the range | the base `HEAD` and no file seen: a range does not resolve to a commit, so `close-issue` would refuse (REV-25) |
| `high the change shown by the command: git diff '7f93e110' -- ...` | not stated by the review; no finding | the base `7f93e110` and every file seen |

* The first run is the dangerous one: only its text told that it had read nothing. The second fails safe.
* `record` keeps the base from the `args` and the files from git (`base_of` and `record` in `marker.rs`); it reads of
  the response only that a `result` text exists (REV-23), never what the review covered.
* Measured on 2026-12-22 on the transcripts of every project of the user (2026-11-03 to 2026-12-22, Claude Code 2.1.312
  to 2.1.354), by the git commands of each reviewer handed a line `<commit> -- ':/' ...`:

  | Line handed | Reviewers | Read the diff against the base | Read the commit itself (`git show`) |
  |---|---|---|---|
  | from a commit | 753 (749 reviews) | 739 | 14 (14 reviews, at least 9 answering an empty list) |
  | from `HEAD` | 2,626 | 2,615 | 0 (11 ran no git command: login or launch failures seen in the ones read) |

  The misread bases looked at (8 of the 14) are commits that touch only `issues/` or the roadmap, as the base of an issue often is.
* The range and the command of the table above did read the whole diff, by the commands of their reviewers.
* `skill:review-pull-request`, `skill:merge-pull-request` and `skill:release` hand the same line over. With no
  argument it starts with `'HEAD'`, which could be read as the last commit; not observed.

# Approach
Measure first: look in the transcripts for the `code-review` calls whose args are a line of `review-target`, and count
those that reviewed the commit instead of the diff. Then, candidates (they can be combined):

1. `review-target` prints a line that names the command, such as `the change shown by: git diff '<base>' -- ...`.
   `base_of` already takes the word before `--`, so the marker needs no change (third run). The line is then no longer
   the bare arguments of `git diff`: RVT-1, RVT-2, RVT-5 and RVT-H1 change.
2. The skills keep the printed line as it is and put the wording around it in the prompt of the agent. No code
   changes, but the four skills must each say it.
3. The prompt asks the agent to return, with the findings, the scope it read (the command it ran and the number of
   files); the session compares it with the diff and runs the review again when it is empty or another one. This
   covers the misreadings the wording does not prevent, but rests on the session, not on the gate.

Recommended: 1 with 3. Check it by a review of an issue whose base commit only touches `issues/`, the case that failed.

# Specs
* `specs/review-target.md`: amends RVT-1, RVT-2, RVT-5 and the scenarios that quote the line (candidate 1).
* `specs/review-gate.md`: REV-26 and its scenario quote the args; the rule should hold as it is, to be proved with the
  new line.

# Resources
* `crates/cardinal/src/tools/review_target.rs`, `crates/cardinal/tests/review_target.rs`
* `crates/cardinal/src/tools/review_gate/marker.rs` (`base_of`, `record`), `crates/cardinal/tests/review_gate_issue.rs`
* `files/.claude/skills/issue-workflow/SKILL.md` (step 4) and the skills `review-pull-request`, `merge-pull-request`
  and `release`
* `docs/adr/0041-an-issue-is-reviewed-once-by-a-separate-agent.md`

# Hints
* Don't hand a range (`<base>..HEAD`): the marker does not record it from the base, and it leaves the uncommitted
  edits out.
* The word right before `--` must stay the base, quoted or not: anything between them makes the marker fall back to
  `HEAD`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-22

## Understanding
The target must be a command, `git diff '<base>' -- ...`, that nobody can read as the commit it starts from, and the gate
must not count a review handed the former line. Out of scope: proving what a reviewer read, which `/code-review` does not
say; reviewing again the 14 past changes.

## Plan
1. [x] The target is a command: `review-target` prints `git diff '<base>' -- ...`, the marker takes a base only from that
   form, the skills hand it over and run the review again when its answer names an empty or another scope; docs, synced
   copies; about 150 lines. Verified by `tests/review_target.rs`, `review_gate_record.rs`, `review_gate_issue.rs`,
   `skills_review.rs`, then by the review of this issue, whose base only touches `issues/`: the case that failed. Makes
   true RVT-1, RVT-2, RVT-5, RVT-H1, REV-26. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: becf4a0bfa3f9ff4cf7b6701a30c2b4d28c88a30
- 1 a: a review handed the former line is recorded from `HEAD`, so it closes no committed issue.
- 2 a: `issue-workflow` runs the review again when its answer names an empty or another scope.

## Reviews
1. The target is a command. `project-check` and `cardinal check` green.
   red: RVT-1, RVT-2, RVT-5, RVT-H1: `left: "'HEAD' -- ':/' ..."`; REV-26: the marker started from the commit of the
   former line instead of `HEAD`.

Code review: 2 findings, `high` on the whole issue by a separate agent (2 min), its reviewer seen running
`git diff 'becf4a0b' -- ...`; both fixed, with a test seen red:
* a command wrapped in backticks or quotes named no base, so a good review was refused: accepted (REV-26);
* an issue whose diff is empty once the exclusions are out had its review started again without end: only when the
  printed line shows changes.
2. Fix the findings. `project-check` and `cardinal check` green. No second review: the files are those it saw.
   A change of managed copies only still needs the user's waiver to close (not filed: no case seen).
