//! The keys of the screen of `cardinal-ui` (STU-2): the action of each key, the selection in the queue or the
//! worktrees it moves (STU-14, SUE-1), and the task a key runs on what is selected, one at a time (SUA-1, SUM-1,
//! SUA-4 to SUA-6, SUA-16, SUE-1, SUE-2).

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::screen::View;
use crate::status::Status;

/// The panel the selection is in (SUE-1).
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub(crate) enum Focus {
    #[default]
    Queue,
    Worktrees,
}

/// A row of the queue the selection rests on (STU-14): an issue by its stem, or the heading of a milestone that
/// `roadmap` lists by its name.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Issue(String),
    Milestone(String),
}

/// Why `s` and `f` act on nothing with the selection on a milestone (STU-14).
const ON_A_MILESTONE: &str = "s and f act on an issue: select one";

/// Why `w` or `u` runs nothing off an issue of the queue (SUR-1, SUO-1).
fn an_issue(action: &Action) -> String {
    let key = if *action == Action::OpenPr { 'u' } else { 'w' };
    format!("{key} acts on an issue of the queue: select one")
}

/// Why `c` acts on nothing with the selection on an issue or a worktree (SUA-19).
const NOT_A_MILESTONE: &str = "c acts on a milestone: select its heading";

/// Why `n` moves nothing when `next-issue` offers no issue, or one no row of the queue holds (STU-36).
pub(crate) const NO_NEXT: &str = "n: no issue is ready to start";

/// The selected row of the queue and line of the worktrees, and the panel the keys move it in (SUA-1, SUE-1); the
/// screen starts on the issue `next-issue` offers, else the first issue of the queue ([`Selection::start`]).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Selection {
    pub(crate) focus: Focus,
    pub(crate) row: usize,
    pub(crate) worktree: usize,
}

impl Selection {
    /// Moves the selection on `action` in the view `v`: `Tab` to the other panel, the arrows within it.
    pub(crate) fn apply(&mut self, action: &Action, v: &View) {
        match (action, self.focus) {
            (Action::Switch, Focus::Queue) => self.focus = Focus::Worktrees,
            (Action::Switch, Focus::Worktrees) => self.focus = Focus::Queue,
            (_, Focus::Queue) => self.row = select(self.row, v.rows.len(), action),
            (_, Focus::Worktrees) => {
                self.worktree = select(self.worktree, v.worktrees.len(), action);
            }
        }
    }

    /// Keeps the selection on the same issue and the same worktree path from the read `before` to the read `after`
    /// (STU-14, SUE-1); after a read with no row, it starts as on the first read.
    pub(crate) fn reread(&mut self, before: &View, after: &View) {
        if before.rows.is_empty() {
            self.start(after);
        } else {
            self.row = reselect(&before.rows, self.row, &after.rows);
        }
        let paths = |v: &View| v.worktrees.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
        self.worktree = reselect(&paths(before), self.worktree, &paths(after));
    }

    /// The panel and the line to highlight in `v`: none in an empty or failed panel.
    pub(crate) fn line(&self, v: &View) -> Option<(usize, usize)> {
        match self.focus {
            Focus::Queue => v.row_lines.get(self.row).map(|line| (0, *line)),
            Focus::Worktrees => (!v.worktrees.is_empty()).then_some((1, self.worktree)),
        }
    }

    /// The row the screen starts on in the first read `v`: the issue `next-issue` offers, else its first issue, else
    /// its first row (STU-14).
    pub(crate) fn start(&mut self, v: &View) {
        self.row = v
            .next_row()
            .or_else(|| v.rows.iter().position(|r| matches!(r, Row::Issue(_))))
            .unwrap_or(0);
    }

    /// Moves the selection to the issue `next-issue` offers in `v`, the focus to the queue; why not when it offers
    /// none, nothing moved (STU-36).
    pub(crate) fn select_next(&mut self, v: &View) -> Result<(), &'static str> {
        let row = v.next_row().ok_or(NO_NEXT)?;
        self.focus = Focus::Queue;
        self.row = row;
        Ok(())
    }
}

impl View {
    /// The stem of the issue on the row `row` of the queue, `None` on a milestone or past its end.
    pub(crate) fn stem(&self, row: usize) -> Option<&str> {
        match self.rows.get(row) {
            Some(Row::Issue(stem)) => Some(stem),
            _ => None,
        }
    }

    /// The row of the queue of the issue `next-issue` offers, `None` when it offers none (STU-36).
    pub(crate) fn next_row(&self) -> Option<usize> {
        let next = self.next.as_deref()?;
        self.rows
            .iter()
            .position(|r| matches!(r, Row::Issue(stem) if stem == next))
    }
}

