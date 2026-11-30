//! The start of the review of the open pull request of an issue closed on its branch (SUR-1, SUR-2, SUR-3, SUR-4): in
//! the linked worktree that has the branch of its `merge pending` claim checked out, a zellij tab `review-<stem>`
//! running an interactive `claude` whose first message is `/review-pull-request <stem>`. The session of the issue that
//! only waits for the user there is ended first, as before the rebase of a merge (SUM-4); one at work is refused.

use std::path::Path;

use crate::source::{self, git};
use crate::{end, merge, pulls, skill_tab};

/// Starts the review of the pull request of the issue `stem` of the project at `root`: what the start did, or why
/// nothing started (SUR-2).
pub fn start(root: &Path, stem: &str) -> Result<String, String> {
    if !source::in_zellij() {
        return Err(source::needs_zellij("review"));
    }
    let branch = merge::pending_branch(root, stem)?;
    let worktrees = source::worktrees(root)?;
    let target = worktrees
        .iter()
        .skip(1)
        .find(|w| w.branch.as_deref() == Some(branch.as_str()))
        .ok_or_else(|| format!("{stem}: no linked worktree on branch {branch}"))?;
    let path = Path::new(&target.path);
    if !path.exists() {
        return Err(format!("{stem}: worktree {} gone", path.display()));
    }
    match pulls::pull(root, &branch) {
        Some(pull) if pull.state == "open" => {}
        Some(pull) => {
            return Err(format!(
                "{stem}: pull request #{} {}, not open",
                pull.number, pull.state
            ))
        }
        None => return Err(format!("{stem}: no open pull request read for {branch}")),
    }
    if !path
        .join(".claude/skills/review-pull-request/SKILL.md")
        .is_file()
    {
        return Err("the skill review-pull-request is turned off".to_string());
    }
    let tab = format!("review-{stem}");
    let message = format!("/review-pull-request {stem}");
    if skill_tab::running(root, &tab, &message) {
        return Err(format!("a tab {tab} is already open"));
    }
    // a git that fails is named, never taken for a session at work
    git(path, &["status", "--porcelain"])?;
    // the end alone decides whether the session only waits: one back at work meanwhile is refused, never left running
    let mut done = end::end_waiting(root, stem, &branch)?;
    if let Some(session) = target.session.as_ref().filter(|s| s.alive) {
        if !done.contains(&format!("ended session {}", session.id)) {
            let works = format!("session {} works in {}", session.id, path.display());
            return Err(end::failed(&done, works));
        }
    }
    let dir = skill_tab::open(path, &tab, &message).map_err(|e| end::failed(&done, e))?;
    done.push(format!("started the review of {stem} in {dir}"));
    Ok(done.join("; "))
}

#[cfg(test)]
mod tests {
    use crate::keys::tests::queue;
    use crate::keys::{job, Action, Focus, Selection, Task};

    // spec: SUR-1 (internal: the selection moves only in a screen that needs a real terminal)
    #[test]
    fn w_reviews_an_issue_of_the_queue_never_a_heading_nor_a_worktree() {
        let v = queue(&["#One", "a", "#Two", "c"], &[0, 1, 3, 4]);
        let at = |focus, row| Selection {
            focus,
            row,
            worktree: 0,
        };
        let refused = Err("w acts on an issue of the queue: select one".to_string());
        assert_eq!(job(&Action::Review, at(Focus::Queue, 2), Some(&v)), refused);
        assert_eq!(
            job(&Action::Review, at(Focus::Worktrees, 3), Some(&v)),
            refused
        );
        assert_eq!(
            job(&Action::Review, at(Focus::Queue, 3), Some(&v)),
            Ok(Some((
                Task::Review,
                "starting the review of c…".to_string(),
                "c".to_string()
            )))
        );
    }
}
