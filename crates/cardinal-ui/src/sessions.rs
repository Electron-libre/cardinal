//! How the UI runs its sessions: opens one on a first message, tells whether one runs, ends those of an issue. The
//! launchers and the end go through [`Sessions`] and know none of its means: zellij tabs (`sessions/tabs.rs`, SUA-10,
//! SUE-4), or the background sessions of Claude Code (`sessions/background.rs`, SUB), as the setting of
//! `sessions/mode.rs` says.

mod background;
mod mode;
mod tabs;

use std::path::Path;
use std::sync::OnceLock;

use crate::source::{Queue, Session, Taken, Worktree};
use mode::Mode;

/// The mode read when the UI started (SUB-6).
static MODE: OnceLock<Mode> = OnceLock::new();

/// A way to run the sessions of the UI.
pub trait Sessions {
    /// Whether it can start a session here; why the action `action` starts nothing otherwise.
    fn available(&self, action: &str) -> Result<(), String>;

    /// Whether a session `name` of the directory `cwd` still runs `claude <message>`, called from `dir`; why it
    /// cannot tell, when that must stop the start.
    fn running(&self, dir: &Path, cwd: &Path, name: &str, message: &str) -> Result<bool, String>;

    /// Why nothing starts next to the session `name` still running, `tab` the line of its tab.
    fn busy(&self, name: &str, tab: &str) -> String;

    /// Opens in the directory `cwd` a session `name` running `claude <message>`, called from `dir`; why it did not.
    fn open(&self, dir: &Path, cwd: &str, name: &str, message: &str) -> Result<(), String>;

    /// Ends the sessions the UI opened for the issue `stem` in the worktree `cwd`, called from `dir`: what was ended, and whether `session`,
    /// the one of the worktree, needs no signal; the step that failed after those before it.
    fn end(
        &self,
        dir: &Path,
        cwd: &Path,
        stem: &str,
        session: Option<&Session>,
    ) -> Result<(Vec<String>, bool), String>;

    /// The names of the tabs the queue marks (STU-10).
    fn tabs(&self, dir: &Path) -> Vec<String>;
}

/// The way the UI runs its sessions.
pub fn current() -> &'static dyn Sessions {
    match MODE.get().copied().unwrap_or_default() {
        Mode::Zellij => &tabs::Tabs,
        Mode::Background => &background::Background,
    }
}

/// Reads the mode of the project at `root` for the life of the process; why it cannot (SUB-6, SUB-7).
pub fn init(root: &Path) -> Result<(), String> {
    let mode = mode::read(root)?;
    MODE.get_or_init(|| mode);
    Ok(())
}

/// Whether the UI can start a session here (SUA-15).
pub fn available() -> bool {
    current().available("").is_ok()
}

/// Whether the mode is the background one.
pub fn background() -> bool {
    MODE.get() == Some(&Mode::Background)
}

/// Marks, in the background mode, the claims of `queue` and the sessions of `worktrees` that ended and that Claude
/// Code can reopen; its sessions are listed only when one ended (SUB-4, SUB-9).
pub fn mark_asleep(dir: &Path, queue: Option<&mut Queue>, worktrees: Option<&mut [Worktree]>) {
    if !background() {
        return;
    }
    let issues = queue.map_or(&mut [][..], |q| &mut q.issues[..]);
    let claimed = |t: &Option<Taken>| match t {
        Some(Taken::Claim {
            state,
            worktree,
            alive: false,
            ..
        }) if state == "working" => Some(worktree.clone()),
        _ => None,
    };
    let mut claims: Vec<_> = issues
        .iter_mut()
        .filter_map(|i| claimed(&i.taken).map(|w| (w, i)))
        .collect();
    let mut locks: Vec<_> = worktrees
        .unwrap_or_default()
        .iter_mut()
        .filter_map(|w| {
            let path = Path::new(&w.path);
            let session = w.session.as_mut().filter(|s| !s.alive)?;
            Some((path, session))
        })
        .collect();
    if claims.is_empty() && locks.is_empty() {
        return;
    }
    let ended: Vec<&str> = claims
        .iter()
        .map(|(_, i)| i.stem.as_str())
        .chain(locks.iter().map(|(_, s)| s.id.as_str()))
        .collect();
    let Some(list) = background::recent(dir, &ended.join(" ")) else {
        return;
    };
    for (worktree, issue) in &mut claims {
        let path = Path::new(worktree.as_str());
        let locked = locks
            .iter()
            .find(|(p, _)| background::real(p) == background::real(path))
            .map(|(_, s)| s.id.as_str());
        issue.asleep = background::asleep(&list, &issue.stem, path, locked).map(|a| a.id.clone());
    }
    for (path, session) in &mut locks {
        session.asleep = background::sleeps(&list, &session.id, path);
    }
}

/// Refuses to resume the issue `stem` in `worktree` when its background session, of its name or the one the lock
/// names, is asleep there, listed from `dir`: `claude attach` reopens it (SUB-12), or, in the background mode, when
/// one of its name runs there (SUB-13). In the zellij mode a list that cannot be read refuses nothing.
pub fn refuse_asleep(dir: &Path, stem: &str, worktree: &Path) -> Result<(), String> {
    let list = match background::agents(dir) {
        Ok(list) => list,
        Err(e) if background() => return Err(e),
        Err(_) => return Ok(()),
    };
    if background() && background::runs(&list, stem, worktree) {
        let busy = current().busy(stem, "");
        return Err(format!("{stem}: {busy}"));
    }
    let locked = crate::source::session(worktree).map(|s| s.id);
    match background::asleep(&list, stem, worktree, locked.as_deref()) {
        Some(a) => Err(format!("{stem}: session asleep: claude attach {}", a.id)),
        None => Ok(()),
    }
}

/// The command that attaches to the background session of the worktree `path`, `locked` the session its lock names;
/// why there is none (SUB-11).
pub fn attach(path: &Path, locked: Option<&str>) -> Result<Vec<String>, String> {
    background::attach(path, locked)
}

/// The command that attaches to the background session `id` (SUB-4).
pub fn attach_to(id: &str) -> Vec<String> {
    background::attach_to(id)
}

/// `e` after what the steps of the end did, so the user knows what is left (SUE-4).
pub fn failed(done: &[String], e: String) -> String {
    if done.is_empty() {
        e
    } else {
        format!("{}; {e}", done.join("; "))
    }
}
