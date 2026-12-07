//! Behavior test for `cardinal-ui --merge <stem>` on an issue whose pull request was merged on the host (SUM-5),
//! against a throwaway repository whose trunk tracks `origin/trunk` of a local bare remote, a fake `gh` and a fake
//! `cardinal` that logs its calls.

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
const FOO: &str = r#"{"stem":"foo","priority":"high","milestone":null,"state":"ready","taken":{"by":"claim","state":"merge pending","worktree":"WS","branch":"foo","session_alive":false}}"#;

/// The main worktree `repo` on `trunk`, tracking `origin/trunk` of the bare `remote`; the linked worktree `ws` on
/// `foo`, which holds the close of `foo` and is pushed; the clone `host` that merges on the remote.
struct Project {
    root: tempfile::TempDir,
    repo: PathBuf,
    ws: PathBuf,
    host: PathBuf,
    log: PathBuf,
}

fn project(state: &str) -> Project {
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
    std::fs::write(ws.join("work"), "w\n").unwrap();
    git(&ws, &["add", "work"]);
    git(&ws, &["commit", "-qm", "work", "--no-verify"]);
    std::fs::write(ws.join("issues/done/foo.md"), "closed\n").unwrap();
    git(&ws, &["add", "issues/done/foo.md"]);
    git(&ws, &["commit", "-qm", "close foo", "--no-verify"]);
    git(&ws, &["push", "-q", "origin", "foo"]);
    let host = root.path().join("host");
    git(
        root.path(),
        &["clone", "-q", remote.to_str().unwrap(), "host"],
    );
    let log = root.path().join("log");
    std::fs::write(&log, "").unwrap();
    let p = Project {
        repo: std::fs::canonicalize(repo).unwrap(),
        ws: std::fs::canonicalize(ws).unwrap(),
        host,
        log,
        root,
    };
    p.gh(state);
    p.cardinal("exit 0");
    p
}

impl Project {
    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// The fake `gh`: the pull request `#12` of `foo` in the state `state`.
    fn gh(&self, state: &str) {
        executable(
            &self.path("gh"),
            &format!(
                "#!/bin/sh\necho \"gh $*\" >> '{}'\necho '[{{\"number\":12,\"state\":\"{state}\"}}]'\n",
                self.log.display()
            ),
        );
    }

