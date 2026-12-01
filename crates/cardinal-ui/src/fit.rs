//! The issue rows of the queue (SUQ-11) and the worktree rows (SUS-9) fitted to the width of the screen: narrower
//! stems or paths so the priority and the state stay shown, and what follows them on rows of their own under the stem
//! or the path when it does not fit after it.

use std::ops::Range;

use ratatui::text::Span;

use crate::panels::Panel;
use crate::styled::Styled;

/// The display columns of `text`.
fn width(text: &str) -> usize {
    Span::raw(text).width()
}

/// The bytes `range` of the line `n` of `p`, with the words of its marks inside them.
fn slice(p: &Panel, n: usize, range: &Range<usize>) -> Styled {
    let mut s = Styled::plain(p.lines[n].get(range.clone()).unwrap_or(""));
    s.marks = p
        .marks
        .iter()
        .filter(|m| m.line == n && m.range.start >= range.start && m.range.end <= range.end)
        .map(|m| {
            (
                m.range.start - range.start..m.range.end - range.start,
                m.role,
            )
        })
        .collect();
    s
}

/// `s` cut to `columns` display columns, its last one `…` when it is wider.
fn cut(mut s: Styled, columns: usize) -> Styled {
    if width(&s.text) <= columns {
        return s;
    }
    let room = columns.saturating_sub(1);
    let (mut end, mut used) = (0, 0);
    for (i, c) in s.text.char_indices() {
        let w = width(c.encode_utf8(&mut [0; 4]));
        if used + w > room {
            break;
        }
        used += w;
        end = i + c.len_utf8();
    }
    s.text.truncate(end);
    s.marks.retain(|(r, _)| r.end <= end);
    s.push("…");
    s
}

/// The parts of `s` between the separators `sep`, each with its marks.
fn words(s: &Styled, sep: &str) -> Vec<Styled> {
    let mut found = Vec::new();
    let mut start = 0;
    for part in s.text.split(sep) {
        let range = start..start + part.len();
        start = range.end + sep.len();
        if part.is_empty() {
            continue;
        }
        let mut word = Styled::plain(part);
        word.marks = s
            .marks
            .iter()
            // a mark across parts keeps its role on the bytes of each part it covers
            .filter(|(r, _)| r.start < range.end && r.end > range.start)
            .map(|(r, role)| {
                let (from, to) = (r.start.max(range.start), r.end.min(range.end));
                (from - range.start..to - range.start, *role)
            })
            .collect();
        found.push(word);
    }
    found
}

