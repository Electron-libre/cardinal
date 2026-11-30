//! The grammar of an issue file (`specs/next-issue.md`, `specs/check-issue.md`): its headings and sections, its title
//! and milestone, and the `priority`, `on_hold` and `depends_on` of its front matter, read by `next-issue`,
//! `check-issue` and `delivered-quality`.

/// The name of the first heading of the issue `text` (`heading_name`, after its front matter and outside a fenced
/// code block, QUA-12); `None` when it has none or that name is blank (CKI-6, NXT-19).
pub(super) fn title_of(text: &str) -> Option<&str> {
    crate::markdown::fenced(body(text).lines())
        .filter(|&(_, fenced)| !fenced)
        .find_map(|(l, _)| heading_name(l))
        .filter(|t| !t.is_empty())
}

/// Whether `line` ends a section of an issue: a line opening with `# `, or a bare `#` (an empty heading).
pub(super) fn is_heading(line: &str) -> bool {
    line.starts_with("# ") || line.trim_end() == "#"
}

/// The name of the heading `line` (`is_heading`): its text after the `#`, trimmed, so `#  Goal ` names `Goal`; `None`
/// when the line is no heading (CKI-6). `next-issue` and `check-issue` compare the names of the sections through it.
pub(super) fn heading_name(line: &str) -> Option<&str> {
    is_heading(line).then(|| line[1..].trim())
}

/// Whether the heading `line` names the section `name` (CKI-6): its `heading_name` is `name` alone, or followed by
/// spaces and a note in parentheses, as the template of `skill:create-issue` writes `# Specs (optional; ...)`; a
/// title in prose, `# Tracking down a leak`, names none.
pub(super) fn names_section(line: &str, name: &str) -> bool {
    heading_name(line).is_some_and(|n| {
        n.strip_prefix(name).is_some_and(|rest| {
            rest.is_empty()
                || (rest.starts_with(char::is_whitespace) && rest.trim_start().starts_with('('))
        })
    })
}

/// The text of the issue `text` after its front matter (all of it when it opens none): where its headings are read.
pub(super) fn body(text: &str) -> &str {
    &text[split_front_matter(text).map_or(0, |(_, _, body)| body)..]
}

/// The lines of the front matter of `text` (between a first line `---` and the next `---`, line endings kept) and
/// the offsets of its closing line and of the body; `None` when the file opens no closed front matter.
fn split_front_matter(text: &str) -> Option<(Vec<&str>, usize, usize)> {
    let mut lines = text.split_inclusive('\n');
    let first = lines.next()?;
    if first.trim_end() != "---" {
        return None;
    }
    let (mut at, mut matter) = (first.len(), Vec::new());
    for l in lines {
        if l.trim_end() == "---" {
            return Some((matter, at, at + l.len()));
        }
        at += l.len();
        matter.push(l);
    }
    None
}

/// `value` without the single (a doubled `'` inside stands for one) or double quotes around it.
fn unquote(value: &str) -> String {
    let inner = |q: char| {
        (value.len() >= 2 && value.starts_with(q) && value.ends_with(q))
            .then(|| &value[1..value.len() - 1])
    };
    if let Some(v) = inner('\'') {
        v.replace("''", "'")
    } else {
        inner('"').unwrap_or(value).to_string()
    }
}

/// The value of `key` in the front matter of `text`, unquoted.
pub(super) fn front_matter(text: &str, key: &str) -> Option<String> {
    let (matter, _, _) = split_front_matter(text)?;
    matter
        .iter()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
        .map(|v| unquote(v.trim()))
}

/// The reason of the `on_hold` of the front matter of `text`, unquoted and trimmed, empty when none is given (NXT-15,
/// NXT-17).
pub(super) fn on_hold(text: &str) -> Option<String> {
    front_matter(text, "on_hold").map(|h| h.trim().to_string())
}

/// The place of a `priority` in the order: `high` first; `None` for a missing or unknown one (NXT-2).
pub(super) fn priority(text: &str) -> Option<u8> {
    match front_matter(text, "priority")?.as_str() {
        "high" => Some(0),
        "medium" => Some(1),
        "low" => Some(2),
        _ => None,
    }
}

/// The stems of the `depends_on` of the front matter of `text`, `[<stem>, ...]` on one line, each once (NXT-7): empty
/// when the key is absent, `None` when its value is not such a list (NXT-8).
pub(super) fn depends_on(text: &str) -> Option<Vec<String>> {
    let Some(value) = front_matter(text, "depends_on") else {
        return Some(Vec::new());
    };
    let inner = value.strip_prefix('[')?.strip_suffix(']')?;
    if inner.trim().is_empty() {
        return Some(Vec::new());
    }
    let mut stems: Vec<String> = Vec::new();
    for stem in inner.split(',') {
        let stem = unquote(stem.trim());
        if stem.is_empty() || stem.contains([' ', '/', '[']) {
            return None;
        }
        if !stems.contains(&stem) {
            stems.push(stem);
        }
    }
    Some(stems)
}

/// The milestone named by the first non-empty line of the `# Milestone` section of `text` (NXT-10): its heading and
/// the next one read after the front matter and outside a fenced code block (`markdown::fenced`, QUA-12), its fenced
/// lines left out.
pub(super) fn milestone(text: &str) -> Option<String> {
    let mut lines = crate::markdown::fenced(body(text).lines()).filter(|&(_, fenced)| !fenced);
    lines
        .by_ref()
        .find(|&(l, _)| names_section(l, "Milestone"))?;
    lines
        .map(|(l, _)| l)
        .take_while(|l| !is_heading(l))
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}
