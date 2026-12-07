//! The pool of worktrees the steering UI lends its issues (ADR 0040): `<main worktree>-1` to `<main worktree>-<n>`, `n`
//! the `worktree_pool` of the `[project]` table, the personal configuration of the main worktree first (3 by default).
//! `lend <branch>` switches the first free one (detached, clean, its session stale) to that branch, else opens the
//! next one (PAR-22, PAR-24); a pool of 0 opens a worktree per branch, as `open` does.

use std::path::{Path, PathBuf};

use crate::git::{run as git, run_ok as git_ok};
use crate::project_table::ProjectTable;

/// The size of the pool when no configuration sets it (PAR-22).
const DEFAULT: u64 = 3;

/// The `worktree_pool` of the main worktree `main`: its personal configuration first, then the shared one.
fn size(main: &Path) -> Result<u64, String> {
    let bad = || "worktree_pool must be a whole number".to_string();
    let personal = main.join(crate::PERSONAL_CONFIG);
    let mut tables = Vec::new();
    if let Ok(text) = std::fs::read_to_string(&personal) {
        tables.push(ProjectTable::parse(personal, &text)?);
    }
    tables.push(ProjectTable::read(main)?);
    for table in &tables {
        match table.int("worktree_pool") {
            Ok(Some(n)) => return u64::try_from(n).map_err(|_| bad()),
            Ok(None) => {}
            Err(_) => return Err(bad()),
        }
    }
    Ok(DEFAULT)
}

/// The worktree `k` of the pool of the main worktree `main`.
fn member(main: &Path, k: u64) -> Option<PathBuf> {
    super::sibling(main, &k.to_string())
}

/// Whether the listed worktree `w` is free: detached, clean, and no running session holds its lock (WSL-1).
fn free(w: &super::Worktree) -> bool {
    if w.branch.is_some() || !w.path.is_dir() {
        return false;
    }
    if !git(&w.path, &["status", "--porcelain"]).is_ok_and(|s| s.is_empty()) {
        return false;
    }
    let Ok(gitdir) = git(&w.path, &["rev-parse", "--absolute-git-dir"]) else {
        return false;
    };
    let lock = Path::new(&gitdir).join(cardinal_state::LOCK_FILE);
    !cardinal_state::Lock::read(&lock).is_some_and(|l| l.runs(&lock))
}

/// Lends a worktree of the pool to `branch`: its path (PAR-22, PAR-24).
pub(super) fn lend(cwd: &Path, branch: &str) -> Result<String, String> {
    if branch.starts_with('-') || !git_ok(cwd, &["check-ref-format", "--branch", branch]) {
        return Err(format!("{branch} is not a valid branch name"));
    }
    let (main, trunk) = super::main_worktree(cwd)?;
    let n = size(&main)?;
    if n == 0 {
        return super::open(cwd, branch, None, None);
    }
    let trunk =
        trunk.ok_or("the main worktree has no branch checked out to cut the new branch from")?;
    let all = super::worktrees(&main)?;
    if let Some(at) = super::worktree_of(&all, branch) {
        return Err(format!(
            "the branch {branch} is checked out in {}: open that worktree, or name another branch",
            at.display()
        ));
    }
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let mut missing = None;
    for k in 1..=n {
        let Some(path) = member(&main, k) else {
            continue;
        };
        match all.iter().find(|w| real(&w.path) == real(&path)) {
            Some(w) if free(w) => {
                let exists = git_ok(
                    &main,
                    &[
                        "rev-parse",
                        "--verify",
                        "-q",
                        &format!("refs/heads/{branch}"),
                    ],
                );
                let args: Vec<&str> = if exists {
                    vec!["switch", "-q", branch]
                } else {
                    vec!["switch", "-q", "-c", branch, &trunk]
                };
                git(&w.path, &args)
                    .map_err(|e| format!("{}: git switch: {e}", w.path.display()))?;
                return Ok(w.path.display().to_string());
            }
            // a busy worktree, or a path git does not list, is passed over
            None if missing.is_none() && !path.exists() => missing = Some(k),
            Some(_) | None => {}
        }
    }
    match missing {
        Some(k) => super::open(cwd, &k.to_string(), None, Some(branch)),
        None => Err(format!(
            "no free worktree among the {n} of the pool {}-1..{n}: end a merged one first",
            main.display()
        )),
    }
}