/// `p` fitted to `columns` display columns (SUQ-11, SUS-9), with the rows each line of `p` takes in it: `p` itself
/// when the rows of its cells fit, else those rows with narrower stems and what follows their state under them when
/// it does not fit after it; the other lines as they are. A priority or a state no row has takes no column (the
/// worktree rows).
pub(crate) fn fit(p: &Panel, columns: usize) -> (Panel, Vec<Range<usize>>) {
    let fits = p
        .cells
        .iter()
        .all(|c| p.lines.get(c.line).is_none_or(|l| width(l) <= columns));
    if fits {
        return (p.clone(), (0..p.lines.len()).map(|n| n..n + 1).collect());
    }
    let parts: Vec<[Styled; 4]> = p
        .cells
        .iter()
        .map(|c| [0, 1, 2, 3].map(|k| slice(p, c.line, &c.ranges[k])))
        .collect();
    let widest = |k: usize| parts.iter().map(|c| width(&c[k].text)).max().unwrap_or(0);
    let (priority, state) = (widest(1), widest(2));
    // a column and the two spaces before it, none when no row has it
    let gap = |w: usize| if w > 0 { w + 2 } else { 0 };
    // the stems leave room to the priority and the state, half the width at least
    let stem = widest(0).min(
        columns
            .saturating_sub(gap(priority) + gap(state))
            .max(columns / 2),
    );
    // the first word after the state starts at one column on every row it fits after it (SUQ-3); with no priority
    // nor state (the worktrees), two after the widest path whose first word fits after it, so one path as wide as
    // the panel leaves the others on one row (SUS-9)
    let after = if priority == 0 && state == 0 {
        parts
            .iter()
            .filter_map(|[s, _, _, rest]| {
                let path = width(&s.text).min(stem);
                let first = words(rest, "  ").first().map_or(0, |w| width(&w.text));
                (path + 2 + first <= columns).then_some(path + 2)
            })
            .max()
            .unwrap_or(stem + 2)
    } else {
        stem + gap(priority) + gap(state) + 2
    };
    let mut parts = p.cells.iter().zip(parts).peekable();
    let mut lines: Vec<Styled> = Vec::new();
    let mut rows = Vec::new();
    for n in 0..p.lines.len() {
        let first = lines.len();
        let Some((c, [s, pr, st, rest])) = parts.next_if(|(c, _)| c.line == n) else {
            let mut line = slice(p, n, &(0..p.lines[n].len()));
            line.heading = p.headings.contains(&n);
            lines.push(line);
            rows.push(first..lines.len());
            continue;
        };
        let mut row = cut(s, stem);
        if priority > 0 {
            row.pad(stem + 2);
            row.append(pr);
        }
        if state > 0 {
            row.pad(stem + gap(priority) + 2);
            row.append(st);
        }
        // each word after the state while it fits, the others on rows of their own under the stem; a word wider
        // than such a row broken at its spaces
        let room = columns.saturating_sub(width(&c.hang));
        let mut fresh = false;
        let mut leading = true;
        for word in words(&rest, "  ") {
            let parts = if width(&word.text) > room {
                words(&word, " ")
            } else {
                vec![word]
            };
            // a broken word starts on a row of its own
            let broken = parts.len() > 1;
            for (k, part) in parts.into_iter().enumerate() {
                let sep = if k == 0 { "  " } else { " " };
                let start = if leading {
                    after
                } else {
                    width(&row.text) + sep.len()
                };
                // a path past the column of the first word sends it under (SUS-9)
                let full =
                    start + width(&part.text) > columns || width(&row.text) + sep.len() > start;
                if !fresh && (full || (broken && k == 0)) {
                    lines.push(std::mem::replace(&mut row, Styled::plain(c.hang.as_str())));
                    fresh = true;
                }
                if !fresh {
                    row.pad(start);
                }
                row.append(part);
                fresh = false;
                leading = false;
            }
        }
        lines.push(row);
        rows.push(first..lines.len());
    }
    let mut fitted = Panel::styled(p.title.clone(), lines, p.failed);
    fitted.corner.clone_from(&p.corner);
    (fitted, rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::{Cells, Mark};
    use crate::theme::Role;

    /// A queue panel of `rows`: each its stem, priority, state and what follows, aligned as SUQ-3 draws them, and
    /// the hang of its rows under the stem.
    fn queue(rows: &[(&str, &str, &str, &str, &str)]) -> Panel {
        let columns = |k: usize| {
            rows.iter()
                .map(|r| width([r.0, r.1, r.2][k]))
                .max()
                .unwrap_or(0)
        };
        let at = [0, columns(0) + 2, columns(0) + columns(1) + 4, 0];
        let at = [at[0], at[1], at[2], at[2] + columns(2) + 2];
        let mut lines = Vec::new();
        let mut cells = Vec::new();
        for (n, r) in rows.iter().enumerate() {
            let mut line = Styled::default();
            let mut ranges: [Range<usize>; 4] = Default::default();
            for (k, cell) in [r.0, r.1, r.2, r.3].into_iter().enumerate() {
                if k > 0 && !cell.is_empty() {
                    line.pad(at[k]);
                }
                let start = line.text.len();
                line.push(cell);
                ranges[k] = start..line.text.len();
            }
            lines.push(line);
            cells.push(Cells {
                line: n,
                ranges,
                hang: r.4.to_string(),
            });
        }
        Panel {
            cells,
            ..Panel::styled("Queue".into(), lines, false)
        }
    }

    // spec: SUQ-11 (internal: the width of a terminal, which `--print` widens to its longest line)
    #[test]
    fn what_follows_the_state_goes_under_the_stem_when_it_does_not_fit() {
        let path = "/home/user/Code/project-a-worktree-name";
        let claim = format!("claimed in {path}");
        let p = queue(&[
            ("  a", "high", "ready", &claim, "  │  "),
            ("  └─ b", "low", "blocked", "tab", "     "),
        ]);
        let (fitted, rows) = fit(&p, 60);
        assert_eq!(rows, vec![0..2, 2..3]);
        assert_eq!(fitted.lines[0], "  a     high  ready");
        assert_eq!(fitted.lines[1], format!("  │  {claim}"));
        assert_eq!(fitted.lines[2], "  └─ b  low   blocked  tab");
    }

    // spec: SUQ-11 (internal: the width of a terminal, which `--print` widens to its longest line)
    #[test]
    fn a_long_stem_is_cut_so_its_priority_and_state_stay_shown() {
        let stem = format!("  {}", "s".repeat(70));
        let p = queue(&[(&stem, "medium", "on hold", "", "     ")]);
        let (fitted, rows) = fit(&p, 60);
        assert_eq!(rows, vec![0..1]);
        let line = &fitted.lines[0];
        assert_eq!(width(line), 60, "{line}");
        assert!(line.ends_with("…  medium  on hold"), "{line}");
    }

    // spec: SUQ-11 (internal: the width of a terminal, which `--print` widens to its longest line)
    #[test]
    fn a_word_wider_than_a_row_under_the_stem_breaks_at_its_spaces() {
        let path = format!("/{},", "p".repeat(30));
        let claim = format!("claimed in {path} session ended");
        let p = queue(&[("  a", "high", "ready", &claim, "     ")]);
        let (fitted, rows) = fit(&p, 50);
        assert_eq!(rows, vec![0..3]);
        assert_eq!(fitted.lines[0], "  a  high  ready");
        assert_eq!(fitted.lines[1], format!("     claimed in {path}"));
        assert_eq!(fitted.lines[2], "     session ended");
    }

    // spec: SUQ-11 (internal: the width of a terminal, which `--print` widens to its longest line)
    #[test]
    fn rows_that_fit_stay_as_they_are() {
        let p = queue(&[("  a", "high", "ready", "tab", "     ")]);
        let (fitted, rows) = fit(&p, 60);
        assert_eq!(fitted.lines, p.lines);
        assert_eq!(rows, vec![0..1]);
    }

    // spec: SUQ-11 (internal: the roles are drawn only in a terminal)
    #[test]
    fn a_word_broken_at_its_spaces_keeps_its_role() {
        let path = format!("/{},", "p".repeat(30));
        let claim = format!("claimed in {path} session ended");
        let mut p = queue(&[("  a", "high", "ready", &claim, "     ")]);
        let at = p.lines[0].find("session ended").unwrap();
        p.marks.push(Mark {
            line: 0,
            range: at..at + "session ended".len(),
            role: Role::Muted,
        });
        let (fitted, _) = fit(&p, 50);
        let muted: Vec<&str> = fitted
            .marks
            .iter()
            .filter(|m| m.role == Role::Muted)
            .map(|m| &fitted.lines[m.line][m.range.clone()])
            .collect();
        assert_eq!(muted.concat().replace(' ', ""), "sessionended");
    }

    // spec: SUQ-11 (internal: the width of a terminal, which `--print` widens to its longest line)
    #[test]
    fn what_follows_the_state_keeps_its_column_on_the_rows_that_fit() {
        let wide = format!("claimed in /{}", "p".repeat(50));
        let p = queue(&[
            ("  a", "high", "ready", "tab", "     "),
            ("  b", "low", "blocked", "tab", "     "),
            ("  c", "low", "ready", &wide, "     "),
        ]);
        let (fitted, _) = fit(&p, 60);
        assert_eq!(
            fitted.lines[0].find("tab"),
            fitted.lines[1].find("tab"),
            "{:?}",
            fitted.lines
        );
    }

    // spec: SUQ-11 (internal: the roles are drawn only in a terminal)
    #[test]
    fn the_words_keep_their_role_on_their_new_row() {
        let mut p = queue(&[(
            "  a",
            "high",
            "ready",
            "merge pending (a-long-branch-name)  pr #12 open  ready to merge",
            "     ",
        )]);
        let line = p.lines[0].clone();
        let at = line.find("ready to merge").unwrap();
        p.marks.push(Mark {
            line: 0,
            range: at..at + "ready to merge".len(),
            role: Role::Pass,
        });
        let (fitted, _) = fit(&p, 40);
        let n = fitted
            .lines
            .iter()
            .position(|l| l.contains("ready to merge"))
            .unwrap();
        assert!(n > 0);
        let m = fitted.marks.iter().find(|m| m.line == n).unwrap();
        assert_eq!(&fitted.lines[n][m.range.clone()], "ready to merge");
        assert_eq!(m.role, Role::Pass);
    }

    // spec: SUS-9 (internal: the width of a terminal, which `--print` widens to its longest line)
    #[test]
    fn a_worktree_path_wider_than_the_panel_is_cut_and_its_state_kept() {
        let path = format!("/{}", "w".repeat(60));
        let mut line = Styled::plain(format!("{path}  main  "));
        line.mark("merged", Role::Pass);
        line.push("  session s1 ");
        line.mark("ended", Role::Muted);
        let end = line.text.len();
        let p = Panel {
            cells: vec![Cells {
                line: 0,
                ranges: [
                    0..path.len(),
                    path.len()..path.len(),
                    path.len()..path.len(),
                    path.len() + 2..end,
                ],
                hang: "  ".to_string(),
            }],
            ..Panel::styled("Worktrees".into(), vec![line], false)
        };
        let (fitted, rows) = fit(&p, 40);
        assert_eq!(rows, vec![0..2]);
        assert_eq!(fitted.lines[0], format!("{}…", &path[..39]));
        assert_eq!(fitted.lines[1], "  main  merged  session s1 ended");
        let marked: Vec<(&str, Role)> = fitted
            .marks
            .iter()
            .map(|m| (&fitted.lines[m.line][m.range.clone()], m.role))
            .collect();
        assert_eq!(marked, [("merged", Role::Pass), ("ended", Role::Muted)]);
    }

    /// A worktrees panel of `rows`: each its path then what follows it, two spaces between them (SUS-9).
    fn worktrees(rows: &[(&str, &str)]) -> Panel {
        let mut lines = Vec::new();
        let mut cells = Vec::new();
        for (n, (path, rest)) in rows.iter().enumerate() {
            let at = path.len();
            let line = format!("{path}  {rest}");
            cells.push(Cells {
                line: n,
                ranges: [0..at, at..at, at..at, at + 2..line.len()],
                hang: "  ".to_string(),
            });
            lines.push(Styled::plain(line));
        }
        Panel {
            cells,
            ..Panel::styled("Worktrees".into(), lines, false)
        }
    }

    // spec: SUS-9 (internal: the width of a terminal, which `--print` widens to its longest line)
    #[test]
    fn a_path_as_wide_as_the_panel_leaves_the_short_rows_on_one_row() {
        let long = format!("/{}", "w".repeat(78));
        let p = worktrees(&[
            ("/home/u/Code/proj", "main  free"),
            ("/a", "feature  free"),
            (&long, "branch  session s1"),
        ]);
        let (fitted, rows) = fit(&p, 78);
        assert_eq!(rows, vec![0..1, 1..2, 2..4], "{:?}", fitted.lines);
        assert_eq!(fitted.lines[0], "/home/u/Code/proj  main  free");
        assert_eq!(fitted.lines[1], "/a                 feature  free");
        assert_eq!(fitted.lines[3], "  branch  session s1");
    }
}
