---
priority: medium
why: 'A citation of a withdrawn requirement is false coverage that no check reports: a project found four by hand.'
---
# Refuse a test that cites a withdrawn requirement

# Goal
A `// spec:` tag may name a requirement whose statement starts with `withdrawn:`. `check-specs` accepts it: the test
looks traced while it proves nothing live, and the requirement that replaced the withdrawn one gets no trace from it.
The outcome: `check-specs` reports each citation of a withdrawn requirement, with its file and line and the
replacement the withdrawn statement names when it names one.

# Findings
* A project audit (2026-12-18) found four tests citing withdrawn requirements (one moved to another id, one replaced,
  one dropped with no replacement); `cardinal run check-specs` printed no warning for them on 2026-12-20.
* `spec-coverage` treats such a citation as no citation (COV-3, `crates/cardinal/tests/spec_coverage.rs`), so it
  only lists a file whose every citation is withdrawn, draft or unknown; a file citing one live and one withdrawn id
  is not listed.

# Approach
1. In `check-specs`, collect the withdrawn ids while reading the specs and report each `spec:` tag that names one,
   as an error (it blocks `project-check`) or a warning first.
2. Name the replacement when the withdrawn statement says `moved to <ID>` or `replaced by <ID>`.

# Resources
* `crates/cardinal/src/tools/project_check.rs`, the spec-checking tool, `files/specs/README.md` (withdrawn
  requirements), `crates/cardinal/tests/spec_coverage.rs`.
