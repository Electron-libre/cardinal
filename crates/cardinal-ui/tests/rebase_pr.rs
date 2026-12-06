//! Behavior test for `cardinal-ui --rebase <stem>` on an issue whose pull request is in conflict with its base (SUM-9),
//! against a throwaway repository whose trunk tracks `origin/trunk` of a local bare remote, the branch `foo` pushed
//! from its linked worktree, a fake `gh`, a fake `cardinal` whose `rebase-issue` logs how it was called, and a process
//! standing for the session of that worktree.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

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

fn alive(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

/// Waits a little for `pid` to end, as the reaper thread may lag behind the exit of `cardinal-ui`.
fn ended(pid: u32) -> bool {
    let start = Instant::now();
    while alive(pid) && start.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(20));
    }
    !alive(pid)
}

const BAR: &str =
    r#"{"stem":"bar","priority":"high","milestone":null,"state":"ready","taken":null}"#;
const FOO: &str = r#"{"stem":"foo","priority":"high","milestone":null,"state":"ready","taken":{"by":"claim","state":"merge pending","worktree":"WS","branch":"foo","session_alive":false}}"#;

/// The lines a successful `rebase-issue --push` prints (RBI-8).
const REBASED: &str =
    "echo 'settled ROADMAP.md'; echo 'rebased foo onto origin/trunk'; echo 'pushed foo to origin/foo'; exit 0";

/// The main worktree `repo` on `trunk`, tracking `origin/trunk` of the bare remote, which the clone `host` moved on
/// after `repo` last fetched; the linked worktree `ws` on `foo`, pushed; the log of the fakes, the session's process.
struct Project {
    root: tempfile::TempDir,
    repo: PathBuf,
    ws: PathBuf,
    log: PathBuf,
    /// The commit the host added to `trunk`.
    moved: String,
    session: Option<u32>,
}

impl Drop for Project {
    fn drop(&mut self) {
        if let Some(pid) = self.session {
            let _ = Command::new("kill")
                .args(["-9", &pid.to_string()])
                .stderr(std::process::Stdio::null())
                .status();
        }
    }
}

/// The project, its pull request `#12` open with `mergeable` `mergeable`, in a project whose `merge_back` is
/// `merge_back`, its `rebase-issue` running `rebase`.
fn project(mergeable: &str, merge_back: &str, rebase: &str) -> Project {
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
    std::fs::write(ws.join("work"), "w\n").unwrap();
    git(&ws, &["add", "work"]);
    git(&ws, &["commit", "-qm", "work", "--no-verify"]);
    git(&ws, &["push", "-q", "-u", "origin", "foo"]);
    let host = root.path().join("host");
    git(
        root.path(),
        &["clone", "-q", remote.to_str().unwrap(), "host"],
    );
    std::fs::write(host.join("other"), "o\n").unwrap();
    git(&host, &["add", "other"]);
    git(&host, &["commit", "-qm", "other", "--no-verify"]);
    git(&host, &["push", "-q", "origin", "trunk"]);
    let moved = git(&host, &["rev-parse", "HEAD"]);
    let log = root.path().join("log");
    std::fs::write(&log, "").unwrap();
    let p = Project {
        repo: std::fs::canonicalize(repo).unwrap(),
        ws: std::fs::canonicalize(ws).unwrap(),
        log,
        moved,
        root,
        session: None,
    };
    p.gh(&format!(
        r#"echo '[{{"number":12,"state":"OPEN","url":"u","statusCheckRollup":[],"mergeable":"{mergeable}","headRefOid":"abc","baseRefName":"trunk"}}]'"#
    ));
    p.cardinal(merge_back, rebase);
    p
}

impl Project {
    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// The fake `gh`, running `body`.
    fn gh(&self, body: &str) {
        executable(&self.path("gh"), &format!("#!/bin/sh\n{body}\n"));
    }

    /// The fake `cardinal`: `foo` merge pending, the field `merge_back` of its document `merge_back`; its
    /// `rebase-issue` logs its arguments, its directory, the commit of its `--onto` there and the variables that keep
    /// git from prompting, then runs `rebase`.
    fn cardinal(&self, merge_back: &str, rebase: &str) {
        executable(
            &self.path("cardinal"),
            &format!(
                "#!/bin/sh\ncase \"$1 $2\" in\n  'run next-issue') printf '%s\\n' '{{\"version\":1,\"next\":\"bar\",\"merge_back\":\"{merge_back}\",\"issues\":[{BAR},{FOO}]}}'; exit 0 ;;\n  'run rebase-issue') shift 2; echo \"rebase-issue $* in $(pwd) at $(git rev-parse $3) prompt=$GIT_TERMINAL_PROMPT ssh=$GIT_SSH_COMMAND\" >> '{log}'; {rebase} ;;\nesac\necho \"bad call: $*\" >&2; exit 9\n",
                log = self.log.display()
            ),
        );
    }

