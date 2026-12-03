//! The terminal handed to `claude attach` (SUB-3, SUB-4, SUB-11, ADR 0034): `Enter` on an issue a claim takes or on a
//! worktree, and `s` on an issue whose session is asleep, reopen the background session of that worktree.

use std::path::Path;

use crate::keys::{Action, Focus, Row, Selection};
use crate::screen::View;
use crate::sessions;
use crate::source::{Queue, Taken};

/// Why `Enter` attaches to nothing outside the background mode (SUB-11).
const NOT_THE_MODE: &str =
    "Enter attaches to a background session: set ui_sessions to \"background\"";

/// Why `Enter` attaches to nothing on a milestone or an issue no claim takes (SUB-11).
const NOT_A_SESSION: &str = "Enter acts on a taken issue or a worktree";

/// A claim of the queue: its worktree, and the id of its background session when it is asleep.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    worktree: String,
    asleep: Option<String>,
}

/// What the keys attach to in a read.
#[derive(Default)]
pub struct Targets {
    /// Whether the mode is the background one.
    pub background: bool,
    /// For each row of the queue: the claim of its issue.
    pub rows: Vec<Option<Claim>>,
}

/// What a key attaches to.
#[derive(Debug, PartialEq)]
pub(crate) enum Target {
    /// `Enter`: the session of a worktree (SUB-11).
    Worktree(String),
    /// `s`: the session `id` of the issue `stem`, asleep in `worktree` (SUB-4).
    Asleep {
        stem: String,
        worktree: String,
        id: String,
    },
}

/// The targets of the rows `rows` of `queue`, in their order.
pub fn of(queue: Option<&Queue>, rows: &[Row]) -> Targets {
    let issues = queue.map_or(&[][..], |q| &q.issues[..]);
    let target = |row: &Row| {
        let Row::Issue(stem) = row else {
            return None;
        };
        let issue = issues.iter().find(|i| &i.stem == stem)?;
        match issue.taken.as_ref()? {
            Taken::Claim { worktree, .. } => Some(Claim {
                worktree: worktree.clone(),
                asleep: issue.asleep.clone(),
            }),
            Taken::Branch { .. } => None,
        }
    };
    Targets {
        background: sessions::background(),
        rows: rows.iter().map(target).collect(),
    }
}

/// What `action` attaches to with `sel` selected in `v`, a task running when `busy`: `None` for another key, or `s` on
/// an issue whose session is not asleep; why `Enter` attaches to nothing (SUB-4, SUB-11).
pub(crate) fn target(
    action: &Action,
    sel: Selection,
    v: Option<&View>,
    busy: bool,
) -> Option<Result<Target, String>> {
    let v = v?;
    let claim = v.attach.rows.get(sel.row).and_then(Option::as_ref);
    match (action, sel.focus) {
        (Action::Start, Focus::Queue) if v.attach.background && !busy => {
            let claim = claim?;
            Some(Ok(Target::Asleep {
                stem: v.stem(sel.row)?.to_string(),
                worktree: claim.worktree.clone(),
                id: claim.asleep.clone()?,
            }))
        }
        (Action::Attach, _) if !v.attach.background => Some(Err(NOT_THE_MODE.to_string())),
        (Action::Attach, Focus::Queue) => Some(
            claim
                .map(|c| Target::Worktree(c.worktree.clone()))
                .ok_or_else(|| NOT_A_SESSION.to_string()),
        ),
        (Action::Attach, Focus::Worktrees) => v
            .worktrees
            .get(sel.worktree)
            .map(|w| Ok(Target::Worktree(w.0.clone()))),
        _ => None,
    }
}

