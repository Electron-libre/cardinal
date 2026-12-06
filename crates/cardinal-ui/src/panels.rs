//! The panels of the screen (STU-1, STU-16): a title and one line per milestone, issue, worktree or measure, or the
//! error line of a source that could not be read (STU-6); the queue holds the milestones, each heading the tree of its
//! issues in aligned columns (SUQ-1 to SUQ-3); the words of a state carry the role of the theme they are drawn in
//! (SUS-1).

use std::ops::Range;

use ratatui::text::Line;

use crate::clock::clock;
use crate::keys::Row;
use crate::source::{Milestone, Milestones, Queue, State, Taken, Worktree};
use crate::styled::Styled;
use crate::theme::Role;
use crate::tree::{sections, Heading};

/// The title of the queue panel, the one that bears the mark of Cardinal (SUS-6).
pub(crate) const QUEUE: &str = "Queue";

/// A panel: its title, its lines and the words of its lines drawn in a role.
#[derive(Clone)]
pub struct Panel {
    pub title: std::borrow::Cow<'static, str>,
    pub lines: Vec<String>,
    pub marks: Vec<Mark>,
    /// The lines that head a section of the queue, drawn in `accent` and bold (SUQ-5).
    pub headings: Vec<usize>,
    /// Whether it shows the error of STU-6, instead of its content or above it.
    pub failed: bool,
    /// The text at the right end of its top border: the usage limits of the worktrees panel (STU-37).
    pub corner: Option<String>,
    /// The cells of the issue rows of the queue and of the worktree rows, in the order of their lines, so the screen
    /// fits them to its width (SUQ-11, SUS-9).
    pub cells: Vec<Cells>,
}

/// The cells of an issue row (SUQ-3): its line, the bytes of its stem (with what comes before it), its priority, its
/// state and what follows it (empty when nothing does), and what opens a row of its own under the stem (SUQ-11); a
/// worktree row has its path as its stem and an empty priority and state, which take no column (SUS-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cells {
    pub line: usize,
    pub ranges: [Range<usize>; 4],
    pub hang: String,
}

/// The bytes `range` of the line `line` of a panel, drawn in `role` (SUS-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub line: usize,
    pub range: Range<usize>,
    pub role: Role,
}

/// The display columns of `text`.
fn width(text: &str) -> usize {
    Line::raw(text).width()
}

impl Panel {
    fn of(title: &'static str, lines: Vec<Styled>, failed: bool) -> Self {
        Self::styled(title.into(), lines, failed)
    }

    /// The panel titled `title` of `lines`, their words in their role.
    pub(crate) fn styled(
        title: std::borrow::Cow<'static, str>,
        lines: Vec<Styled>,
        failed: bool,
    ) -> Self {
        let mut panel = Self {
            title,
            lines: Vec::new(),
            marks: Vec::new(),
            headings: Vec::new(),
            failed,
            corner: None,
            cells: Vec::new(),
        };
        for (n, line) in lines.into_iter().enumerate() {
            if line.heading {
                panel.headings.push(n);
            }
            panel.lines.push(line.text);
            panel
                .marks
                .extend(line.marks.into_iter().map(|(range, role)| Mark {
                    line: n,
                    range,
                    role,
                }));
        }
        panel
    }
}

fn panel<T>(
    title: &'static str,
    read: &Result<T, String>,
    lines: impl Fn(&T) -> Vec<Styled>,
) -> Panel {
    match read {
        Ok(content) => Panel::of(title, lines(content), false),
        Err(e) => Panel::of(title, vec![Styled::all(e.as_str(), Role::Fail)], true),
    }
}

fn milestone(m: &Milestone) -> Styled {
    let mut line = Styled::plain(format!(
        "{}  {}",
        m.name,
        m.state.as_deref().unwrap_or("(none)")
    ));
    if m.on_hold.is_some() {
        line.push(" ");
        line.mark("(on hold)", Role::Warn);
    }
    if m.awaits_release {
        line.push("  ");
        let version = m
            .proposed
            .as_ref()
            .map_or_else(String::new, |v| format!(" v{v}"));
        line.mark(&format!("awaits release{version}"), Role::Info);
    }
    if m.listed > 0 {
        line.push(&format!("  {}/{} open", m.open, m.listed));
    }
    line
}

