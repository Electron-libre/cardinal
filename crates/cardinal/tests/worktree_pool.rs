//! Behavior test for the pool of `cardinal tool worktree` (`lend` and `release`) against throwaway git repositories.

mod common;

use common::{git, git_command, tool_command};
use std::path::{Path, PathBuf};

/// A repository `repo` on `trunk` in a directory of its own, so its worktrees `repo-<k>` sit next to it.
struct Pool {
    root: PathBuf,
    repo: PathBuf,
}

impl Pool {
    /// A repository whose `.claude/cardinal.toml` holds `config`, none when `None`.
    fn new(config: Option<&str>) -> Self {
        let root = std::fs::canonicalize(tempfile::tempdir().unwrap().keep()).unwrap();
        let repo = root.join("repo");
        std::fs::create_dir_all(repo.join(".claude")).unwrap();
        std::fs::write(repo.join("README.md"), "# repo\n").unwrap();
        std::fs::write(repo.join(".claude/.gitignore"), "cardinal.local.toml\n").unwrap();
        if let Some(text) = config {
            std::fs::write(repo.join(".claude/cardinal.toml"), text).unwrap();
        }
        git(&repo, &["init", "-q", "-b", "trunk", "."]);
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-qm", "init", "--no-verify"]);
        Pool { root, repo }
    }

