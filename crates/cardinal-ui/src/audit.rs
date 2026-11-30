//! The start of an audit of the code (SUA-23, SUA-24, SUA-25): in a zellij session, a zellij tab `audit` opens in the
//! main worktree, running an interactive `claude` whose first message is `/audit-code`, so `skill:audit-code` keeps
//! the audit, its proposal, its stop and the issues it writes. Nothing opens from a detached, dirty or locked main
//! worktree, in one without the skill, nor next to an audit tab still running.

use std::path::Path;

use crate::skill_tab::{self, Skill};

/// The audit of the code (SUA-23, SUA-24, SUA-25).
const SKILL: Skill = Skill {
    action: "audit",
    name: "audit-code",
    tab: "audit",
    message: "/audit-code",
    missing: "the skill audit-code is missing: run cardinal sync",
    busy: "an audit tab is already open",
};

/// Starts the audit of the code of the project at `root`: what was started, or why nothing was.
pub fn start(root: &Path) -> Result<String, String> {
    let cwd = skill_tab::start(root, &SKILL, |_| Ok(()))?;
    Ok(format!("started the audit of the code in {cwd}"))
}
