//! Behavior test for `cardinal-ui --open-pr <stem>` (SUO-2, SUO-3), against a throwaway repository whose trunk tracks
//! `origin/trunk` of a local bare remote, the issue `foo` closed on the unpushed branch `foo` of a linked worktree, a
//! fake `gh` that lists the pull requests each test writes and records the arguments of `gh pr create`, and a fake
//! `cardinal` that lists `foo` merge pending.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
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
        .unwrap();
    assert!(out.status.success(), "git {args:?} failed");
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

fn executable(path: &Path, body: &str) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

const BAR: &str =
    r#"{"stem":"bar","priority":"high","milestone":null,"state":"ready","taken":null}"#;

/// The issue `foo` taken by a claim `merge pending` on `branch`.
fn foo(branch: &str) -> String {
    format!(
        r#"{{"stem":"foo","priority":"high","milestone":null,"state":"ready","taken":{{"by":"claim","state":"merge pending","worktree":"WS","branch":"{branch}","session_alive":false}}}}"#
    )
}

/// The closed issue `foo`: its title, its tracking with two `done:` items, the second over two lines.
const CLOSED: &str = "---\npriority: high\n---\n# Foo the bar\n\n# Goal\nA goal.\n\n# Tracking\n\n## Deliverable 1\n- done: the first thing.\n\n| check | result |\n|---|---|\n\n## Deliverable 2\n- done: the second thing,\n  over two lines.\n- red: none.\n";

/// The main worktree `repo` on `trunk`, tracking `origin/trunk` of the bare `remote`; the linked worktree `ws` on
/// `foo`, which holds the close of `foo` and was never pushed.
struct Project {
    root: tempfile::TempDir,
    repo: PathBuf,
    ws: PathBuf,
    remote: PathBuf,
    log: PathBuf,
}

fn project() -> Project {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "trunk", "."]);
    git(
        &repo,
        &["commit", "-qm", "init", "--allow-empty", "--no-verify"],
    );
    let remote = root.path().join("remote.git");
    git(
        root.path(),
        &["clone", "-q", "--bare", "repo", remote.to_str().unwrap()],
    );
    git(
        &repo,
        &["remote", "add", "origin", remote.to_str().unwrap()],
    );
    git(&repo, &["fetch", "-q", "origin"]);
    git(&repo, &["branch", "-q", "-u", "origin/trunk", "trunk"]);
    let ws = root.path().join("ws");
    git(
        &repo,
        &["worktree", "add", "-q", "-b", "foo", ws.to_str().unwrap()],
    );
    std::fs::create_dir_all(ws.join("issues/done")).unwrap();
    std::fs::write(ws.join("issues/done/foo.md"), CLOSED).unwrap();
    git(&ws, &["add", "issues/done/foo.md"]);
    git(&ws, &["commit", "-qm", "close foo", "--no-verify"]);
    let log = root.path().join("log");
    std::fs::write(&log, "").unwrap();
    let p = Project {
        repo: std::fs::canonicalize(repo).unwrap(),
        ws: std::fs::canonicalize(ws).unwrap(),
        remote,
        log,
        root,
    };
    p.gh("echo '[]'", "exit 0");
    p.cardinal("foo");
    p
}

impl Project {
    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// The fake `gh`: `list` answers `gh pr list`; `gh pr create` writes each of its arguments followed by a line
    /// `--` to the file `create`, prints a URL, then runs `create`.
    fn gh(&self, list: &str, create: &str) {
        executable(
            &self.path("gh"),
            &format!(
                "#!/bin/sh\necho \"gh $1 $2\" >> '{log}'\ncase \"$1 $2\" in\n  'pr list') {list} ;;\n  'pr create') for a in \"$@\"; do printf '%s\\n--\\n' \"$a\"; done > '{args}'; echo 'Creating…'; echo 'https://host/pr/13'; {create} ;;\nesac\n",
                log = self.log.display(),
                args = self.path("create").display(),
            ),
        );
    }

    /// The fake `cardinal`: `foo` merge pending on `branch`, `bar` ready.
    fn cardinal(&self, branch: &str) {
        let claim = foo(branch);
        executable(
            &self.path("cardinal"),
            &format!(
                "#!/bin/sh\ncase \"$1 $2\" in\n  'run next-issue') printf '%s\\n' '{{\"version\":1,\"next\":\"bar\",\"issues\":[{BAR},{claim}]}}'; exit 0 ;;\nesac\necho \"bad call: $*\" >&2; exit 9\n"
            ),
        );
    }

    /// `cardinal-ui <args>` run in the linked worktree: exit code, stdout, stderr.
    fn ui(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_cardinal-ui"))
            .env("CARDINAL_UI_GH", self.path("gh"))
            .env("CARDINAL_UI_CARDINAL", self.path("cardinal"))
            .args(args)
            .current_dir(&self.ws)
            .env_remove("ZELLIJ")
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// The branches of the remote.
    fn remote_branches(&self) -> String {
        git(&self.remote, &["branch", "--format=%(refname:short)"])
    }

    fn log(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap()
    }

    /// The arguments of `gh pr create`, one per item.
    fn created(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.path("create")).unwrap();
        text.split("\n--\n")
            .filter(|a| !a.is_empty())
            .map(str::to_string)
            .collect()
    }
}

