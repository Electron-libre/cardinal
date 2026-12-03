//! The terminal handed to `claude attach` (SUB-3, SUB-4, SUB-11, ADR 0034): `Enter` on an issue a claim takes or on a
//! worktree, and `s` on an issue whose session is asleep, reopen the background session of that worktree.

use std::path::Path;

use crate::keys::{Action, Focus, Selection};
use crate::screen::View;
use crate::sessions;
use crate::source::{Queue, Taken};

/// Why `Enter` attaches to nothing outside the background mode (SUB-11).
const NOT_THE_MODE: &str =
    "Enter attaches to a background session: set ui_sessions to \"background\"";

/// Why `Enter` attaches to nothing on a milestone or an issue no claim takes (SUB-11).
const NOT_A_SESSION: &str = "Enter acts on a taken issue or a worktree";

/// What the keys attach to in a read.
#[derive(Default)]
pub struct Targets {
    /// Whether the mode is the background one.
    pub background: bool,
    /// For each row of the queue: the worktree of the claim of its issue, and whether its session is asleep.
    pub rows: Vec<Option<(String, bool)>>,
}

/// The targets of the rows `stems` of `queue` (`None` on a milestone), in their order.
pub fn of(queue: Option<&Queue>, rows: &[crate::keys::Row]) -> Targets {
    let issues = queue.map_or(&[][..], |q| &q.issues[..]);
    let target = |row: &crate::keys::Row| {
        let crate::keys::Row::Issue(stem) = row else {
            return None;
        };
        let issue = issues.iter().find(|i| &i.stem == stem)?;
        match issue.taken.as_ref()? {
            Taken::Claim { worktree, .. } => Some((worktree.clone(), issue.asleep)),
            Taken::Branch { .. } => None,
        }
    };
    Targets {
        background: sessions::background(),
        rows: rows.iter().map(target).collect(),
    }
}

/// The worktree whose session `action` attaches to with `sel` selected in `v`, a task running when `busy`: `None` for
/// another key, or `s` on an issue whose session is not asleep; why `Enter` attaches to none (SUB-4, SUB-11).
pub(crate) fn worktree(
    action: &Action,
    sel: Selection,
    v: Option<&View>,
    busy: bool,
) -> Option<Result<String, String>> {
    let v = v?;
    let row = v.attach.rows.get(sel.row).and_then(Option::as_ref);
    match (action, sel.focus) {
        (Action::Start, Focus::Queue) if v.attach.background && !busy => row
            .filter(|(_, asleep)| *asleep)
            .map(|(path, _)| Ok(path.clone())),
        (Action::Attach, _) if !v.attach.background => Some(Err(NOT_THE_MODE.to_string())),
        (Action::Attach, Focus::Queue) => Some(
            row.map(|(path, _)| path.clone())
                .ok_or_else(|| NOT_A_SESSION.to_string()),
        ),
        (Action::Attach, Focus::Worktrees) => {
            v.worktrees.get(sel.worktree).map(|w| Ok(w.0.clone()))
        }
        _ => None,
    }
}

/// The command that attaches to the background session of the worktree `path`, listed now; why there is none (SUB-11).
pub(crate) fn command(path: &str) -> Result<Vec<String>, String> {
    let dir = Path::new(path);
    let locked = crate::source::session(dir).map(|s| s.id);
    sessions::attach(dir, locked.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::tests::view;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn at(focus: Focus, row: usize, worktree: usize) -> Selection {
        Selection {
            focus,
            row,
            worktree,
        }
    }

    /// The issues `a` claimed by a session asleep, `b` claimed by another and `c` free, in the background mode.
    fn read() -> View {
        let mut v = view(&["a", "b", "c"], &[("/main", None), ("/ws", Some("ws"))]);
        v.attach = Targets {
            background: true,
            rows: vec![
                Some(("/a".to_string(), true)),
                Some(("/b".to_string(), false)),
                None,
            ],
        };
        v
    }

    // spec: SUB-3, SUB-11 (internal: the keys of a screen that needs a real terminal)
    #[test]
    fn enter_attaches_on_a_claimed_issue_or_a_worktree() {
        let enter = crate::keys::action(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let v = read();
        let on = |sel, busy| worktree(&enter, sel, Some(&v), busy);
        for busy in [false, true] {
            assert_eq!(on(at(Focus::Queue, 0, 0), busy), Some(Ok("/a".into())));
            assert_eq!(on(at(Focus::Queue, 1, 0), busy), Some(Ok("/b".into())));
            assert_eq!(
                on(at(Focus::Queue, 2, 0), busy),
                Some(Err(NOT_A_SESSION.into()))
            );
            assert_eq!(on(at(Focus::Worktrees, 2, 1), busy), Some(Ok("/ws".into())));
        }
        let mut zellij = read();
        zellij.attach.background = false;
        assert_eq!(
            worktree(&enter, at(Focus::Queue, 0, 0), Some(&zellij), false),
            Some(Err(NOT_THE_MODE.into()))
        );
    }

    // spec: SUB-4, SUB-H3, SUB-12 (internal: the keys of a screen that needs a real terminal)
    #[test]
    fn s_attaches_to_a_session_asleep_only_in_the_background_mode() {
        let v = read();
        let on = |row, busy| worktree(&Action::Start, at(Focus::Queue, row, 0), Some(&v), busy);
        assert_eq!(on(0, false), Some(Ok("/a".into())));
        assert_eq!(on(0, true), None, "nothing while a task runs (SUA-6)");
        assert_eq!(on(1, false), None);
        assert_eq!(on(2, false), None);
        let mut zellij = read();
        zellij.attach.background = false;
        assert_eq!(
            worktree(&Action::Start, at(Focus::Queue, 0, 0), Some(&zellij), false),
            None
        );
    }
}