/// What takes an issue, appended to `line`.
fn taken(line: &mut Styled, t: &Taken, asleep: bool) {
    match t {
        Taken::Claim { state, branch, .. } if state == "merge pending" => {
            line.mark("merge pending", Role::Info);
            line.push(&format!(" ({branch})"));
        }
        Taken::Claim {
            worktree, alive, ..
        } => {
            line.push(&format!("claimed in {worktree}"));
            if !*alive {
                line.push(", ");
                let ended = if asleep {
                    "session asleep"
                } else {
                    "session ended"
                };
                line.mark(ended, Role::Muted);
            }
        }
        Taken::Branch { branch, worktree } => match worktree {
            Some(w) => line.push(&format!("branch {branch} in {w}")),
            None => line.push(&format!("branch {branch}")),
        },
    }
}

/// The mark of SUQ-4 `--print` writes for an issue claimed by a session at work; the screen turns it (SUQ-4).
pub const AT_WORK: &str = "⠿";

/// The mark of SUQ-4 of an issue claimed by a session that waits for the user.
pub const WAITING: &str = "‖";

/// The mark of SUQ-4 of the issue taken as `t`, with its role, among the worktrees `worktrees`: none unless a claim
/// other than `merge pending` whose session has not ended, none either when the worktrees could not be read (STU-6);
/// waiting when the worktree at its path waits (STU-13).
fn activity(t: Option<&Taken>, worktrees: Option<&[Worktree]>) -> Option<(&'static str, Role)> {
    let Some(Taken::Claim {
        state,
        worktree,
        alive: true,
        ..
    }) = t
    else {
        return None;
    };
    if state == "merge pending" {
        return None;
    }
    let waits = worktrees?
        .iter()
        .find(|w| &w.path == worktree)
        .and_then(|w| w.session.as_ref())
        .is_some_and(|s| s.waiting.is_some());
    Some(if waits {
        (WAITING, Role::Warn)
    } else {
        (AT_WORK, Role::Accent)
    })
}

/// The role of the state of a pull request (SUQ-8): `merged` passes, `closed` warns, `open` informs.
fn pull_role(state: &str) -> Role {
    match state {
        "merged" => Role::Pass,
        "closed" => Role::Warn,
        _ => Role::Info,
    }
}

/// The role of the state of a pipeline (SUQ-10): passed passes, failed fails, pending informs.
fn pipeline_role(pipeline: crate::pulls::Pipeline) -> Role {
    match pipeline {
        crate::pulls::Pipeline::Passed => Role::Pass,
        crate::pulls::Pipeline::Failed => Role::Fail,
        crate::pulls::Pipeline::Pending => Role::Info,
    }
}

/// The role of the state of an issue (NXT-19), none for another one.
fn state_role(state: &str) -> Option<Role> {
    match state {
        "ready" => Some(Role::Pass),
        "blocked" => Some(Role::Fail),
        "on hold" => Some(Role::Warn),
        _ => None,
    }
}

/// The cells of an issue row (SUQ-3): the mark of the next issue with the tree, the mark of SUQ-4 among `worktrees`
/// and the stem, the priority, the state and what follows it.
fn cells(
    q: &Queue,
    n: usize,
    (tree, also_after): (&str, &[String]),
    worktrees: Option<&[Worktree]>,
) -> [Styled; 4] {
    let i = &q.issues[n];
    let mut stem = Styled::default();
    if q.next.as_deref() == Some(i.stem.as_str()) {
        stem.mark(">", Role::Accent);
        stem.push(" ");
    } else {
        stem.push("  ");
    }
    stem.push(tree);
    if let Some((mark, role)) = activity(i.taken.as_ref(), worktrees) {
        stem.mark(mark, role);
        stem.push(" ");
    }
    stem.push(&i.stem);
    let mut state = Styled::default();
    match state_role(&i.state) {
        Some(role) => state.mark(&i.state, role),
        None => state.push(&i.state),
    }
    let mut rest = Styled::default();
    let mut words = Vec::new();
    if let Some(t) = &i.taken {
        let mut line = Styled::default();
        taken(&mut line, t, i.asleep.is_some());
        words.push(line);
    }
    if let Some(pull) = &i.pull {
        let mut line = Styled::plain(format!("pr #{} ", pull.number));
        line.mark(pull.state, pull_role(pull.state));
        // the pipeline of a pull request still open (SUQ-10), none runs on one in conflict with its base (SUQ-12)
        if pull.open_in_conflict() {
            line.push("  ");
            line.mark("conflicting", pipeline_role(crate::pulls::Pipeline::Failed));
        } else if pull.state == "open" {
            line.push("  ");
            line.mark(pull.pipeline.words(), pipeline_role(pull.pipeline));
        }
        words.push(line);
    }
    if i.tab {
        words.push(Styled::plain("tab"));
    }
    if !also_after.is_empty() {
        words.push(Styled::plain(format!(
            "also after {}",
            also_after.join(", ")
        )));
    }
    for (k, w) in words.into_iter().enumerate() {
        if k > 0 {
            rest.push("  ");
        }
        rest.append(w);
    }
    [
        stem,
        Styled::plain(i.priority.as_deref().unwrap_or("no priority")),
        state,
        rest,
    ]
}

