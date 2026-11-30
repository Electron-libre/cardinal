//! A skill session in a zellij tab of the main worktree (SUA-4, SUA-12, SUA-16, SUA-18, SUA-23, SUA-25): an interactive `claude`
//! whose first message names the skill, in a tab of its own, never opened twice while its pane still runs, nor from
//! a detached, dirty or locked main worktree, nor in one without the skill.

use std::path::Path;

use serde_json::Value;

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
/// this order: zellij, the main worktree free, `ready`, the skill, its tab not running.
pub fn start(
    root: &Path,
    skill: &Skill,
    ready: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<String, String> {
    if !source::in_zellij() {
        return Err(source::needs_zellij(skill.action));
    }
    let (main, _) = source::free_main_worktree(root)?;
    ready(&main)?;
    let file = format!(".claude/skills/{}/SKILL.md", skill.name);
    if !main.join(file).is_file() {
        return Err(skill.missing.to_string());
    }
    if running(&main, skill.tab, skill.message) {
        return Err(skill.busy.to_string());
    }
    open(&main, skill.tab, skill.message)
}

/// Whether a tab `tab` holds a terminal pane still running `claude <message>`; `false` when the panes cannot be
/// listed (SUA-11, SUA-17, SUR-2).
pub fn running(dir: &Path, tab: &str, message: &str) -> bool {
    let args = ["action", "list-panes", "--json", "--all"];
    let Ok((out, _, 0)) = crate::zellij::run("zellij action list-panes", &args, dir) else {
        return false;
    };
    let command = format!("claude {message}");
    let panes = serde_json::from_str::<Value>(out.trim()).unwrap_or_default();
    source::array(&panes).iter().any(|p| {
        p["is_plugin"] == false
            && p["tab_name"] == tab
            && p["terminal_command"] == command.as_str()
            && p["exited"] != true
    })
}

/// Opens in `dir` a zellij tab `tab` running `claude <message>`: the path it runs in, or the failure of SUA-11.
pub fn open(dir: &Path, tab: &str, message: &str) -> Result<String, String> {
    let cwd = dir.display().to_string();
    let name = "zellij action new-tab";
    let args = [
        "action", "new-tab", "--cwd", &cwd, "--name", tab, "--", "claude", message,
    ];
    let (_, err, code) = crate::zellij::run(name, &args, dir)?;
    if code != 0 {
        return Err(source::failure(name, code, &err));
    }
    Ok(cwd)
}