// spec: SUO-H1, SUO-2, SUO-3, STU-3
#[test]
fn a_closed_branch_with_no_pull_request_is_pushed_and_its_pull_request_opened() {
    let p = project();
    let (code, out, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(
        out.trim(),
        "pushed foo to origin; opened https://host/pr/13"
    );
    assert!(
        p.remote_branches().contains("foo"),
        "{}",
        p.remote_branches()
    );
    assert_eq!(
        git(&p.remote, &["rev-parse", "foo"]),
        git(&p.repo, &["rev-parse", "foo"])
    );
    assert_eq!(
        git(&p.repo, &["rev-parse", "--abbrev-ref", "foo@{upstream}"]),
        "origin/foo"
    );
    assert_eq!(
        p.created(),
        [
            "pr",
            "create",
            "--base",
            "trunk",
            "--head",
            "foo",
            "--title",
            "Foo the bar",
            "--body",
            "- done: the first thing.\n\n- done: the second thing,\n  over two lines.",
        ]
    );
    assert_eq!(p.log(), "gh pr list\ngh pr create\n");
}

// spec: SUO-2
#[test]
fn an_issue_no_merge_pending_claim_takes_pushes_nothing() {
    let p = project();
    let (code, _, err) = p.ui(&["--open-pr", "bar"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("bar: not merge pending"), "{err}");
    assert_eq!(p.log(), "");
    assert!(!p.remote_branches().contains("foo"));
}

// spec: SUO-2
#[test]
fn a_branch_that_lacks_the_close_pushes_nothing() {
    let p = project();
    git(&p.repo, &["branch", "-q", "open", "trunk"]);
    p.cardinal("open");
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("open does not hold the close of foo: commit it first"),
        "{err}"
    );
    assert_eq!(p.log(), "");
}

// spec: SUO-2
#[test]
fn a_detached_main_worktree_pushes_nothing() {
    let p = project();
    git(&p.repo, &["checkout", "-q", "--detach"]);
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("main worktree not on a branch"), "{err}");
    assert_eq!(p.log(), "");
}

// spec: SUO-2
#[test]
fn a_trunk_that_tracks_no_remote_branch_pushes_nothing() {
    let p = project();
    git(&p.repo, &["branch", "-q", "--unset-upstream", "trunk"]);
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("trunk tracks no remote branch: set its upstream first"),
        "{err}"
    );
    assert_eq!(p.log(), "");
    assert!(!p.remote_branches().contains("foo"));
}

// spec: SUO-2
#[test]
fn a_branch_behind_the_upstream_of_the_trunk_pushes_nothing() {
    let p = project();
    git(
        &p.repo,
        &["commit", "-qm", "later", "--allow-empty", "--no-verify"],
    );
    git(&p.repo, &["push", "-q", "origin", "trunk"]);
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains(
            "origin/trunk has commits foo lacks: rebase it first (cardinal run rebase-issue foo)"
        ),
        "{err}"
    );
    assert_eq!(p.log(), "");
    assert!(!p.remote_branches().contains("foo"));
}

// spec: SUO-2
#[test]
fn a_pull_request_open_or_merged_refuses_and_a_closed_one_opens_another() {
    let p = project();
    for state in ["OPEN", "MERGED"] {
        p.gh(
            &format!("echo '[{{\"number\":12,\"state\":\"{state}\"}}]'"),
            "exit 0",
        );
        let (code, _, err) = p.ui(&["--open-pr", "foo"]);
        assert_eq!(code, Some(1));
        let shown = state.to_lowercase();
        assert!(
            err.contains(&format!("foo: pull request #12 {shown} already")),
            "{err}"
        );
        assert!(!p.remote_branches().contains("foo"));
    }
    p.gh("echo '[{\"number\":12,\"state\":\"CLOSED\"}]'", "exit 0");
    let (code, out, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("opened https://host/pr/13"), "{out}");
}

// spec: SUO-2
#[test]
fn a_gh_that_cannot_list_pushes_nothing() {
    let p = project();
    p.gh("echo 'not logged in' >&2; exit 1", "exit 0");
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("gh cannot list the pull requests of foo: gh pr list: exit 1: not logged in"),
        "{err}"
    );
    assert!(!p.remote_branches().contains("foo"));
}

// spec: SUO-3
#[test]
fn a_push_the_remote_refuses_opens_no_pull_request() {
    let p = project();
    git(
        &p.repo,
        &["remote", "set-url", "origin", "/nowhere/remote.git"],
    );
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("git push"), "{err}");
    assert_eq!(p.log(), "gh pr list\n");
}

// spec: SUO-3
#[test]
fn a_failed_gh_pr_create_is_named_after_the_push() {
    let p = project();
    p.gh("echo '[]'", "echo 'no permission' >&2; exit 1");
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("pushed foo to origin; gh pr create: exit 1: no permission"),
        "{err}"
    );
    assert!(p.remote_branches().contains("foo"));
}

// spec: SUO-3
#[test]
fn a_push_the_remote_rejects_names_why() {
    let p = project();
    // the remote already holds another `foo`, as a branch pushed then rebased
    git(&p.repo, &["branch", "-q", "other", "trunk"]);
    git(&p.repo, &["push", "-q", "origin", "other:foo"]);
    git(
        &p.repo,
        &["commit", "-qm", "x", "--allow-empty", "--no-verify"],
    );
    git(&p.repo, &["push", "-q", "-f", "origin", "trunk:foo"]);
    git(&p.repo, &["reset", "-q", "--hard", "HEAD~1"]);
    let (code, _, err) = p.ui(&["--open-pr", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("git push") && err.contains("(non-fast-forward)"),
        "{err}"
    );
    assert_eq!(p.log(), "gh pr list\n");
}