    fn git_path(&self, name: &str) -> PathBuf {
        PathBuf::from(git(
            &self.ws,
            &["rev-parse", "--path-format=absolute", "--git-path", name],
        ))
    }

    /// Starts the process of the session `s1` and writes the lock of `ws` naming it, with a wait mark when `waiting`.
    fn session(&mut self, waiting: bool) -> u32 {
        let mut child: Child = Command::new("sh")
            .args(["-c", "exec sleep 60"])
            .spawn()
            .unwrap();
        let pid = child.id();
        // reaped at once, so `kill -0` no longer sees it once it ended
        std::thread::spawn(move || child.wait());
        self.session = Some(pid);
        std::fs::write(
            self.git_path("cardinal-session"),
            format!("session s1\npid {pid}\n"),
        )
        .unwrap();
        if waiting {
            std::fs::write(
                self.git_path("cardinal-waiting"),
                "session s1\nsince 1\nreason stop\n",
            )
            .unwrap();
        }
        pid
    }

    /// `cardinal-ui --rebase <stem>` run in the main worktree, outside zellij: exit code, stdout, stderr.
    fn rebase(&self, stem: &str) -> (Option<i32>, String, String) {
        self.rebase_in(stem, false)
    }

    /// `cardinal-ui --rebase <stem>` run in the main worktree, in a zellij session whose fake `zellij` lists the
    /// panes `panes` when `zellij`.
    fn rebase_in(&self, stem: &str, zellij: bool) -> (Option<i32>, String, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cardinal-ui"));
        cmd.args(["--rebase", stem])
            .current_dir(&self.repo)
            .env("CARDINAL_UI_GH", self.path("gh"))
            .env("CARDINAL_UI_CARDINAL", self.path("cardinal"))
            .env("CARDINAL_UI_ZELLIJ", self.path("zellij"))
            .env_remove("GIT_SSH_COMMAND");
        if zellij {
            cmd.env("ZELLIJ", "0");
        } else {
            cmd.env_remove("ZELLIJ");
        }
        let out = cmd.output().unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// The fake `zellij`, listing the panes `panes` and logging any other call.
    fn zellij(&self, panes: &str) {
        executable(
            &self.path("zellij"),
            &format!(
                "#!/bin/sh\ncase \"$2\" in\n  list-panes) echo '{panes}'; exit 0 ;;\nesac\necho \"zellij $*\" >> '{log}'\nexit 9\n",
                log = self.log.display()
            ),
        );
    }

    fn log(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap()
    }

    /// The commit `origin/trunk` points at in the main worktree.
    fn origin_trunk(&self) -> String {
        git(&self.repo, &["rev-parse", "origin/trunk"])
    }
}

// spec: SUM-9
#[test]
fn a_conflicting_pull_request_is_rebased_onto_its_fetched_base_and_pushed_from_its_worktree() {
    let p = project("CONFLICTING", "pull-request", REBASED);
    let (code, out, err) = p.rebase("foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(
        out.trim(),
        "settled ROADMAP.md; rebased foo onto origin/trunk; pushed foo to origin/foo"
    );
    // the base fetched first, then the rebase run in the worktree of the branch, git asking for nothing
    assert_eq!(
        p.log(),
        format!(
            "rebase-issue foo --onto origin/trunk --push in {} at {} prompt=0 ssh=ssh -o BatchMode=yes -o ConnectTimeout=10\n",
            p.ws.display(),
            p.moved
        )
    );
}

// spec: SUM-9
#[test]
fn a_conflict_the_tool_cannot_settle_is_handed_to_the_merge_skill() {
    let p = project(
        "CONFLICTING",
        "pull-request",
        "echo 'foo: conflict in README.md: rebase aborted, settle it in ws' >&2; exit 1",
    );
    let (code, _, err) = p.rebase("foo");
    assert_eq!(code, Some(1));
    assert_eq!(
        err.trim(),
        "cardinal-ui: foo: conflict in README.md: rebase aborted, settle it in ws; /merge-pull-request foo settles it (f)"
    );
}

// spec: SUM-9
#[test]
fn a_pull_request_not_in_conflict_or_not_read_or_a_local_merge_back_rebases_nothing() {
    let before = |p: &Project| p.origin_trunk();
    for (mergeable, merge_back, gh_fails, line) in [
        (
            "UNKNOWN",
            "pull-request",
            false,
            "foo: pull request #12 is not in conflict",
        ),
        (
            "MERGEABLE",
            "pull-request",
            false,
            "foo: pull request #12 is not in conflict",
        ),
        (
            "CONFLICTING",
            "local",
            false,
            r#"foo: the rebase of a pull request needs merge_back "pull-request""#,
        ),
        (
            "CONFLICTING",
            "pull-request",
            true,
            "foo: no pull request read for foo",
        ),
    ] {
        let p = project(mergeable, merge_back, REBASED);
        if gh_fails {
            p.gh("echo 'not logged in' >&2; exit 1");
        }
        let fetched = before(&p);
        let (code, _, err) = p.rebase("foo");
        assert_eq!(code, Some(1), "{line}");
        assert_eq!(err.trim(), format!("cardinal-ui: {line}"));
        assert_eq!(p.log(), "", "no rebase: {line}");
        assert_eq!(p.origin_trunk(), fetched, "no fetch: {line}");
    }
    let p = project("CONFLICTING", "pull-request", REBASED);
    let (code, _, err) = p.rebase("bar");
    assert_eq!(code, Some(1));
    assert_eq!(err.trim(), "cardinal-ui: bar: not merge pending");
}

// spec: SUM-9
#[test]
fn a_trunk_that_tracks_no_remote_branch_fetches_nothing() {
    let p = project("CONFLICTING", "pull-request", REBASED);
    git(&p.repo, &["branch", "-q", "--unset-upstream", "trunk"]);
    let (code, _, err) = p.rebase("foo");
    assert_eq!(code, Some(1));
    assert_eq!(
        err.trim(),
        "cardinal-ui: trunk tracks no remote branch: set its upstream first"
    );
    assert_eq!(p.log(), "");
}

// spec: SUM-9
#[test]
fn a_waiting_session_ends_before_the_rebase_and_one_at_work_is_left_alone() {
    let mut p = project("CONFLICTING", "pull-request", REBASED);
    let pid = p.session(true);
    let (code, out, err) = p.rebase("foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(ended(pid), "the waiting session ended");
    assert_eq!(
        out.trim(),
        "ended session s1; settled ROADMAP.md; rebased foo onto origin/trunk; pushed foo to origin/foo"
    );
    let mut p = project("CONFLICTING", "pull-request", REBASED);
    let pid = p.session(false);
    let (code, _, err) = p.rebase("foo");
    assert_eq!(code, Some(1));
    assert_eq!(
        err.trim(),
        format!("cardinal-ui: session s1 works in {}", p.ws.display())
    );
    assert!(alive(pid), "the session at work still runs");
    assert_eq!(p.log(), "");
}

// spec: SUM-9
#[test]
fn the_base_of_the_pull_request_is_fetched_whatever_the_refspec_of_the_remote() {
    let p = project("CONFLICTING", "pull-request", REBASED);
    p.gh(r#"echo '[{"number":12,"state":"OPEN","url":"u","statusCheckRollup":[],"mergeable":"CONFLICTING","headRefOid":"abc","baseRefName":"release"}]'"#);
    let host = p.path("host");
    git(&host, &["push", "-q", "origin", "trunk:release"]);
    // a clone of one branch fetches only it
    git(
        &p.repo,
        &[
            "config",
            "remote.origin.fetch",
            "+refs/heads/trunk:refs/remotes/origin/trunk",
        ],
    );
    let (code, out, err) = p.rebase("foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        p.log().starts_with(&format!(
            "rebase-issue foo --onto origin/release --push in {} at {} ",
            p.ws.display(),
            p.moved
        )),
        "{}",
        p.log()
    );
}

// spec: SUM-9
#[test]
fn a_waiting_session_in_a_dirty_worktree_is_left_and_the_worktree_named() {
    let mut p = project("CONFLICTING", "pull-request", REBASED);
    let pid = p.session(true);
    std::fs::write(p.ws.join("untracked"), "u\n").unwrap();
    let (code, _, err) = p.rebase("foo");
    assert_eq!(code, Some(1));
    assert_eq!(
        err.trim(),
        format!(
            "cardinal-ui: worktree {} has uncommitted changes or untracked files",
            p.ws.display()
        )
    );
    assert!(alive(pid));
    assert_eq!(p.log(), "");
}

// spec: SUM-9
#[test]
fn a_merge_or_review_session_open_on_the_issue_is_never_ended_by_the_rebase() {
    for (tab, message) in [
        ("merge-foo", "/merge-pull-request foo"),
        ("review-foo", "/review-pull-request foo"),
    ] {
        let mut p = project("CONFLICTING", "pull-request", REBASED);
        let pid = p.session(true);
        p.zellij(&format!(
            r#"[{{"id":8,"is_plugin":false,"tab_id":5,"tab_name":"{tab}","terminal_command":"claude {message}"}}]"#
        ));
        let (code, _, err) = p.rebase_in("foo", true);
        assert_eq!(code, Some(1), "{tab}");
        assert!(
            err.contains(&format!("a tab {tab} is already open")),
            "{err}"
        );
        assert!(alive(pid), "{tab}: the session still runs");
        assert_eq!(p.log(), "", "{tab}: nothing closed, nothing rebased");
    }
}