/// What a key does in the screen (STU-2).
#[derive(Debug, PartialEq, Clone)]
pub enum Action {
    Quit,
    Refresh,
    Up,
    Down,
    Switch,
    /// `n`: selects the issue `next-issue` offers (STU-36).
    Next,
    Start,
    Merge,
    /// `w`: starts the review of the open pull request of the selected issue (SUR-1).
    Review,
    /// `u`: pushes the branch of the selected issue and opens its pull request (SUO-1).
    OpenPr,
    End,
    EndMerged,
    Release,
    /// `p`: starts the review of the priorities (SUA-16).
    Prioritize,
    /// `a`: starts the audit of the code (SUA-23).
    Audit,
    /// `c`: starts the cut of the selected milestone into issues (SUA-19).
    Cut,
    Measure,
    Charts,
    /// `t`: picks the next series of the band by issue of the charts (SUC-9).
    Series,
    /// `i`: folds or unfolds the summary of the selected issue (SUQ-6).
    Summary,
    /// `o`: reads the document of the selected row in the viewer (SUD-1).
    Open,
    /// `O`: edits the document of the selected row (SUD-2).
    Edit,
    /// `Enter`: attaches to the background session of the selected issue or worktree (SUB-3).
    Attach,
    /// `:`: opens the command palette on the panels (SUP-1).
    Palette,
    /// `Esc`: back to the panels from the charts and the measures (SUC-1), else quit (STU-2).
    Back,
    Nothing,
}

/// A task on the selected issue that changes the project, one at a time (SUA-6).
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Task {
    Start,
    Merge,
    Review,
    OpenPr,
    /// The rebase of a pull request in conflict, started by the screen alone (SUM-10).
    Rebase,
    End,
    EndMerged,
    Release,
    Prioritize,
    Audit,
    Cut,
}

/// The task `action` runs on the issue `stem`, with the status line shown while it runs.
pub(crate) fn task(action: &Action, stem: &str) -> Option<(Task, String)> {
    match action {
        Action::Start => Some((Task::Start, format!("starting {stem}…"))),
        Action::Merge => Some((Task::Merge, format!("merging {stem}…"))),
        Action::Review => Some((Task::Review, format!("starting the review of {stem}…"))),
        Action::OpenPr => Some((Task::OpenPr, format!("opening the pull request of {stem}…"))),
        Action::End => Some((Task::End, format!("ending {stem}…"))),
        Action::EndMerged => Some((Task::EndMerged, "ending the merged worktrees…".to_string())),
        Action::Release => Some((Task::Release, "starting the release…".to_string())),
        Action::Prioritize => Some((
            Task::Prioritize,
            "starting the review of the priorities…".to_string(),
        )),
        Action::Audit => Some((Task::Audit, "starting the audit of the code…".to_string())),
        Action::Cut => Some((Task::Cut, format!("starting the cut of {stem}…"))),
        _ => None,
    }
}

/// The task `action` runs on what `sel` selects in `v` (`None` before the first read): the task, the status line
/// while it runs and the stem; `None` for another key, an empty panel or no read yet; why it runs none when the key
/// belongs to the other panel or the worktree is detached (SUA-1, SUM-1, SUE-1). The release covers every
/// milestone awaiting it, the review of the priorities every open issue, the audit the whole repository, the end of the merged worktrees every one
/// of them: they need no selection nor read (SUA-4, SUA-16, SUA-23, SUE-2).
pub(crate) fn job(
    action: &Action,
    sel: Selection,
    v: Option<&View>,
) -> Result<Option<(Task, String, String)>, String> {
    if matches!(
        action,
        Action::Release | Action::Prioritize | Action::Audit | Action::EndMerged
    ) {
        return Ok(task(action, "").map(|(t, shown)| (t, shown, String::new())));
    }
    let Some(v) = v else { return Ok(None) };
    let stem = match (action, sel.focus) {
        (Action::Start | Action::Merge, Focus::Queue) => match v.rows.get(sel.row) {
            Some(Row::Milestone(_)) => return Err(ON_A_MILESTONE.to_string()),
            _ => v.stem(sel.row).map(str::to_string),
        },
        (Action::Start | Action::Merge, Focus::Worktrees) => {
            return Err("s and f act on the queue: Tab to it".to_string())
        }
        (Action::Review | Action::OpenPr, Focus::Queue) => match v.rows.get(sel.row) {
            Some(Row::Milestone(_)) => return Err(an_issue(action)),
            _ => v.stem(sel.row).map(str::to_string),
        },
        (Action::Review | Action::OpenPr, Focus::Worktrees) => return Err(an_issue(action)),
        (Action::End, Focus::Worktrees) => match v.worktrees.get(sel.worktree) {
            Some((path, None)) => return Err(format!("{path}: detached, no issue to end")),
            Some((_, Some(branch))) => Some(branch.clone()),
            None => None,
        },
        (Action::End, Focus::Queue) => {
            return Err("e acts on a worktree: Tab to the worktrees".to_string())
        }
        (Action::Cut, Focus::Queue) => match v.rows.get(sel.row) {
            Some(Row::Milestone(name)) => Some(name.clone()),
            Some(Row::Issue(_)) => return Err(NOT_A_MILESTONE.to_string()),
            None => None,
        },
        (Action::Cut, Focus::Worktrees) => return Err(NOT_A_MILESTONE.to_string()),
        _ => return Ok(None),
    };
    Ok(stem.and_then(|s| task(action, &s).map(|(t, shown)| (t, shown, s))))
}

