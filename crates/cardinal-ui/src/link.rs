//! The link of a pull request on the screen (SUQ-9): its `pr #<number>` an OSC 8 hyperlink to its address, written
//! over the cells the frame drew it in once the frame is drawn, as Ratatui counts the width of an escape sequence as
//! printed columns (ratatui#902) and would skip the cells after it.

use std::io::Write;

use ratatui::buffer::Buffer;

/// The words of a pull request on the screen and its address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub text: String,
    pub url: String,
}

/// The links of the pull requests of `queue`, those with an address (SUQ-9).
pub fn of(queue: Option<&crate::source::Queue>) -> Vec<Link> {
    queue
        .map_or(&[][..], |q| &q.issues[..])
        .iter()
        .filter_map(|i| i.pull.as_ref())
        // a control character would end the sequence early and write the rest as commands of the terminal
        .filter(|p| !p.url.is_empty() && !p.url.chars().any(char::is_control))
        .map(|p| Link {
            text: format!("pr #{}", p.number),
            url: p.url.clone(),
        })
        .collect()
}

/// Where `buffer` shows the words of each of `links`: its column, its row and the link.
fn find<'a>(buffer: &Buffer, links: &'a [Link]) -> Vec<(u16, u16, &'a Link)> {
    let area = buffer.area;
    let mut found = Vec::new();
    for y in area.top()..area.bottom() {
        let row: Vec<&str> = (area.left()..area.right())
            .map(|x| buffer[(x, y)].symbol())
            .collect();
        // a letter or a digit next to the words makes other words: `pr #12` is not in `pr #123`
        let word = |at: Option<&&str>| at.is_some_and(|s| s.chars().any(char::is_alphanumeric));
        for link in links {
            let cells: Vec<String> = link.text.chars().map(String::from).collect();
            for start in 0..row.len().saturating_sub(cells.len() - 1) {
                let drawn = row[start..start + cells.len()]
                    .iter()
                    .zip(&cells)
                    .all(|(a, b)| *a == b);
                let before = start.checked_sub(1).and_then(|b| row.get(b));
                if drawn && !word(before) && !word(row.get(start + cells.len())) {
                    let x = area.left() + u16::try_from(start).unwrap_or(u16::MAX);
                    found.push((x, y, link));
                }
            }
        }
    }
    found
}

/// Writes on `out` each of `links` `buffer` shows, over its own cells, as an OSC 8 hyperlink in the colors and the
/// modifiers of its first cell, the colors and the attributes reset after it.
pub fn write(out: &mut impl Write, buffer: &Buffer, links: &[Link]) -> std::io::Result<()> {
    use ratatui::crossterm::{cursor, queue, style};
    for (x, y, link) in find(buffer, links) {
        queue!(out, cursor::MoveTo(x, y))?;
        // the words are drawn in one style, that of their first cell
        let cell = &buffer[(x, y)];
        queue!(
            out,
            style::SetForegroundColor(cell.fg.into()),
            style::SetBackgroundColor(cell.bg.into())
        )?;
        for attribute in attributes(cell.modifier) {
            queue!(out, style::SetAttribute(attribute))?;
        }
        write!(out, "\x1b]8;;{}\x1b\\{}", link.url, link.text)?;
        write!(out, "\x1b]8;;\x1b\\")?;
        queue!(
            out,
            style::ResetColor,
            style::SetAttribute(style::Attribute::Reset)
        )?;
    }
    out.flush()
}