/// The queue panel (STU-1, SUQ-1): the error lines of the sources that could not be read, then a section per
/// milestone, its heading and its issues as a tree in aligned columns (SUQ-3), then the problems of the issue files;
/// with each row the selection rests on, an issue or the heading of a milestone `roadmap` lists, and its line, in the
/// order of the lines (STU-14); the claims marked by the worktrees `worktrees` (SUQ-4).
fn queue(
    milestones: &Result<Milestones, String>,
    queue: &Result<Queue, String>,
    worktrees: Option<&[Worktree]>,
) -> (Panel, Vec<(Row, usize)>) {
    let mut lines: Vec<Styled> = Vec::new();
    let mut errors = Vec::new();
    if let Err(e) = milestones {
        errors.push(e.as_str());
    }
    if let Ok(Milestones {
        release_error: Some(e),
        ..
    }) = milestones
    {
        errors.push(e.as_str());
    }
    if let Err(e) = queue {
        errors.push(e.as_str());
    }
    lines.extend(errors.iter().map(|e| Styled::all(*e, Role::Fail)));
    let empty = Queue::default();
    let q = queue.as_ref().unwrap_or(&empty);
    let listed = milestones.as_ref().ok().map(|ms| ms.list.as_slice());
    let sections = sections(listed, &q.issues);
    let rows: Vec<[Styled; 4]> = sections
        .iter()
        .flat_map(|s| &s.rows)
        .map(|r| cells(q, r.issue, (&r.tree, &r.also_after), worktrees))
        .collect();
    // the column each cell starts at: that of the longest cell before it plus two
    let mut columns = [0usize; 4];
    for k in 1..4 {
        let widest = rows
            .iter()
            .map(|r| width(&r[k - 1].text))
            .max()
            .unwrap_or(0);
        columns[k] = columns[k - 1] + widest + 2;
    }
    let mut rows = rows.into_iter();
    let mut selectable = Vec::new();
    let mut issue_cells = Vec::new();
    for (k, s) in sections.iter().enumerate() {
        if k > 0 {
            lines.push(Styled::default());
        }
        // the heading apart from the issue rows (SUQ-5)
        let mut heading = Styled::plain("■ ");
        heading.heading = true;
        heading.append(match &s.heading {
            Heading::Listed(n) => {
                let m = &listed.unwrap_or_default()[*n];
                selectable.push((Row::Milestone(m.name.clone()), lines.len()));
                milestone(m)
            }
            Heading::Named(name) => Styled::plain(name.as_str()),
            Heading::None => Styled::plain("No milestone"),
        });
        lines.push(heading);
        for (j, r) in s.rows.iter().enumerate() {
            let Some(row) = rows.next() else { break };
            selectable.push((Row::Issue(q.issues[r.issue].stem.clone()), lines.len()));
            let mut line = Styled::default();
            let mut ranges: [Range<usize>; 4] = Default::default();
            for (k, cell) in row.into_iter().enumerate() {
                if k > 0 && !cell.text.is_empty() {
                    line.pad(columns[k]);
                }
                let start = line.text.len();
                line.append(cell);
                ranges[k] = start..line.text.len();
            }
            issue_cells.push(Cells {
                line: lines.len(),
                ranges,
                hang: hang(&r.tree, s.rows.get(j + 1).map(|n| n.tree.as_str())),
            });
            lines.push(line);
        }
    }
    if q.issues.is_empty() && queue.is_ok() {
        lines.push(Styled::plain("No open issue."));
    }
    lines.extend(
        q.problems
            .iter()
            .map(|p| Styled::all(format!("! {p}"), Role::Fail)),
    );
    let panel = Panel {
        cells: issue_cells,
        ..Panel::of(QUEUE, lines, !errors.is_empty())
    };
    (panel, selectable)
}

