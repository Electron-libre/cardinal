//! Whether a branch is merged into the trunk, the one rule of `worktree close` (PAR-6), of the issues `next-issue`
//! counts as taken (PAR-3) and of the end of a merged worktree in `cardinal-ui` (SUE-3). It runs git through the
//! runner its caller hands it, as each binary has its own.

/// What `git <args>` answered: its exit code (`None` when it could not run; a runner may give `-1` for a process
/// killed by a signal) and its stdout.
pub type Answer = (Option<i32>, String);

/// Whether a branch is merged into the trunk, as far as git can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Merge {
    Merged,
    NotMerged,
    /// git could not compare them (a revision it cannot resolve, a git before 2.38 that lacks `merge-tree
    /// --write-tree`): each caller decides what that means for it.
    Unknown,
}

/// Whether the revision `head` is merged into the revision `trunk`, `git` running `git <args>` in the repository:
/// its tip is an ancestor of `trunk`, or every commit has a patch-equivalent there (a rebase), or merging it into
/// `trunk` would change no file (a squash of any number of commits: the merge tree is then the tree of `trunk`).
pub fn merge_state(git: impl Fn(&[&str]) -> Answer, head: &str, trunk: &str) -> Merge {
    if git(&["merge-base", "--is-ancestor", head, trunk]).0 == Some(0) {
        return Merge::Merged;
    }
    // A rebase leaves every commit with a patch-equivalent (`-`) on trunk.
    let (code, cherry) = git(&["cherry", trunk, head]);
    if code == Some(0) && !cherry.lines().any(|l| l.starts_with('+')) {
        return Merge::Merged;
    }
    match git(&["merge-tree", "--write-tree", trunk, head]) {
        (Some(0), out) => {
            let tree = out.lines().next().map(str::trim).map(str::to_string);
            match git(&["rev-parse", "--verify", "-q", &format!("{trunk}^{{tree}}")]) {
                (Some(0), trunk_tree) if tree.as_deref() == Some(trunk_tree.trim()) => {
                    Merge::Merged
                }
                (Some(0), _) => Merge::NotMerged,
                _ => Merge::Unknown,
            }
        }
        // exit 1: a conflict, so the merge would change trunk, or a revision git cannot resolve
        (Some(1), _) => {
            let commit = |rev: &str| {
                git(&["rev-parse", "--verify", "-q", &format!("{rev}^{{commit}}")]).0 == Some(0)
            };
            if commit(head) && commit(trunk) {
                Merge::NotMerged
            } else {
                Merge::Unknown
            }
        }
        _ => Merge::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::{merge_state, Answer, Merge};
    use std::path::Path;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .args([
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "git {args:?} failed");
    }

    fn state(dir: &Path, head: &str, trunk: &str) -> Merge {
        let run = |args: &[&str]| -> Answer {
            Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .map_or((None, String::new()), |o| {
                    (
                        o.status.code(),
                        String::from_utf8_lossy(&o.stdout).into_owned(),
                    )
                })
        };
        merge_state(run, head, trunk)
    }

    // spec: PAR-3, PAR-6 (internal: git cannot be made to fail on one step only from the binary)
    #[test]
    fn a_branch_is_merged_not_merged_or_unknown() {
        let repo = tempfile::tempdir().unwrap();
        let dir = repo.path();
        git(dir, &["init", "-q", "-b", "trunk", "."]);
        std::fs::write(dir.join("a.txt"), "a\n").unwrap();
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-qm", "a", "--no-verify"]);
        git(dir, &["checkout", "-q", "-b", "x"]);
        std::fs::write(dir.join("x.txt"), "x\n").unwrap();
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-qm", "x", "--no-verify"]);
        assert_eq!(
            state(dir, "refs/heads/x", "refs/heads/gone"),
            Merge::Unknown
        );
        assert_eq!(
            state(dir, "refs/heads/x", "refs/heads/trunk"),
            Merge::NotMerged
        );
        assert_eq!(
            state(dir, "refs/heads/trunk", "refs/heads/x"),
            Merge::Merged
        );
        // the trunk rewrites the file of `x`: merging `x` conflicts (exit 1 of `merge-tree`), so it is not merged
        git(dir, &["checkout", "-q", "trunk"]);
        std::fs::write(dir.join("x.txt"), "trunk\n").unwrap();
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-qm", "trunk x", "--no-verify"]);
        assert_eq!(
            state(dir, "refs/heads/x", "refs/heads/trunk"),
            Merge::NotMerged
        );
    }
}