    /// `cardinal tool worktree <args>` run in `cwd`: success, stdout, stderr.
    fn run(cwd: &Path, args: &[&str]) -> (bool, String, String) {
        let out = tool_command("/tools/worktree.rs")
            .args(args)
            .current_dir(cwd)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    fn lend(&self, branch: &str) -> (bool, String, String) {
        Self::run(&self.repo, &["lend", branch])
    }

    fn wt(&self, name: &str) -> PathBuf {
        self.root.join(format!("repo-{name}"))
    }

    /// The branch checked out in `dir`, `None` when detached.
    fn branch(dir: &Path) -> Option<String> {
        let out = git_command(dir, &["symbolic-ref", "-q", "--short", "HEAD"])
            .output()
            .unwrap();
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    fn branch_exists(&self, name: &str) -> bool {
        git_command(
            &self.repo,
            &["rev-parse", "--verify", "-q", &format!("refs/heads/{name}")],
        )
        .output()
        .unwrap()
        .status
        .success()
    }

    /// Commits a file `name` on the branch checked out in `dir`.
    fn commit(dir: &Path, name: &str) {
        std::fs::write(dir.join(name), format!("{name}\n")).unwrap();
        git(dir, &["add", name]);
        git(dir, &["commit", "-qm", name, "--no-verify"]);
    }

    /// Merges `branch` into the trunk of the main worktree.
    fn merge(&self, branch: &str) {
        git(
            &self.repo,
            &["merge", "-q", "--no-edit", "--no-verify", branch],
        );
    }

    fn listed(&self, dir: &Path) -> bool {
        git(&self.repo, &["worktree", "list", "--porcelain"])
            .lines()
            .any(|l| l == format!("worktree {}", dir.display()))
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The path a successful `lend` printed: its last line.
fn printed(out: &str) -> &str {
    out.lines().last().unwrap_or("").trim()
}

// spec: PAR-22, PAR-H3
#[test]
fn lend_opens_the_pool_in_order_then_reuses_a_detached_worktree() {
    let p = Pool::new(Some("[project]\nworktree_pool = 2\n"));
    let (foo_ok, foo_out, foo_err) = p.lend("foo");
    assert!(foo_ok, "lend foo: {foo_err}");
    assert_eq!(printed(&foo_out), p.wt("1").to_str().unwrap());
    let (bar_ok, bar_out, _) = p.lend("bar");
    assert!(bar_ok);
    assert_eq!(printed(&bar_out), p.wt("2").to_str().unwrap());
    assert_eq!(Pool::branch(&p.wt("1")).as_deref(), Some("foo"));
    assert_eq!(Pool::branch(&p.wt("2")).as_deref(), Some("bar"));
    // a build left in the worktree survives its reuse
    std::fs::create_dir_all(p.wt("1").join("target")).unwrap();
    std::fs::write(p.wt("1").join(".git-ignored-build"), "").unwrap();
    std::fs::write(
        p.wt("1").join(".gitignore"),
        "target/\n.git-ignored-build\n",
    )
    .unwrap();
    git(&p.wt("1"), &["add", ".gitignore"]);
    git(&p.wt("1"), &["commit", "-qm", "ignore", "--no-verify"]);
    p.merge("foo");
    git(&p.wt("1"), &["switch", "-q", "--detach", "trunk"]);
    git(&p.repo, &["branch", "-D", "foo"]);
    let (reused, reused_out, reused_err) = p.lend("baz");
    assert!(reused, "lend baz: {reused_err}");
    assert_eq!(printed(&reused_out), p.wt("1").to_str().unwrap());
    assert_eq!(Pool::branch(&p.wt("1")).as_deref(), Some("baz"));
    assert!(p.wt("1").join("target").is_dir(), "the build is kept");
    assert_eq!(
        git(&p.wt("1"), &["rev-parse", "HEAD"]),
        git(&p.repo, &["rev-parse", "trunk"]),
        "the new branch is cut from the trunk"
    );
}

// spec: PAR-22
#[test]
fn lend_takes_three_worktrees_by_default_and_copies_the_personal_configuration() {
    let p = Pool::new(None);
    let personal = "[project]\nuser_language = \"English\"\n";
    std::fs::write(p.repo.join(".claude/cardinal.local.toml"), personal).unwrap();
    for b in ["a", "b", "c"] {
        assert!(p.lend(b).0, "lend {b}");
    }
    let (fourth, _, err) = p.lend("d");
    assert!(!fourth, "a fourth start is refused");
    assert!(err.contains("of the pool"), "{err}");
    assert_eq!(
        std::fs::read_to_string(p.wt("3").join(".claude/cardinal.local.toml"))
            .ok()
            .as_deref(),
        Some(personal)
    );
}

// spec: PAR-22
#[test]
fn lend_reads_the_pool_size_of_the_personal_configuration_first() {
    let p = Pool::new(Some("[project]\nworktree_pool = 1\n"));
    std::fs::write(
        p.repo.join(".claude/cardinal.local.toml"),
        "[project]\nworktree_pool = 2\n",
    )
    .unwrap();
    assert!(p.lend("a").0);
    assert!(
        p.lend("b").0,
        "the personal pool of 2 holds a second worktree"
    );
}

// spec: PAR-22
#[test]
fn lend_passes_over_a_dirty_worktree_and_a_path_git_does_not_list() {
    let p = Pool::new(Some("[project]\nworktree_pool = 3\n"));
    assert!(p.lend("a").0);
    git(&p.wt("1"), &["switch", "-q", "--detach", "trunk"]);
    std::fs::write(p.wt("1").join("scratch.txt"), "x").unwrap();
    std::fs::create_dir_all(p.wt("2")).unwrap();
    let (ok, out, err) = p.lend("foo");
    assert!(ok, "{err}");
    assert_eq!(printed(&out), p.wt("3").to_str().unwrap());
    assert_eq!(
        Pool::branch(&p.wt("1")),
        None,
        "the dirty worktree is unchanged"
    );
}

// spec: PAR-22
#[test]
fn lend_passes_over_a_worktree_whose_session_runs() {
    let p = Pool::new(Some("[project]\nworktree_pool = 1\n"));
    assert!(p.lend("a").0);
    git(&p.wt("1"), &["switch", "-q", "--detach", "trunk"]);
    let gitdir = git(&p.wt("1"), &["rev-parse", "--absolute-git-dir"]);
    // this test's own process runs, and started before the lock was written
    let lock = format!("session s1\npid {}\n", std::process::id());
    std::fs::write(Path::new(gitdir.trim()).join("cardinal-session"), lock).unwrap();
    let (ok, _, err) = p.lend("foo");
    assert!(!ok, "a worktree whose session runs is not free");
    assert!(
        err.contains("no free worktree among the 1 of the pool"),
        "{err}"
    );
    assert!(!p.branch_exists("foo"));
}

// spec: PAR-22
#[test]
fn lend_with_a_pool_of_zero_opens_a_worktree_per_branch() {
    let p = Pool::new(Some("[project]\nworktree_pool = 0\n"));
    let (ok, out, err) = p.lend("foo");
    assert!(ok, "{err}");
    assert_eq!(printed(&out), p.wt("foo").to_str().unwrap());
    assert!(!p.wt("1").exists());
}

// spec: PAR-22
#[test]
fn lend_switches_to_an_existing_branch_checked_out_nowhere() {
    let p = Pool::new(Some("[project]\nworktree_pool = 1\n"));
    git(&p.repo, &["branch", "kept"]);
    let (ok, _, err) = p.lend("kept");
    assert!(ok, "{err}");
    assert_eq!(Pool::branch(&p.wt("1")).as_deref(), Some("kept"));
}

// spec: PAR-24
#[test]
fn lend_refuses_a_full_pool_and_changes_nothing() {
    let p = Pool::new(Some("[project]\nworktree_pool = 2\n"));
    assert!(p.lend("a").0 && p.lend("b").0);
    Pool::commit(&p.wt("1"), "a.txt");
    let (ok, _, err) = p.lend("foo");
    assert!(!ok);
    let pool = format!("{}-1..2", p.repo.display());
    assert!(
        err.contains(&format!(
            "no free worktree among the 2 of the pool {pool}: end a merged one first"
        )),
        "{err}"
    );
    assert!(!p.branch_exists("foo"));
    assert!(!p.wt("3").exists());
}

// spec: PAR-24
#[test]
fn lend_refuses_a_bad_setting_a_bad_name_and_a_branch_checked_out_elsewhere() {
    let bad = Pool::new(Some("[project]\nworktree_pool = \"two\"\n"));
    let (ok, _, err) = bad.lend("foo");
    assert!(
        !ok && err.contains("worktree_pool must be a whole number"),
        "{err}"
    );
    let negative = Pool::new(Some("[project]\nworktree_pool = -1\n"));
    let (ok, _, err) = negative.lend("foo");
    assert!(
        !ok && err.contains("worktree_pool must be a whole number"),
        "{err}"
    );

    let p = Pool::new(Some("[project]\nworktree_pool = 2\n"));
    let (dash, _, _) = p.lend("-x");
    assert!(!dash && !p.wt("1").exists());
    assert!(p.lend("a").0);
    let (twice, _, err) = p.lend("a");
    assert!(!twice && err.contains("is checked out in"), "{err}");
    assert!(!p.wt("2").exists(), "a refusal opens nothing");
    git(&p.repo, &["checkout", "-q", "--detach"]);
    let (detached, _, _) = p.lend("z");
    assert!(!detached && !p.branch_exists("z"));
    assert!(p.listed(&p.wt("1")));
}
