---
priority: low
why: 'next-issue.rs sits just under the size limit and two other tools depend on it for a grammar it merely hosts'
---
# Move the issue-file grammar into a module of its own

# Goal
The grammar of an issue file lives inside one tool, and the front matter of a Markdown file is split by four
readers with their own rules. The expected outcome: the issue-file grammar in a module of its own, and one
front-matter reader used by every tool.

# Findings
* `crates/cardinal/src/tools/next_issue.rs:180-290` (`body`, `is_heading`, `heading_name`, `names_section`,
  `priority`, `on_hold`, `depends_on`) is imported by `crates/cardinal/src/tools/check_issue.rs:12,36-44,97` and
  `crates/cardinal/src/tools/delivered_quality.rs:144`; `next_issue.rs` is 792 lines, the limit 800.
* Front matter split four times with different delimiter rules: `next_issue.rs:225-240`,
  `crates/cardinal/src/tools/check_specs.rs:280-285` (closing `---` found by `position`, `trim`),
  `crates/cardinal/src/memory.rs:210-221` and `crates/cardinal/src/tools/fixed_context.rs:122-128`
  (first line `trim`).
* Found by `skill:audit-code` on 2026-11-30.

# Approach
1. Move the grammar to `crates/cardinal/src/tools/issue_file.rs` (or `markdown.rs`), the callers re-pointed.
2. One `markdown::front_matter(text)` returning the front-matter lines and the offset of the body, used by the four
   readers; settle one delimiter rule (trailing spaces, CRLF).

# Milestone
One implementation per rule

# Resources
* `crates/cardinal/src/markdown.rs`, `issues/done/unify_the_fence_grammars_of_the_markdown_scanners.md`

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
The issue-file grammar (headings, sections, title, milestone, `priority`, `on_hold`, `depends_on`) leaves
`next_issue.rs` for `tools/issue_file.rs`, and one `markdown::front_matter` splits the front matter for the four
readers. Pure refactor, no spec: only the delimiter rule of the edge cases moves (one `---` rule for all).

## Plan
1. [x] Move the grammar: `title_of`, `is_heading`, `heading_name`, `names_section`, `body`, the front-matter keys,
   `priority`, `on_hold`, `depends_on`, `milestone` move unchanged to `crates/cardinal/src/tools/issue_file.rs`,
   `next_issue`, `check_issue`, `delivered_quality` re-pointed; verified by the existing tests (`just check`).
   (autonomous)
2. [x] One front-matter reader: `markdown::front_matter(text)` returns the front-matter lines and the offset of the
   body (`None` when the file opens none or leaves it unclosed), its `---` delimiter the line trimmed of its end
   (trailing spaces, CRLF), used by `issue_file`, `check_specs`, `memory::scoped`, `fixed_context::description_bytes`;
   verified by unit tests of `markdown.rs` (trailing spaces, CRLF, indented `---`, unclosed) and the existing tests.
   (autonomous)
3. [x] Fixes of the `high` review of the issue: `issue_file::front_matter` renamed `front_matter_value` (two
   `front_matter` of different shapes), `heading_name` private; verified by `just check`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 541760680079eb9c23f67528148211d13f628de7
- Delimiter: a `---` line trimmed of its end only (trailing spaces, CRLF); an indented `---` delimits nothing (1 a).
- Unclosed front matter: no front matter, for every reader (2 a).

## Summary 1
- done: the issue-file grammar moved unchanged from `next_issue.rs` (788 → 655 lines) to `tools/issue_file.rs`.

| check | result |
|---|---|
| tests | `just check` green |
| lint | clean |
| specs | unchanged, check green |
| docs | no document cites the moved functions |
| code review | low |

- red: none (pure move, the existing tests guard it)
- Code review: no findings
- not verified: nothing
- decisions needed: none

## Summary 2
- done: `markdown::front_matter` splits the front matter for `issue_file`, `check_specs`, `memory::scoped` and
  `fixed_context::description_bytes`; one delimiter rule (decisions 1 a, 2 a).

| check | result |
|---|---|
| tests | `just check` green, 5 new unit tests in `markdown.rs` |
| lint | clean |
| specs | unchanged, check green |
| docs | module doc of `markdown.rs` |
| code review | low |

- red: none (refactor, no spec id): the unit tests failed with `unresolved import super::front_matter` before the code
- Code review: no findings
- not verified: nothing
- decisions needed: none

## Summary 3
- done: the fixes of the `high` review of `541760680079..HEAD` (6 findings, all nits).

| check | result |
|---|---|
| tests | `just check` green |
| lint | clean |
| specs | unchanged, check green |
| docs | no document cites the renamed functions |
| code review | low |

- red: none (rename)
- High review: 6 findings
  - `front_matter` named twice: fixed (`front_matter_value`).
  - `heading_name` wider than needed: fixed (private).
  - unclosed front matter counts 0 description bytes: not fixed, decision 2 a.
  - indented `---` no longer a delimiter for `check-specs` and the rules: not fixed, decision 1 a.
  - `crates/cardinal/tests/skills.rs` parses skill front matter with its own rule: not filed: test helpers reading
    the LF files of this repository, no tool; no case where they disagree on a real file.
  - commit `cd2e3dc` typed `refactor` though it changes edge cases: not fixed, rewriting history is the user's call.
- Code review: no findings
- not verified: nothing
- decisions needed: none
