//! The grammar of the `roadmap` documents shared by `release` (REL-9), `close-issue` (CLS-8) and `next-issue`
//! (NXT-10): a milestone is a `## <name>` heading outside code blocks and HTML comments (RMP-1), its body the lines of
//! its section outside them.

/// Whether each line of `lines` is text, not part of a code block (the fences of a fenced one included) or of an HTML comment (RMP-1).
fn visible(lines: &[&str]) -> Vec<bool> {
    let (hidden, _, _) = crate::markdown::hidden(lines);
    hidden
        .into_iter()
        .map(|(fenced, commented)| !fenced && !commented)
        .collect()
}

/// A milestone of a roadmap: its name, the index of its heading and the indexes of the visible lines of its body.
pub(super) struct Milestone {
    pub(super) name: String,
    pub(super) start: usize,
    pub(super) body: Vec<usize>,
}

/// The milestones of a roadmap whose lines (each with its line end) are `lines`, in order.
pub(super) fn milestones(lines: &[&str]) -> Vec<Milestone> {
    let mut out: Vec<Milestone> = Vec::new();
    for (i, shown) in visible(lines).into_iter().enumerate() {
        if !shown {
            continue;
        }
        if let Some(name) = lines[i].strip_prefix("## ") {
            out.push(Milestone {
                name: name[..name.find("<!--").unwrap_or(name.len())]
                    .trim()
                    .to_string(),
                start: i,
                body: Vec::new(),
            });
        } else if let Some(m) = out.last_mut() {
            m.body.push(i);
        }
    }
    out
}

/// The states of a milestone the seeded roadmap documents (`seed/ROADMAP.md`).
pub(super) const STATES: [&str; 4] = ["idea", "shaped", "in issues", "done"];

/// `text` without its trailing HTML comment, trimmed.
fn uncommented(text: &str) -> &str {
    text[..text.find("<!--").unwrap_or(text.len())].trim()
}

/// Whether `line` is the field `key` of a milestone (`- State: done`).
pub(super) fn is_field(line: &str, key: &str) -> bool {
    line.trim_start_matches(['-', ' ']).starts_with(key)
}

impl Milestone {
    /// The index of the first `State:` line of the milestone whose value is `value`.
    pub(super) fn state_line(&self, lines: &[&str], value: &str) -> Option<usize> {
        self.body.iter().copied().find(|&i| {
            is_field(lines[i], "State:")
                && lines[i]
                    .split_once(':')
                    .is_some_and(|(_, v)| v.trim() == value)
        })
    }

    /// The value of its first field `key` (`State:`), without a trailing HTML comment, trimmed.
    pub(super) fn field(&self, lines: &[&str], key: &str) -> Option<String> {
        self.body
            .iter()
            .find(|&&i| is_field(lines[i], key))
            .and_then(|&i| lines[i].split_once(':'))
            .map(|(_, v)| uncommented(v).to_string())
    }

    /// Its first field `key` (`Goal:`) read as `field` reads it, followed by the non-blank lines of its body right
    /// under it indented deeper than it that open no list item, each trimmed, joined by one space (RMP-8).
    pub(super) fn paragraph(&self, lines: &[&str], key: &str) -> Option<String> {
        let at = self.body.iter().position(|&i| is_field(lines[i], key))?;
        let mut text = self.field(lines, key)?;
        let indent = |line: &str| line.len() - line.trim_start().len();
        let depth = indent(lines[self.body[at]]);
        // the body skips the hidden lines: a line under the field is the next index
        let under = self.body[at + 1..].iter().zip(self.body[at] + 1..);
        for line in under
            .take_while(|(i, next)| *i == next)
            .map(|(&i, _)| lines[i])
        {
            let item = ["- ", "* ", "+ "]
                .iter()
                .any(|m| line.trim_start().starts_with(m));
            if indent(line) <= depth || line.trim().is_empty() || item {
                break;
            }
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(uncommented(line));
        }
        Some(text)
    }

    /// The reason of its `On hold:` field, if it has one (NXT-16, RMP-6).
    pub(super) fn hold(&self, lines: &[&str]) -> Option<String> {
        self.field(lines, "On hold:")
    }

