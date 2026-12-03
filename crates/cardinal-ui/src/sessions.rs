//! How the UI runs its sessions: opens one on a first message, tells whether one runs, ends those of an issue. The
//! launchers and the end go through [`Sessions`] and know none of its means; zellij tabs (`sessions/tabs.rs`) are its
//! first (SUA-10, SUE-4).

mod tabs;

use std::path::Path;

use crate::source::Session;

/// A way to run the sessions of the UI.
pub trait Sessions {
    /// Whether it can start a session here; why the action `action` starts nothing otherwise.
    fn available(&self, action: &str) -> Result<(), String>;

    /// Whether a session `name` still runs `claude <message>`; `false` when they cannot be listed. Run in `dir`.
    fn running(&self, dir: &Path, name: &str, message: &str) -> bool;

    /// Opens in the directory `cwd` a session `name` running `claude <message>`, called from `dir`; why it did not.
    fn open(&self, dir: &Path, cwd: &str, name: &str, message: &str) -> Result<(), String>;

    /// Ends the sessions the UI opened for the issue `stem`, called from `dir`: what was ended, and whether `session`,
    /// the one of the worktree, needs no signal; the step that failed after those before it.
    fn end(
        &self,
        dir: &Path,
        stem: &str,
        session: Option<&Session>,
    ) -> Result<(Vec<String>, bool), String>;

    /// The names of the tabs the queue marks (STU-10).
    fn tabs(&self, dir: &Path) -> Vec<String>;
}

/// The way the UI runs its sessions.
pub fn current() -> &'static dyn Sessions {
    &tabs::Tabs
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