/// The command that attaches to `target`, its session listed now for `Enter`; why there is none (SUB-11), or, for `s`,
/// the session that works in the worktree meanwhile (SUA-5).
pub(crate) fn command(target: &Target) -> Result<Vec<String>, String> {
    match target {
        Target::Worktree(path) => {
            let dir = Path::new(path);
            let locked = crate::source::session(dir).map(|s| s.id);
            sessions::attach(dir, locked.as_deref())
        }
        Target::Asleep { stem, worktree, id } => {
            match crate::source::session(Path::new(worktree)).filter(|s| s.alive) {
                Some(s) => Err(format!("{stem}: session {} works in {worktree}", s.id)),
                None => Ok(sessions::attach_to(id)),
            }
        }
    }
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

    fn claim(worktree: &str, asleep: Option<&str>) -> Claim {
        Claim {
            worktree: worktree.to_string(),
            asleep: asleep.map(str::to_string),
        }
    }

    fn worktree(path: &str) -> Target {
        Target::Worktree(path.to_string())
    }

    fn asleep() -> Target {
        Target::Asleep {
            stem: "a".to_string(),
            worktree: "/a".to_string(),
            id: "x".to_string(),
        }
    }

    /// The issues `a` claimed by a session asleep, `b` claimed by another and `c` free, in the background mode.
    fn read() -> View {
        let mut v = view(&["a", "b", "c"], &[("/main", None), ("/ws", Some("ws"))]);
        v.attach = Targets {
            background: true,
            rows: vec![Some(claim("/a", Some("x"))), Some(claim("/b", None)), None],
        };
        v
    }

    // spec: SUB-3, SUB-11 (internal: the keys of a screen that needs a real terminal)
    #[test]
    fn enter_attaches_on_a_claimed_issue_or_a_worktree() {
        let enter = crate::keys::action(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let v = read();
        let on = |sel, busy| target(&enter, sel, Some(&v), busy);
        for busy in [false, true] {
            assert_eq!(on(at(Focus::Queue, 0, 0), busy), Some(Ok(worktree("/a"))));
            assert_eq!(on(at(Focus::Queue, 1, 0), busy), Some(Ok(worktree("/b"))));
            assert_eq!(
                on(at(Focus::Queue, 2, 0), busy),
                Some(Err(NOT_A_SESSION.into()))
            );
            assert_eq!(
                on(at(Focus::Worktrees, 2, 1), busy),
                Some(Ok(worktree("/ws")))
            );
        }
        let mut zellij = read();
        zellij.attach.background = false;
        assert_eq!(
            target(&enter, at(Focus::Queue, 0, 0), Some(&zellij), false),
            Some(Err(NOT_THE_MODE.into()))
        );
    }

    // spec: SUB-4, SUB-H3, SUB-12 (internal: the keys of a screen that needs a real terminal)
    #[test]
    fn s_attaches_to_a_session_asleep_only_in_the_background_mode() {
        let v = read();
        let on = |row, busy| target(&Action::Start, at(Focus::Queue, row, 0), Some(&v), busy);
        assert_eq!(on(0, false), Some(Ok(asleep())));
        assert_eq!(on(0, true), None, "nothing while a task runs (SUA-6)");
        assert_eq!(on(1, false), None);
        assert_eq!(on(2, false), None);
        let mut zellij = read();
        zellij.attach.background = false;
        assert_eq!(
            target(&Action::Start, at(Focus::Queue, 0, 0), Some(&zellij), false),
            None
        );
    }

    // spec: SUB-4 (internal: the keys of a screen that needs a real terminal)
    #[test]
    fn s_attaches_to_the_session_asleep_itself_unless_another_works_in_its_worktree() {
        let dir = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| crate::source::git(dir.path(), args).unwrap();
        git(&["init", "-q", "."]);
        let target = Target::Asleep {
            stem: "a".to_string(),
            worktree: dir.path().display().to_string(),
            id: "x".to_string(),
        };
        assert_eq!(command(&target).unwrap()[1..], ["attach", "x"]);
        std::fs::write(
            dir.path().join(".git/cardinal-session"),
            format!("session s1\npid {}\n", std::process::id()),
        )
        .unwrap();
        let why = command(&target).unwrap_err();
        assert!(why.starts_with("a: session s1 works in "), "{why}");
    }
}
