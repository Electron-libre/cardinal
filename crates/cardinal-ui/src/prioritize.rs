//! The start of a review of the priorities (SUA-16, SUA-17, SUA-18): in a zellij session, once the queue lists an
//! open issue, a zellij tab `prioritize` opens in the main worktree, running an interactive `claude` whose first
//! message is `/prioritize-issues`, so `skill:prioritize-issues` keeps the review, its proposal, its stop and its
//! commit; the UI writes no front matter. Nothing opens from a detached, dirty or locked main worktree, with no open
//! issue, in a project that turned the skill off, nor next to a prioritize tab still running.

use std::path::Path;

use crate::skill_tab::{self, Skill};
use crate::source;

/// The review of the priorities (SUA-16, SUA-17, SUA-18).
const SKILL: Skill = Skill {
    action: "prioritize",
    name: "prioritize-issues",
    tab: "prioritize",
    message: "/prioritize-issues",
    missing: "the skill prioritize-issues is turned off",
    busy: "a prioritize tab is already open",
};

/// Starts the review of the priorities of the project at `root`: what was started, or why nothing was.
pub fn start(root: &Path) -> Result<String, String> {
    let cwd = skill_tab::start(root, &SKILL, |main| {
        if source::queue(main, &[])?.issues.is_empty() {
            return Err("no open issue to prioritize".to_string());
        }
        Ok(())
    })?;
    Ok(format!("started the review of the priorities in {cwd}"))
}
