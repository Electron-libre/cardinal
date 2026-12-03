//! The start of the review of the open pull request of an issue closed on its branch (SUR-1, SUR-2, SUR-3, SUR-4): in
//! the linked worktree that has the branch of its `merge pending` claim checked out, a zellij tab `review-<stem>` (a background session in that mode, SUB-1)
//! running an interactive `claude` whose first message is `/review-pull-request <stem>`. The session of the issue that
//! only waits for the user there is ended first, as before the rebase of a merge (SUM-4); one at work is refused. The
//! merge of a pull request ready to merge starts the same way, in a tab `merge-<stem>` running
//! `/merge-pull-request <stem>` (SUM-7).

use std::path::Path;

use crate::source::{self, git};
use crate::{end, merge, pulls, sessions};

/// A skill session started in the linked worktree of a `merge pending` issue: the review of its pull request
/// (SUR-1) or its merge (SUM-7).
struct InWorktree {
    /// The action its lines name, and the prefix of its tab.
    action: &'static str,
    /// The skill its first message names.
    skill: &'static str,
}

/// The review of SUR-1.
const REVIEW: InWorktree = InWorktree {
    action: "review",
    skill: "review-pull-request",
};

/// The merge of SUM-7.
const MERGE: InWorktree = InWorktree {
    action: "merge",
    skill: "merge-pull-request",
};

/// Starts the review of the pull request of the issue `stem` of the project at `root`: what the start did, or why
/// nothing started (SUR-2).
pub fn start(root: &Path, stem: &str) -> Result<String, String> {
    start_in_worktree(root, stem, &REVIEW, |branch| {
        match pulls::pull(root, branch) {
            Some(pull) if pull.state == "open" => Ok(()),
            Some(pull) => Err(format!(
                "{stem}: pull request #{} {}, not open",
                pull.number, pull.state
            )),
            None => Err(format!("{stem}: no open pull request read for {branch}")),
        }
    })
}

/// Starts the merge of the pull request of the issue `stem` of the project at `root`, read ready to merge by the
/// caller: what the start did, or why nothing started (SUM-7).
pub fn start_merge(root: &Path, stem: &str) -> Result<String, String> {
    start_in_worktree(root, stem, &MERGE, |_| Ok(()))
}

/// Starts `session` for the issue `stem` of the project at `root`, once `pull` accepts the pull request of its
/// branch: what the start did, or why nothing started, the guards in the order of SUR-2.
fn start_in_worktree(
    root: &Path,
    stem: &str,
    session: &InWorktree,
    pull: impl FnOnce(&str) -> Result<(), String>,
) -> Result<String, String> {
    sessions::current().available(session.action)?;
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
    pull(&branch)?;
    let skill = session.skill;
    if !path
        .join(format!(".claude/skills/{skill}/SKILL.md"))
        .is_file()
    {
        return Err(format!("the skill {skill} is turned off"));
    }
    let tab = format!("{}-{stem}", session.action);
    let message = format!("/{skill} {stem}");
    if sessions::current().running(root, path, &tab, &message)? {
        return Err(sessions::current().busy(&tab, &format!("a tab {tab} is already open")));
    }
    // a git that fails is named, never taken for a session at work
    git(path, &["status", "--porcelain"])?;
    // the end alone decides whether the session only waits: one back at work meanwhile is refused, never left running
    let mut done = end::end_waiting(root, stem, &branch)?;
    if let Some(session) = target.session.as_ref().filter(|s| s.alive) {
        if !done.contains(&format!("ended session {}", session.id)) {
            let works = format!("session {} works in {}", session.id, path.display());
            return Err(sessions::failed(&done, works));
        }
    }
    let dir = path.display().to_string();
    sessions::current()
        .open(path, &dir, &tab, &message)
        .map_err(|e| sessions::failed(&done, e))?;
    done.push(format!("started the {} of {stem} in {dir}", session.action));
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