/// The attributes of the terminal that draw `modifier`, as the backend of Ratatui draws it.
fn attributes(modifier: ratatui::style::Modifier) -> Vec<ratatui::crossterm::style::Attribute> {
    use ratatui::crossterm::style::Attribute;
    use ratatui::style::Modifier;
    [
        (Modifier::BOLD, Attribute::Bold),
        (Modifier::DIM, Attribute::Dim),
        (Modifier::ITALIC, Attribute::Italic),
        (Modifier::UNDERLINED, Attribute::Underlined),
        (Modifier::SLOW_BLINK, Attribute::SlowBlink),
        (Modifier::RAPID_BLINK, Attribute::RapidBlink),
        (Modifier::REVERSED, Attribute::Reverse),
        (Modifier::HIDDEN, Attribute::Hidden),
        (Modifier::CROSSED_OUT, Attribute::CrossedOut),
    ]
    .into_iter()
    .filter(|(m, _)| modifier.contains(*m))
    .map(|(_, a)| a)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    fn link(text: &str, url: &str) -> Link {
        Link {
            text: text.to_string(),
            url: url.to_string(),
        }
    }

    fn buffer(lines: &[&str]) -> Buffer {
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let mut b = Buffer::empty(Rect::new(
            0,
            0,
            u16::try_from(width).unwrap(),
            u16::try_from(lines.len()).unwrap(),
        ));
        for (y, l) in lines.iter().enumerate() {
            b.set_string(
                0,
                u16::try_from(y).unwrap(),
                l,
                ratatui::style::Style::default(),
            );
        }
        b
    }

    // spec: SUQ-9 (internal: the escape sequences reach only a real terminal)
    #[test]
    fn the_words_of_a_pull_request_are_found_whole_where_the_frame_drew_them() {
        let b = buffer(&["│  a  pr #12 open│", "│  b  pr #123 open│", "│pr #12│"]);
        let links = [
            link("pr #12", "https://h/12"),
            link("pr #123", "https://h/123"),
        ];
        let found: Vec<_> = find(&b, &links)
            .into_iter()
            .map(|(x, y, l)| (x, y, l.url.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                (6, 0, "https://h/12"),
                (6, 1, "https://h/123"),
                (1, 2, "https://h/12")
            ],
            "`pr #12` is not found in `pr #123`"
        );
    }

    // spec: SUQ-9 (internal: the escape sequences reach only a real terminal)
    #[test]
    fn a_link_is_written_over_its_cells_between_the_two_sequences_of_osc_8() {
        let b = buffer(&["  pr #12 open"]);
        let mut out = Vec::new();
        write(&mut out, &b, &[link("pr #12", "https://h/12")]).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(
            out.contains("\x1b[1;3H"),
            "moved to the cell of `p`: {out:?}"
        );
        assert!(
            out.contains("\x1b]8;;https://h/12\x1b\\pr #12\x1b]8;;\x1b\\"),
            "{out:?}"
        );
        // the modifiers of the cell, as the reversed video of the selected row, are kept
        let mut selected = b.clone();
        selected.set_style(
            selected.area,
            ratatui::style::Style::default().add_modifier(ratatui::style::Modifier::REVERSED),
        );
        let mut reversed = Vec::new();
        write(&mut reversed, &selected, &[link("pr #12", "https://h/12")]).unwrap();
        let reversed = String::from_utf8(reversed).unwrap();
        let link_at = reversed.find("\x1b]8;;https").unwrap();
        assert!(reversed[..link_at].contains("\x1b[7m"), "{reversed:?}");
        let mut none = Vec::new();
        write(&mut none, &b, &[link("pr #13", "https://h/13")]).unwrap();
        assert!(none.is_empty(), "nothing written for a link not drawn");
    }

    // spec: SUQ-9 (internal: the read of a queue without a host)
    #[test]
    fn only_a_pull_request_with_an_address_is_a_link() {
        use crate::pulls::{Pipeline, Pull};
        let pull = |url: &str| Pull {
            number: 12,
            state: "open",
            url: url.to_string(),
            pipeline: Pipeline::Passed,
            ..Default::default()
        };
        let issue = |stem: &str, pull| crate::source::Issue {
            stem: stem.into(),
            title: None,
            goal: None,
            priority: None,
            state: "ready".into(),
            milestone: None,
            depends_on: Vec::new(),
            taken: None,
            tab: false,
            asleep: None,
            pull,
        };
        let queue = crate::source::Queue {
            next: None,
            issues: vec![
                issue("a", Some(pull("https://h/12"))),
                issue("b", Some(pull(""))),
                issue("c", None),
            ],
            problems: Vec::new(),
            merge_back: crate::source::MergeBack::PullRequest,
        };
        assert_eq!(of(Some(&queue)), [link("pr #12", "https://h/12")]);
        // an address that would end the sequence early is no link
        let hostile = crate::source::Queue {
            issues: vec![issue("d", Some(pull("https://h/12\x1b\\\x1b[2J")))],
            ..crate::source::Queue::default()
        };
        assert_eq!(of(Some(&hostile)), []);
        assert_eq!(of(None), []);
    }
}
