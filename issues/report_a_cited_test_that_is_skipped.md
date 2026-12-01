---
priority: low
why: 'a guard against a mistake not seen yet in this repository: no commit since October skipped a test, and a requirement left with no citation is already a problem of check-specs'
---
# Report a cited test that is skipped

# Goal
A test that proves a requirement (`// spec: ABC-n`) can be turned off without removing its citation: an
`#[ignore]` attribute in Rust, a `skip`/`xfail` marker or an `.only` on a sibling in other stacks. The spec check then
still counts the requirement as traced while no run proves it. Under the pressure of a red check, an agent may skip the
test instead of fixing the code ("moving the goalposts", the rule the Ratchet harness states for its executor). The
expected outcome: the spec check reports, as a problem naming the file, the line and the ids, a citation whose test is
skipped, so `project-check` and the review step see it before the commit.

# Findings
* The idea comes from the study of Ratchet (github.com/afrizzal/ratchet, 2026-11-30): its executor may never edit an
  acceptance criterion, weaken or skip a test to reach green; the rule is an instruction only, no check enforces it.
* A requirement whose last citation is removed is already caught: `check-specs` reports an `accepted` spec with a
  requirement or a happy path no test cites (`specs/README.md`, TRC-23). The gap left is a citation kept on a test that
  no longer runs.
* No observed case: `git log -S'#[ignore'` finds only the three commits that first wrote the harness content; the
  removals of `// spec:` lines since 2026-10-01 are moves of requirements between specs (e.g. 395743b1, 91dc52f8),
  not weakened tests. This is why the priority is low.

# Approach
1. In the spec checker, for a `.rs` citation, read the attributes between the citation and its `fn` (TRC-13 already
   walks them) and report a problem when one of them is `#[ignore]` or `#[ignore = "..."]`.
2. For the other stacks of TRC-12, the same on the decorator lines (`@pytest.mark.skip`, `@unittest.skip`,
   `@Disabled`) and on the test call (`it.skip`, `test.skip`, `xit`, `t.Skip()` in the body is out of reach): pick the
   few markers worth a rule, leave the rest a non-goal.
3. Optional, to be weighed at the plan: a line in the `issue-workflow` step 3.3 ("never skip, weaken or delete a test to
   reach green; a test that is wrong is a decision for the user") if the Claude Code system prompt does not already
   say it (ADR 0037).

# Specs
* `specs/spec-tracing.md`: a new requirement TRC-n for a skipped cited test, with its scenarios and the non-goals
  (a weakened assertion, a skip decided at run time).

# Resources
* `specs/spec-tracing.md` (TRC-12, TRC-13, TRC-23), `specs/README.md` (the checker's problems)
* `docs/adr/0005-the-gates-catch-mistakes-not-bypasses.md`: the check catches a mistake, not a deliberate bypass
* `docs/adr/0037-the-harness-repeats-nothing-of-the-system-prompt-of-claude-code.md`, before adding the instruction of
  approach 3

# Hints
* An `#[ignore]` on a slow test run by a separate recipe may be legitimate: the requirement may need a way out (a
  reason, as `(internal: <reason>)` gives one for TRC-6), to decide at the plan.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
Make `check-specs` fail on a citation whose test is turned off by a static marker: `#[ignore]` in Rust (TRC-25), a
skip decorator (TRC-26) or a skip call (TRC-27) elsewhere. Out of scope: run-time skips, weakened assertions, `.only`
on a sibling, a way out for a legitimately ignored test (none observed).

## Plan
1. [x] Rust `#[ignore]`: `citations.rs` reads the attributes between the citation and its `fn` and reports the
   citation (file, line, ids); the existing case of `tests/check_specs.rs` that cites an ignored test uses another
   attribute; spec amended (Behaviour/Contract, TRC-25 to TRC-27, draft); verified by a new
   `tests/check_specs_skipped.rs` (`check_specs.rs` is over the file-size limit); makes true TRC-25 (autonomous).
2. [ ] Other stacks: the decorator lines and the test line of a non-`.rs` citation; verified by the same test file;
   makes true TRC-26, TRC-27; spec `accepted`; `specs/README.md` (Check) names the new problem.
3. [x] Instruction: one line in step 3.3 of `files/.claude/skills/issue-workflow/SKILL.md` ("never skip, weaken or
   delete a test to reach green; a wrong test is a decision for the user"), absent from the Claude Code system
   prompt (ADR 0037); `just sync`; verified by `just check-cardinal` (autonomous).

## Decisions
- Mode: autonomous
- Base commit: ec0a6d01c9d97d152d2b39b011f2f393ea7a7583
- No way out for a legitimately ignored test: always a problem (non-goal of the spec) (1 a).
- The instruction of approach 3 is added, deliverable 3 (2 a).
- The Intent of `spec-tracing.md` is shortened under 600 characters in deliverable 1 (3 a).

## Deliverable 1
- done: `check-specs` reports a Rust citation whose test carries `#[ignore]` or `#[ignore = "..."]`; the spec takes
  Behaviour/Contract and TRC-25 to TRC-27 (draft), its Intent under 600 characters; `specs/README.md` (Check) names
  the problem.
- checks: tests ok, lint ok, specs ok, docs ok (`specs/README.md`, `//!` of `citations.rs`).
- Code review: no findings.
- red: TRC-25: the checker passed a cited `#[ignore]` test (`: passed`).
- not verified: `the_user_reads_the_trend_and_the_quality_per_milestone` (`cardinal-ui/tests/measures.rs`) fails when
  the temp dir path holds `cardinal-report` (this worktree's scratchpad), on the base commit too; the checks ran with
  another `TMPDIR`. Not filed: an artefact of the worktree name.

## Deliverable 2
- done: `check-specs` reports a non-`.rs` citation whose decorators skip the test (`pytest.mark.skip`,
  `pytest.mark.xfail`, `unittest.skip`, `unittest.expectedFailure`, `Disabled`, `Ignore`) or whose test line is a skip
  call (`it.skip(`, `test.skip(`, `describe.skip(`, `xit(`, `xtest(`, `xdescribe(`); spec `accepted`; the Check
  paragraph of `specs/README.md` names both, its lines rewrapped where deliverable 1 left one too long.
- checks: tests ok, lint ok, specs ok, docs ok (`specs/README.md`, `//!` of `citations.rs`).
- red: TRC-26, TRC-27: the checker passed a cited test skipped by a decorator or a call (`: passed`).
- Code review: 1 finding: `#[ignore="reason"]` (no space) was missed: fixed, TRC-25 reworded, test case added.
- not verified: the same `cardinal-ui` measures test as deliverable 1 (temp dir path), checks run with another `TMPDIR`.

## Deliverable 3
- done: step 3.3 of `issue-workflow` says never to skip, weaken or delete a test to reach green, but to ask; synced.
  The wording is the short one: `SKILL.md` sits at its budget of 12,000 bytes (`issue_workflow_skill.rs`).
- checks: tests ok, lint ok, specs ok, docs ok, `just check-cardinal` ok.
- red: none (an instruction, no test).
- Code review: no findings.
