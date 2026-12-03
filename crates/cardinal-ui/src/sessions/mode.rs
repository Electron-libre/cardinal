//! The personal setting that chooses how the UI runs its sessions (SUB-6, SUB-7): `ui_sessions` of
//! `.claude/cardinal.local.toml` of the main worktree, since the copy `worktree open` makes of it would outlive a
//! change (ADR 0039).

use std::path::Path;

/// The personal file of the project, relative to its main worktree (ADR 0018).
const FILE: &str = ".claude/cardinal.local.toml";

/// How the UI runs its sessions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Zellij,
    Background,
}

/// The mode of the project at `root`: zellij when nothing sets it, else the line of SUB-7.
pub fn read(root: &Path) -> Result<Mode, String> {
    // a bare repository has no main worktree: its root stands for it
    let main = crate::source::main_worktree(root).map_or_else(|_| root.to_path_buf(), |(m, _)| m);
    let text = match std::fs::read_to_string(main.join(FILE)) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Mode::default()),
        Err(e) => return Err(format!("{FILE}: {e}")),
    };
    let config: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| format!("{FILE}: {}", e.message()))?;
    let project = match config.get("project") {
        None => return Ok(Mode::default()),
        Some(toml::Value::Table(project)) => project,
        Some(_) => return Err(format!("{FILE}: project: not a table")),
    };
    match project.get("ui_sessions") {
        None => Ok(Mode::default()),
        Some(toml::Value::String(s)) if s == "zellij" => Ok(Mode::Zellij),
        Some(toml::Value::String(s)) if s == "background" => Ok(Mode::Background),
        Some(other) => Err(format!(
            "{FILE}: ui_sessions: {other}, not \"zellij\" nor \"background\""
        )),
    }
}
