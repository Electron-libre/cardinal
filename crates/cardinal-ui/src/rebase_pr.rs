//! The rebase of a pull request in conflict with its base (SUM-9): in the linked worktree of its branch, once the
//! session that only waits there ended (SUM-4), the base of the pull request is fetched alone, then
//! `cardinal run rebase-issue <stem> --onto <remote>/<base> --push` (RBI-8) rebases the branch and replaces the pushed
//! one; what the tool cannot settle is handed to `skill:merge-pull-request` (`f`, SUM-7). The UI pushes nothing
//! itself and never the trunk.

use std::path::Path;

use crate::source::{self, git, MergeBack};
use crate::{end, merge, pulls, sessions};

/// Rebases and pushes the branch of the issue `stem` of the project at `root` whose pull request is in conflict with
/// its base: what the end of the waiting session and `rebase-issue` did, or why nothing was rebased (SUM-9).
pub fn rebase(root: &Path, stem: &str) -> Result<String, String> {
    let (branch, merge_back) = merge::pending(root, stem)?;
    if merge_back != MergeBack::PullRequest {
        return Err(format!(
            r#"{stem}: the rebase of a pull request needs merge_back "pull-request""#
        ));
    }
    let pull = pulls::list(root, &branch)
        .ok()
        .flatten()
        .ok_or_else(|| format!("{stem}: no pull request read for {branch}"))?;
    if !pull.open_in_conflict() {
        return Err(format!(
            "{stem}: pull request #{} is not in conflict",
            pull.number
        ));
    }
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
    let (main, trunk) = source::main_worktree(root)?;
    let trunk = trunk.ok_or("main worktree not on a branch")?;
    let upstream = merge::upstream(&main, &trunk)?;
    // a pull request read without its base targets the branch the trunk tracks
    let base = if pull.base.is_empty() {
        upstream.base.clone()
    } else {
        pull.base.clone()
    };
    // a git that fails is named, never taken for a session at work
    git(path, &["status", "--porcelain"])?;
    let done = end::end_waiting(root, stem, &branch)?;
    if let Some(session) = target.session.as_ref().filter(|s| s.alive) {
        if !done.contains(&format!("ended session {}", session.id)) {
            let works = format!("session {} works in {}", session.id, path.display());
            return Err(sessions::failed(&done, works));
        }
    }
    merge::remote_git(path, &["fetch", "--quiet", &upstream.remote, &base])
        .map_err(|e| sessions::failed(&done, e))?;
    let onto = format!("{}/{base}", upstream.remote);
    let name = "cardinal run rebase-issue";
    let args = ["run", "rebase-issue", stem, "--onto", &onto, "--push"];
    let (out, err, code) = source::run(name, &source::cardinal(), &args, path)
        .map_err(|e| sessions::failed(&done, e))?;
    if code != 0 {
        let why = err
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map_or_else(|| source::failure(name, code, &err), str::to_string);
        return Err(sessions::failed(
            &done,
            format!("{why}; /merge-pull-request {stem} settles it (f)"),
        ));
    }
    let mut lines = done;
    lines.extend(
        out.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string),
    );
    Ok(lines.join("; "))
}
