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
