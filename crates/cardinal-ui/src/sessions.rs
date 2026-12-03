//! How the UI runs its sessions: opens one on a first message, tells whether one runs, ends those of an issue. The
//! launchers and the end go through [`Sessions`] and know none of its means: zellij tabs (`sessions/tabs.rs`, SUA-10,
//! SUE-4), or the background sessions of Claude Code (`sessions/background.rs`, SUB), as the setting of
//! `sessions/mode.rs` says.

mod background;
mod mode;
mod tabs;

use std::path::Path;
use std::sync::OnceLock;

use crate::source::Session;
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

/// `e` after what the steps of the end did, so the user knows what is left (SUE-4).
pub fn failed(done: &[String], e: String) -> String {
    if done.is_empty() {
        e
    } else {
        format!("{}; {e}", done.join("; "))
    }
}
