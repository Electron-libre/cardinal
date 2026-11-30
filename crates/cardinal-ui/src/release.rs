//! The start of a release session (SUA-4, SUA-11, SUA-12): in a zellij session, once a milestone awaits its
//! release, a zellij tab `release` opens in the main worktree, running an interactive `claude` whose first message is
//! `/release`, so `skill:release` keeps the version, its reread, its review and its tag; a release committed but not
//! tagged yet starts the same session, which resumes it. Nothing opens from a detached, dirty or locked main
//! worktree, with nothing to release, in a project that turned the skill off, nor next to a release tab still running.

use std::path::Path;

use crate::skill_tab::{self, Skill};
use crate::source;

/// The release session (SUA-4, SUA-11, SUA-12).
const SKILL: Skill = Skill {
    action: "release",
    name: "release",
    tab: "release",
    message: "/release",
    missing: "the skill release is turned off: run the steps cardinal run release prints",
    busy: "a release tab is already open",
};

/// Starts the release session of the project at `root`: what was started, or why nothing was.
pub fn start(root: &Path) -> Result<String, String> {
    let cwd = skill_tab::start(root, &SKILL, |main| {
        let (doc, _) = source::document("release", &[], main, false)?;
        // a release committed but not tagged lists no milestone any more: the skill resumes it
        if source::array(&doc["milestones"]).is_empty() && doc["prepared"] != true {
            return Err("no milestone awaits its release".to_string());
        }
        Ok(())
    })?;
    Ok(format!("started the release in {cwd}"))
}