    /// The indented lines of its `Issues:` list, joined, up to its first non-blank line not indented: a blank line
    /// between two items (a loose list) ends none of it (RMP-9).
    pub(super) fn issues(&self, lines: &[&str]) -> String {
        self.body
            .iter()
            .map(|&i| lines[i])
            .skip_while(|l| !is_field(l, "Issues:"))
            .skip(1)
            .take_while(|l| l.trim().is_empty() || l.starts_with([' ', '\t']))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str) -> Vec<String> {
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        milestones(&lines).into_iter().map(|m| m.name).collect()
    }

    // spec: REL-9 (internal: the fence and comment cases of the grammar the three tools share)
    #[test]
    fn a_fence_closes_on_a_bare_fence_as_long() {
        let text = "## A\n````markdown\n```\n## B\n```\n## C\n````\n```rust\n## D\n```rust\n## E\n```\n## F\n";
        assert_eq!(names(text), ["A", "F"]);
    }

    // spec: CLS-8 (internal: the fence and comment cases of the grammar the three tools share)
    #[test]
    fn a_comment_after_text_hides_only_the_lines_it_starts() {
        let text = "## A <!-- was Z -->\nShape: <!--\n## B\n    <!-- code\nUse `<!--` for notes\n## C\nX <!--\n- y\n<!--\n\n## D\n-->\n";
        assert_eq!(names(text), ["A", "B", "C"]);
        let hidden = |lines: &[&str]| crate::markdown::hidden(lines).0;
        let commented =
            |lines: &[&str]| -> Vec<bool> { hidden(lines).iter().map(|h| h.1).collect() };
        // a `<!--` that no `-->` closes in its paragraph is text
        assert_eq!(
            commented(&["Z <!--", "    ## x", "y", ""]),
            [false, false, false, false]
        );
        // an inline comment hides the lines it starts, not the one it opens on
        assert_eq!(
            commented(&["a <!-- b", "c --> d", "e"]),
            [false, true, false]
        );
        // a comment block interrupts a paragraph; a heading holds its own comment
        assert_eq!(
            commented(&["a <!--", "<!-- b", "## c", "-->"]),
            [false, true, true, true]
        );
        assert_eq!(commented(&["## a <!--", "b"]), [false, false]);
        assert!(!crate::markdown::hidden(&["a <!--"]).2);
        // a comment inside another HTML block hides the lines it starts; a heading starts with its `#`
        assert_eq!(
            names("## A\n<details>\n<!--\n## B\n-->\n</details>\n\n## C\n"),
            ["A", "C"]
        );
        assert_eq!(commented(&["## <!-- renamed --> Later"]), [false]);
        // an indented block after a paragraph and a fenced block in a quote are code, comment openers included
        assert_eq!(
            hidden(&["p", "", "    <!-- x", "    y", "> ```", "> z", "> ```"]),
            [
                (false, false),
                (false, false),
                (true, false),
                (true, false),
                (true, false),
                (true, false),
                (true, false)
            ]
        );
    }

    #[test]
    fn fences_and_comments_hold_no_milestone() {
        let text = "## A\n```\n## B\n```\n<!-- one line --> \n## C\n<!--\n## D\n-->\n~~~\n## E\n```\n~~~\n## F\n";
        assert_eq!(names(text), ["A", "C", "F"]);
    }

    #[test]
    fn the_body_skips_the_hidden_lines() {
        let text = "## A\n- State: idea\n```\n- State: done\n```\n- Issues:\n  - x\n";
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let m = &milestones(&lines)[0];
        assert_eq!(m.body, [1, 5, 6]);
        assert_eq!(m.state_line(&lines, "done"), None);
        assert_eq!(m.state_line(&lines, "idea"), Some(1));
        assert_eq!(m.issues(&lines), "  - x\n");
    }

    // spec: REL-13 (internal: where a section starts, a heading inside a fence being none)
    #[test]
    fn a_milestone_starts_at_its_heading() {
        let text = "# R\n## A\n```\n## X\n```\n## B\n";
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let starts: Vec<usize> = milestones(&lines).iter().map(|m| m.start).collect();
        assert_eq!(starts, [1, 5]);
    }
}