    /// The fake `gh` listing the pull request `#12` open, its checks `rollup` (SUQ-10).
    fn gh_open(&self, rollup: &str) {
        self.gh(&format!(r#"OPEN","statusCheckRollup":[{rollup}],"url":"u"#));
    }

    /// The fake `cardinal` of a project that merges back by pull request.
    fn cardinal(&self, check: &str) {
        self.cardinal_merging(check, r#""merge_back":"pull-request","#);
    }

    /// The fake `cardinal`: `foo` merge pending while the trunk lacks its close (CLM-6), the field `merge_back` of
    /// its document `merge_back` (with its comma, or empty); `check` logs its directory then runs `check`;
    /// `worktree release` logs its path.
    fn cardinal_merging(&self, check: &str, merge_back: &str) {
        executable(
            &self.path("cardinal"),
            &format!(
                "#!/bin/sh\ncase \"$1 $2\" in\n  'run next-issue') if git cat-file -e trunk:issues/done/foo.md 2>/dev/null; then printf '%s\\n' '{{\"version\":1,\"next\":\"bar\",{merge_back}\"issues\":[{BAR}]}}'; else printf '%s\\n' '{{\"version\":1,\"next\":\"bar\",{merge_back}\"issues\":[{BAR},{FOO}]}}'; fi; exit 0 ;;\n  'run worktree') echo \"worktree $3 $4\" >> '{log}'; exit 0 ;;\n  'check ') echo \"check in $(pwd)\" >> '{log}'; {check} ;;\nesac\necho \"bad call: $*\" >&2; exit 9\n",
                log = self.log.display()
            ),
        );
    }

    /// The host squashes `foo` into one commit on the remote trunk, after a commit of its own.
    fn squash_on_host(&self) {
        let host = &self.host;
        std::fs::write(host.join("other"), "o\n").unwrap();
        git(host, &["add", "other"]);
        git(host, &["commit", "-qm", "other", "--no-verify"]);
        git(host, &["merge", "-q", "--squash", "origin/foo"]);
        git(host, &["commit", "-qm", "foo (#12)", "--no-verify"]);
        git(host, &["push", "-q", "origin", "trunk"]);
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

    fn rev(&self, rev: &str) -> String {
        git(&self.repo, &["rev-parse", rev])
    }

    fn host_trunk(&self) -> String {
        git(&self.host, &["rev-parse", "trunk"])
    }

    fn log(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap()
    }
}

// spec: SUM-H4, SUM-1, SUM-5, STU-3
#[test]
fn a_pull_request_merged_on_the_host_pulls_the_trunk_then_the_end_closes_the_worktree() {
    let p = project("MERGED");
    p.squash_on_host();
    let (code, out, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.contains("pulled foo (pr #12) into trunk from origin/trunk"),
        "{out}"
    );
    assert_eq!(p.rev("trunk"), p.host_trunk(), "the trunk is the remote's");
    assert!(p.repo.join("issues/done/foo.md").is_file());
    assert_eq!(git(&p.repo, &["status", "--porcelain"]), "");
    let log = p.log();
    assert!(
        log.starts_with("gh pr list --head foo ")
            && log.ends_with(&format!("check in {}\n", p.repo.display())),
        "{log}"
    );
    // the end the key `f` chains (SUE-1): the squashed branch is merged (SUE-3)
    let (code, out, err) = p.ui_in_main(&["--end", "foo"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        p.log()
            .ends_with(&format!("worktree release {}\n", p.ws.display())),
        "{}",
        p.log()
    );
}

impl Project {
    /// `cardinal-ui <args>` run in the main worktree.
    fn ui_in_main(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_cardinal-ui"))
            .env("CARDINAL_UI_GH", self.path("gh"))
            .env("CARDINAL_UI_CARDINAL", self.path("cardinal"))
            .args(args)
            .current_dir(&self.repo)
            .env_remove("ZELLIJ")
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}

// spec: SUM-5
#[test]
fn a_trunk_that_tracks_no_remote_branch_fetches_nothing() {
    let p = project("MERGED");
    p.squash_on_host();
    git(&p.repo, &["branch", "-q", "--unset-upstream", "trunk"]);
    let (before, remote) = (p.rev("trunk"), p.rev("origin/trunk"));
    let (code, _, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("trunk tracks no remote branch: set its upstream first"),
        "{err}"
    );
    assert_eq!(p.rev("trunk"), before);
    assert_eq!(p.rev("origin/trunk"), remote, "no fetch");
}

// spec: SUM-5
#[test]
fn a_trunk_with_commits_the_remote_lacks_is_not_pulled() {
    let p = project("MERGED");
    p.squash_on_host();
    git(
        &p.repo,
        &["commit", "-qm", "local", "--allow-empty", "--no-verify"],
    );
    let before = p.rev("trunk");
    let (code, _, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("trunk has commits origin/trunk lacks: push or drop them first"),
        "{err}"
    );
    assert_eq!(p.rev("trunk"), before);
}

// spec: SUM-5
#[test]
fn a_remote_trunk_without_the_close_is_not_pulled() {
    let p = project("MERGED");
    let before = p.rev("trunk");
    let (code, _, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("origin/trunk does not hold the close of foo"),
        "{err}"
    );
    assert_eq!(p.rev("trunk"), before);
}

// spec: SUM-5
#[test]
fn a_failing_check_keeps_the_pull() {
    let p = project("MERGED");
    p.squash_on_host();
    p.cardinal("echo 'boom' >&2; exit 1");
    let (code, _, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains(
            "pulled foo (pr #12) into trunk from origin/trunk; cardinal check: exit 1: boom"
        ),
        "{err}"
    );
    assert_eq!(p.rev("trunk"), p.host_trunk());
}

// spec: SUM-5, SUM-6
#[test]
fn an_open_pull_request_of_a_local_project_merges_the_branch_and_fetches_nothing() {
    let p = project("OPEN");
    p.cardinal_merging("exit 0", r#""merge_back":"local","#);
    p.squash_on_host();
    let remote = p.rev("origin/trunk");
    let (code, out, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("merged foo (foo) into trunk"), "{out}");
    assert_eq!(p.rev("trunk"), p.rev("foo"));
    assert_eq!(p.rev("origin/trunk"), remote, "no fetch");
}

// spec: SUM-5
#[test]
fn a_branch_with_commits_after_its_merged_pull_request_is_not_pulled() {
    let p = project("MERGED");
    p.squash_on_host();
    std::fs::write(p.ws.join("late"), "l\n").unwrap();
    git(&p.ws, &["add", "late"]);
    git(&p.ws, &["commit", "-qm", "late", "--no-verify"]);
    let before = p.rev("trunk");
    let (code, _, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains(
            "foo has commits origin/trunk lacks: push them and merge them on the host first"
        ),
        "{err}"
    );
    assert_eq!(p.rev("trunk"), before);
}

/// Runs `cardinal-ui --merge foo` and checks it refused with `line`, fetching nothing and leaving the trunk.
fn refused(p: &Project, line: &str) {
    let (before, remote) = (p.rev("trunk"), p.rev("origin/trunk"));
    let (code, out, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains(line), "{err}");
    assert_eq!(p.rev("trunk"), before, "the trunk is unchanged");
    assert_eq!(p.rev("origin/trunk"), remote, "no fetch");
    assert!(!p.log().contains("check in"), "{}", p.log());
}

// spec: SUM-6
#[test]
fn an_open_pull_request_not_ready_or_a_closed_one_merges_nothing() {
    let p = project("OPEN");
    p.squash_on_host();
    p.gh_open(r#"{"status":"IN_PROGRESS","conclusion":""}"#);
    refused(
        &p,
        "foo: pull request #12 open, pipeline pending: wait for its checks",
    );
    p.gh_open(r#"{"status":"COMPLETED","conclusion":"FAILURE"}"#);
    refused(
        &p,
        "foo: pull request #12 open, checks failed: fix them first (/review-pull-request in its worktree, w in zellij)",
    );
    p.gh("CLOSED");
    refused(&p, "foo: pull request #12 closed: open a new one (u)");
}

// spec: SUM-6
#[test]
fn no_pull_request_read_and_no_merge_back_of_an_older_cardinal_merges_nothing() {
    let p = project("OPEN");
    p.cardinal_merging("exit 0", "");
    executable(
        &p.path("gh"),
        "#!/bin/sh\necho 'not logged in' >&2\nexit 1\n",
    );
    refused(&p, "foo: no pull request read for foo: open it first (u)");
}

// spec: SUM-6
#[test]
fn no_merge_back_of_an_older_cardinal_reads_the_one_of_the_config() {
    let p = project("OPEN");
    p.cardinal_merging("exit 0", "");
    std::fs::create_dir_all(p.ws.join(".claude")).unwrap();
    let config = p.ws.join(".claude/cardinal.toml");
    std::fs::write(&config, "[project]\nmerge_back = 1\n").unwrap();
    refused(
        &p,
        "merge_back of .claude/cardinal.toml is not a string, or the file cannot be read",
    );
    std::fs::write(&config, "[project]\nmerge_back = \"local\"\n").unwrap();
    let (code, out, err) = p.ui(&["--merge", "foo"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("merged foo (foo) into trunk"), "{out}");
    assert_eq!(p.rev("trunk"), p.rev("foo"));
}

// spec: SUM-6
#[test]
fn an_unknown_merge_back_merges_nothing() {
    let p = project("MERGED");
    p.squash_on_host();
    p.cardinal_merging("exit 0", r#""merge_back":"squash","#);
    refused(
        &p,
        r#"merge_back "squash" of .claude/cardinal.toml is neither "local" nor "pull-request""#,
    );
    p.cardinal_merging("exit 0", r#""merge_back":null,"#);
    refused(
        &p,
        "merge_back of .claude/cardinal.toml is not a string, or the file cannot be read",
    );
}