/// The action of the key `key`.
pub fn action(key: &KeyEvent) -> Action {
    if key.kind != KeyEventKind::Press {
        return Action::Nothing;
    }
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,
        KeyCode::Char('q') => Action::Quit,
        KeyCode::Esc => Action::Back,
        KeyCode::Char('r') => Action::Refresh,
        KeyCode::Up | KeyCode::Char('k') => Action::Up,
        KeyCode::Down | KeyCode::Char('j') => Action::Down,
        KeyCode::Tab => Action::Switch,
        KeyCode::Char('n') => Action::Next,
        KeyCode::Char('s') => Action::Start,
        KeyCode::Char('f') => Action::Merge,
        KeyCode::Char('w') => Action::Review,
        KeyCode::Char('u') => Action::OpenPr,
        KeyCode::Char('e') => Action::End,
        KeyCode::Char('E') => Action::EndMerged,
        KeyCode::Char('v') => Action::Release,
        KeyCode::Char('p') => Action::Prioritize,
        KeyCode::Char('a') => Action::Audit,
        KeyCode::Char('c') => Action::Cut,
        KeyCode::Char('m') => Action::Measure,
        KeyCode::Char('g') => Action::Charts,
        KeyCode::Char('t') => Action::Series,
        KeyCode::Char('i') => Action::Summary,
        KeyCode::Char('o') => Action::Open,
        KeyCode::Char('O') => Action::Edit,
        KeyCode::Enter => Action::Attach,
        KeyCode::Char(':') => Action::Palette,
        _ => Action::Nothing,
    }
}

/// The screen `cardinal-ui` shows (SUC-1): its panels, the charts of the measures, or the table of the measures.
#[derive(Debug, PartialEq, Clone, Copy)]
pub(crate) enum Screen {
    Panels,
    Charts,
    Measures,
}

/// The screen shown after `action` on `shown`, and what it then does (SUC-1): `g` goes from the panels to the charts,
/// to the measures and back to the panels; on the charts and the measures `Esc` goes back to the panels and only the
/// keys of the reads and of the measures act, and `t` on the charts, so the selection and the tasks wait; on the
/// panels `Esc` quits and `m` and `t` do nothing.
pub(crate) fn screen_key(shown: Screen, action: Action) -> (Screen, Action) {
    match (shown, action) {
        (Screen::Panels, Action::Charts) => (Screen::Charts, Action::Nothing),
        (Screen::Charts, Action::Charts) => (Screen::Measures, Action::Nothing),
        (Screen::Charts, Action::Series) => (Screen::Charts, Action::Series),
        (Screen::Panels, Action::Back) => (Screen::Panels, Action::Quit),
        // back to the panels from the last screen of `g` or on `Esc`; no measure from the panels
        (Screen::Measures, Action::Charts)
        | (Screen::Panels, Action::Measure | Action::Series)
        | (_, Action::Back) => (Screen::Panels, Action::Nothing),
        (s, a @ (Action::Quit | Action::Refresh | Action::Measure)) => (s, a),
        (Screen::Panels, a) => (Screen::Panels, a),
        (s, _) => (s, Action::Nothing),
    }
}

/// The selection in the rows `after` of a new read, given the one `selected` in the rows `before`: the row of the
/// same issue or milestone, else the same rank kept in the queue (STU-14, SUE-1).
pub(crate) fn reselect<T: PartialEq>(before: &[T], selected: usize, after: &[T]) -> usize {
    before
        .get(selected)
        .and_then(|row| after.iter().position(|r| r == row))
        .unwrap_or_else(|| select(selected, after.len(), &Action::Nothing))
}

/// Whether the screen quits now on `action`, and whether it quits once the task running (`busy`) ends (SUA-6).
pub(crate) fn quits(action: &Action, busy: bool, quitting: bool) -> (bool, bool) {
    match action {
        Action::Quit if busy => (false, true),
        Action::Quit => (true, quitting),
        _ => (false, quitting),
    }
}

/// What the end of a task gives (SUA-6).
#[derive(Debug, PartialEq)]
pub(crate) enum Ended {
    /// The status line it shows: its line, in the role of its result (SUS-2).
    Show(Status),
    /// The user quit during the task: the screen quits, and this line is printed once the terminal is given back.
    Quit(String),
}

/// The end of a task with `result`, the user having quit during it or not (SUA-6).
pub(crate) fn ended(result: Result<String, String>, quitting: bool) -> Ended {
    if quitting {
        Ended::Quit(result.unwrap_or_else(|e| e))
    } else {
        Ended::Show(Status::of(result))
    }
}

/// The selection after `action` in a queue of `len` issues, kept in it (SUA-1).
pub(crate) fn select(selected: usize, len: usize, action: &Action) -> usize {
    let moved = match action {
        Action::Up => selected.saturating_sub(1),
        Action::Down => selected.saturating_add(1),
        _ => selected,
    };
    moved.min(len.saturating_sub(1))
}

#[cfg(test)]
pub(crate) mod tests;
