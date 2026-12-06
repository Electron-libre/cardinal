//! The fixture of the tests of `rebase-issue`: a repository with a linked worktree whose issue is `merge pending`,
//! and the run of the tool in it.

use super::git;

use std::path::{Path, PathBuf};
use std::process::Command;

/// A repository `repo` on `trunk` with `ROADMAP.md` and `README.md`, a linked worktree `foo` on branch `foo`, and the
/// claim `merge pending` of the issue `foo` on that branch.
pub struct Repo {
    _root: tempfile::TempDir,
    pub main: PathBuf,
    pub ws: PathBuf,
}

pub const ROADMAP: &str =
    "# Roadmap\n\n## One\n\n- Issues:\n  - issues/old.md\n\n## Two\n\n- State: idea\n";

impl Repo {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let main = std::fs::canonicalize(root.path()).unwrap().join("repo");
        std::fs::create_dir_all(&main).unwrap();
        std::fs::write(main.join("ROADMAP.md"), ROADMAP).unwrap();
        std::fs::write(main.join("README.md"), "one\ntwo\nthree\n").unwrap();
        git(&main, &["init", "-q", "-b", "trunk", "."]);
        git(&main, &["add", "-A"]);
        git(&main, &["commit", "-qm", "init", "--no-verify"]);
        let ws = main.with_file_name("repo-foo");
        git(
            &main,
            &["worktree", "add", "-q", "-b", "foo", ws.to_str().unwrap()],
        );
        let r = Repo {
            _root: root,
            main,
            ws,
        };
        r.claim("foo", "foo", &r.ws);
        r
    }

    /// Writes the claim `merge pending` of the issue `stem` on `branch`, checked out in `worktree`.
    pub fn claim(&self, stem: &str, branch: &str, worktree: &Path) {
        let claim = format!(
            "session s1\npid 1\nworktree {}\nbranch {branch}\nstate merge pending\n",
            worktree.display()
        );
        let path = self.main.join("claim.txt");
        std::fs::write(&path, claim).unwrap();
        let oid = git(&self.main, &["hash-object", "-w", path.to_str().unwrap()]);
        std::fs::remove_file(&path).unwrap();
        let name = format!("refs/cardinal/claims/{stem}");
        git(&self.main, &["update-ref", &name, &oid]);
    }

    pub fn rev(&self, name: &str) -> String {
        git(&self.main, &["rev-parse", name])
    }

    /// Writes the lock of the worktree of `foo` (WSL-9) and returns its path.
    pub fn lock(&self, session: &str, pid: u32) -> PathBuf {
        let dir = git(&self.ws, &["rev-parse", "--absolute-git-dir"]);
        let lock = Path::new(&dir).join("cardinal-session");
        std::fs::write(&lock, format!("session {session}\npid {pid}\n")).unwrap();
        lock
    }

    pub fn rebase_in_progress(&self) -> bool {
        let dir = git(&self.ws, &["rev-parse", "--absolute-git-dir"]);
        Path::new(&dir).join("rebase-merge").exists()
            || Path::new(&dir).join("rebase-apply").exists()
    }
}

/// Writes `text` to `file` in `dir` and commits it there.
pub fn commit(dir: &Path, file: &str, text: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", file, "--no-verify"]);
}

/// `cardinal tool rebase-issue <stem>` in `cwd` as the session `session`: (exit code, stdout, stderr).
pub fn rebase(cwd: &Path, session: &str, stem: &str) -> (Option<i32>, String, String) {
    rebase_args(cwd, session, &[stem])
}

/// `cardinal tool rebase-issue <args>` in `cwd` as the session `session`: (exit code, stdout, stderr).
pub fn rebase_args(cwd: &Path, session: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cardinal"));
    cmd.args(["tool", "rebase-issue"])
        .args(args)
        .current_dir(cwd)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        // the config of the developer (signing, conflict style) never reaches the tool
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        // nor its global attributes (a `merge=text` would text-merge the binary file of RBI-3)
        .env("XDG_CONFIG_HOME", "/nonexistent")
        .env_remove("CLAUDE_PID")
        .env_remove("CLAUDE_CODE_SESSION_ID");
    if !session.is_empty() {
        cmd.env("CLAUDE_CODE_SESSION_ID", session);
    }
    let out = cmd.output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The pid of a process that ended.
pub fn dead_pid() -> u32 {
    let mut child = Command::new("true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

/// Commits `text` to `file` on top of the trunk as `refs/remotes/origin/trunk`, the base of a host the local trunk
/// lacks, and pushes `foo` as `refs/remotes/origin/foo`: the head of `foo` before.
pub fn push_foo_behind_origin_trunk(r: &Repo, file: &str, text: &str) -> String {
    git(&r.main, &["checkout", "-q", "-b", "up"]);
    commit(&r.main, file, text);
    git(&r.main, &["update-ref", "refs/remotes/origin/trunk", "up"]);
    git(&r.main, &["checkout", "-q", "trunk"]);
    let head = r.rev("foo");
    git(&r.main, &["update-ref", "refs/remotes/origin/foo", &head]);
    head
}
