//! A skill session in a zellij tab, or a background session (SUB-1), of the main worktree (SUA-4, SUA-12, SUA-16, SUA-18, SUA-23, SUA-25): an interactive `claude`
//! whose first message names the skill, in a tab of its own, never opened twice while its pane still runs, nor from
//! a detached, dirty or locked main worktree, nor in one without the skill.

use std::path::Path;

use crate::sessions;
use crate::source;

/// A skill session the UI starts, with the lines of its refusals.
pub struct Skill<'a> {
    /// The action the UI names it by, in the line of SUA-11 outside zellij.
    pub action: &'a str,
    /// The skill whose `SKILL.md` the main worktree must hold.
    pub name: &'a str,
    /// The name of its tab.
    pub tab: &'a str,
    /// The first message of its session.
    pub message: &'a str,
    /// Why nothing starts when the main worktree lacks the skill.
    pub missing: &'a str,
    /// Why nothing starts next to its tab still running.
    pub busy: &'a str,
}

/// Starts the session `skill` in a tab of the main worktree of the repository of `root`, once `ready` accepts that
/// main worktree: the path it runs in, or why nothing started (SUA-11, SUA-17, SUA-20, SUA-24). The guards run in
/// this order: a session can start here (zellij, or the background mode), the main worktree free, `ready`, the skill, its tab not running.
pub fn start(
    root: &Path,
    skill: &Skill,
    ready: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<String, String> {
    sessions::current().available(skill.action)?;
    let (main, _) = source::free_main_worktree(root)?;
    ready(&main)?;
    let file = format!(".claude/skills/{}/SKILL.md", skill.name);
    if !main.join(file).is_file() {
        return Err(skill.missing.to_string());
    }
    if sessions::current().running(&main, &main, skill.tab, skill.message)? {
        return Err(sessions::current().busy(skill.tab, skill.busy));
    }
    let cwd = main.display().to_string();
    sessions::current().open(&main, &cwd, skill.tab, skill.message)?;
    Ok(cwd)
}
