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