/// What opens a row of its own under the stem of an issue drawn after `tree`, `next` the tree of the issue row after
/// it in its section (SUQ-11): the tree continued, its own level `│  ` when that row is drawn under it.
fn hang(tree: &str, next: Option<&str>) -> String {
    let under = next.is_some_and(|n| n.chars().count() > tree.chars().count());
    format!(
        "  {}{}",
        tree.replace("├─ ", "│  ").replace("└─ ", "   "),
        if under { "│  " } else { "   " }
    )
}

fn worktree(w: &Worktree) -> Styled {
    let mut line = Styled::plain(format!(
        "{}  {}",
        w.path,
        w.branch.as_deref().unwrap_or("detached")
    ));
    if w.merged {
        line.push("  ");
        line.mark("merged", Role::Pass);
    }
    line.push("  ");
    match &w.session {
        None => line.mark("free", Role::Muted),
        Some(s) if s.alive => {
            line.push(&format!("session {}", s.id));
            if let Some((since, reason)) = &s.waiting {
                line.push("  ");
                line.mark(
                    &format!("waiting since {}: {reason}", clock(*since)),
                    Role::Warn,
                );
            }
        }
        Some(s) => {
            line.push(&format!("session {} ", s.id));
            line.mark(if s.asleep { "asleep" } else { "ended" }, Role::Muted);
        }
    }
    line
}

/// The worktrees panel of `read` (STU-7), with the cells of each worktree row so the screen fits them to its width
/// (SUS-9): its path, no priority nor state, then its branch and what follows it, under the path when they do not fit.
fn worktrees_panel(read: &Result<Vec<Worktree>, String>) -> Panel {
    let mut p = panel("Worktrees", read, |ws| ws.iter().map(worktree).collect());
    if let Ok(ws) = read {
        p.cells = ws
            .iter()
            .zip(&p.lines)
            .enumerate()
            .map(|(line, (w, text))| {
                let path = w.path.len();
                let rest = (path + 2).min(text.len());
                Cells {
                    line,
                    ranges: [0..path, path..path, path..path, rest..text.len()],
                    hang: "  ".to_string(),
                }
            })
            .collect();
    }
    p
}

/// The panel of the last measure (STU-16): `measuring` on its first line while one runs (STU-17), the error of the
/// last one above it (STU-19).
fn measures(measure: &[String], running: bool, error: Option<&str>) -> Panel {
    let mut lines: Vec<Styled> = error
        .map(|e| Styled::all(e, Role::Fail))
        .into_iter()
        .collect();
    let rest = measure.iter().map(|l| Styled::plain(l.as_str()));
    if running {
        // the time of the last measure, when there is one
        match measure.first().filter(|l| l.starts_with("measured ")) {
            Some(first) => {
                let mut line = Styled::default();
                line.mark("measuring…", Role::Info);
                line.push(&format!("  last {first}"));
                lines.push(line);
                lines.extend(rest.skip(1));
            }
            None => lines.push(Styled::all("measuring…", Role::Info)),
        }
    } else {
        lines.extend(rest);
    }
    Panel::of("Measures", lines, error.is_some())
}

/// The panels of `state`, in the order of the screen, with each row of the queue the selection rests on and its line
/// (STU-14).
pub fn panels(state: &State) -> ([Panel; 3], Vec<(Row, usize)>) {
    let worktrees = state.worktrees.as_deref().ok();
    let (queue, rows) = queue(&state.milestones, &state.queue, worktrees);
    let panels = [
        queue,
        Panel {
            corner: Some(state.limits.clone()).filter(|l| !l.is_empty()),
            ..worktrees_panel(&state.worktrees)
        },
        measures(
            &state.measure,
            state.measuring,
            state.measure_error.as_deref(),
        ),
    ];
    (panels, rows)
}

#[cfg(test)]
mod tests;
