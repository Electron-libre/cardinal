//! Behavior test for `cardinal-ui --review <stem>` (SUR-2, SUR-3, SUR-4), against a throwaway repository whose issue
//! `foo` was closed on the branch `foo` of a linked worktree, a process standing for its session, a fake `gh` whose
//! list of pull requests each test writes, a fake `zellij` and a fake `cardinal`, each logging its calls.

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

fn executable(path: &Path, body: &str) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

const SKILL: &str = ".claude/skills/review-pull-request/SKILL.md";

const MERGE_SKILL: &str = ".claude/skills/merge-pull-request/SKILL.md";

const BAR: &str =
    r#"{"stem":"bar","priority":"high","milestone":null,"state":"ready","taken":null}"#;

/// The issue `foo` taken by a claim `merge pending` on `branch`.
fn foo(branch: &str) -> String {
    format!(
        r#"{{"stem":"foo","priority":"high","milestone":null,"state":"ready","taken":{{"by":"claim","state":"merge pending","worktree":"WS","branch":"{branch}","session_alive":true}}}}"#
    )
}

/// The main worktree `repo` on `trunk`, the linked worktree `ws` on `foo` holding the skill, the fakes and the log of
/// their calls, and the process of the session when one runs.
struct Project {
    root: tempfile::TempDir,
    repo: PathBuf,
    ws: PathBuf,
    log: PathBuf,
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

/// The project, the claim of `foo` on the branch `branch`, its pull request `#12` open.
fn project(branch: &str) -> Project {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    std::fs::create_dir_all(repo.join(".claude/skills/review-pull-request")).unwrap();
    std::fs::create_dir_all(repo.join(".claude/skills/merge-pull-request")).unwrap();
    git(&repo, &["init", "-q", "-b", "trunk", "."]);
    std::fs::write(repo.join(SKILL), "skill\n").unwrap();
    std::fs::write(repo.join(MERGE_SKILL), "skill\n").unwrap();
    git(&repo, &["add", SKILL, MERGE_SKILL]);
    git(&repo, &["commit", "-qm", "init", "--no-verify"]);
    let ws = root.path().join("ws");
    git(
        &repo,
        &["worktree", "add", "-q", "-b", "foo", ws.to_str().unwrap()],
    );
    let log = root.path().join("log");
    std::fs::write(&log, "").unwrap();
    let p = Project {
        repo: std::fs::canonicalize(repo).unwrap(),
        ws: std::fs::canonicalize(ws).unwrap(),
        log,
        root,
        session: None,
    };
    p.fakes(branch);
    p.pulls(r#"[{"number":12,"state":"OPEN"}]"#, 0);
    p
}

impl Project {
    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// The fake `zellij`, listing the panes of the file `panes`, a close sending `SIGHUP` to the session, a
    /// `new-tab` exiting with the code of the file `new-tab-code` when there is one; the fake `gh`, printing the file
    /// `pulls` and exiting with the code of `gh-code`; the fake `cardinal`, listing `bar` and `foo`. Each logs its
    /// arguments one per bracket.
    fn fakes(&self, branch: &str) {
        let log = self.log.display();
        let logged = format!("for a; do printf '[%s]' \"$a\" >> '{log}'; done; echo >> '{log}'");
        executable(
            &self.path("zellij"),
            &format!(
                "#!/bin/sh\nprintf zellij >> '{log}'; {logged}\ncase \"$2\" in\n  list-panes) cat '{panes}'; exit 0 ;;\n  close-tab-by-id|close-pane) echo '[]' > '{panes}'; [ -f '{pid}' ] && kill -HUP $(cat '{pid}'); exit 0 ;;\n  new-tab) [ -f '{code}' ] && {{ echo 'no session' >&2; exit $(cat '{code}'); }}; exit 0 ;;\nesac\nexit 9\n",
                panes = self.path("panes").display(),
                pid = self.path("pid").display(),
                code = self.path("new-tab-code").display(),
            ),
        );
        std::fs::write(self.path("panes"), "[]").unwrap();
        executable(
            &self.path("gh"),
            &format!(
                "#!/bin/sh\nprintf gh >> '{log}'; {logged}\ncat '{pulls}'; exit $(cat '{code}')\n",
                pulls = self.path("pulls").display(),
                code = self.path("gh-code").display(),
            ),
        );
        executable(
            &self.path("cardinal"),
            &format!(
                "#!/bin/sh\ncase \"$1 $2\" in\n  'run next-issue') printf '%s\\n' '{{\"version\":1,\"next\":\"bar\",\"issues\":[{BAR},{foo}]}}'; exit 0 ;;\n  'run roadmap') echo '{{\"version\":1,\"milestones\":[]}}'; exit 0 ;;\nesac\necho \"bad call: $*\" >&2; exit 9\n",
                foo = foo(branch),
            ),
        );
    }

    /// The list the fake `gh` prints, and its exit code.
    fn pulls(&self, list: &str, code: i32) {
        std::fs::write(self.path("pulls"), list).unwrap();
        std::fs::write(self.path("gh-code"), code.to_string()).unwrap();
    }

    fn panes(&self, panes: &str) {
        std::fs::write(self.path("panes"), panes).unwrap();
    }

    fn git_path(&self, name: &str) -> PathBuf {
        PathBuf::from(git(
            &self.ws,
            &["rev-parse", "--path-format=absolute", "--git-path", name],
        ))
    }

    /// Starts the process of the session `s1`, ignoring `SIGHUP` when `deaf`, and writes the lock of `ws` naming it,
    /// with a wait mark naming it when `waiting`.
    fn session(&mut self, waiting: bool, deaf: bool) -> u32 {
        let script = if deaf {
            "trap '' HUP; exec sleep 60"
        } else {
            "exec sleep 60"
        };
        let mut child: Child = Command::new("sh").args(["-c", script]).spawn().unwrap();
        let pid = child.id();
        std::thread::spawn(move || child.wait());
        self.session = Some(pid);
        std::fs::write(self.path("pid"), pid.to_string()).unwrap();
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

    /// `cardinal-ui --review <stem>` run in the main worktree, in a zellij session when `zellij`.
    fn review(&self, stem: &str, zellij: bool) -> (Option<i32>, String, String) {
        self.ui("--review", stem, zellij)
    }

    /// `cardinal-ui --merge <stem>` run in the main worktree, in a zellij session when `zellij` (SUM-7).
    fn merge(&self, stem: &str, zellij: bool) -> (Option<i32>, String, String) {
        self.ui("--merge", stem, zellij)
    }

    /// `cardinal-ui <option> <stem>` run in the main worktree, in a zellij session when `zellij`.
    fn ui(&self, option: &str, stem: &str, zellij: bool) -> (Option<i32>, String, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cardinal-ui"));
        cmd.args([option, stem])
            .current_dir(&self.repo)
            .env("CARDINAL_UI_GH", self.path("gh"))
            .env("CARDINAL_UI_CARDINAL", self.path("cardinal"))
            .env("CARDINAL_UI_ZELLIJ", self.path("zellij"));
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

    fn log(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap()
    }

    /// The line the fake `zellij` logs for the tab of SUM-7.
    fn merge_tab(&self) -> String {
        format!(
            "zellij[action][new-tab][--cwd][{}][--name][merge-foo][--][claude][/merge-pull-request foo]\n",
            self.ws.display()
        )
    }

    /// The line the fake `zellij` logs for the tab of SUR-4.
    fn new_tab(&self) -> String {
        format!(
            "zellij[action][new-tab][--cwd][{}][--name][review-foo][--][claude][/review-pull-request foo]\n",
            self.ws.display()
        )
    }
}

// spec: SUR-H1, SUR-3, SUR-4
#[test]
fn a_waiting_issue_session_ends_with_its_tab_then_the_review_opens_in_its_worktree() {
    let mut p = project("foo");
    let pid = p.session(true, false);
    p.panes(
        r#"[{"id":7,"is_plugin":false,"tab_id":4,"tab_name":"foo","terminal_command":"claude /issue-workflow issues/foo.md"}]"#,
    );
    let (code, out, err) = p.review("foo", true);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(
        out.trim(),
        format!(
            "closed tab foo; ended session s1; started the review of foo in {}",
            p.ws.display()
        )
    );
    assert!(ended(pid), "the session ended");
    let log = p.log();
    assert!(
        log.contains("zellij[action][close-tab-by-id][4]\n"),
        "{log}"
    );
    assert!(log.ends_with(&p.new_tab()), "{log}");
}

// spec: SUR-2, SUR-4
#[test]
fn with_no_session_the_review_opens_and_says_where() {
    let p = project("foo");
    let (code, out, err) = p.review("foo", true);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(
        out.trim(),
        format!("started the review of foo in {}", p.ws.display())
    );
    let log = p.log();
    assert!(
        log.starts_with("gh[pr][list][--head][foo][--state][all]"),
        "{log}"
    );
    assert!(log.ends_with(&p.new_tab()), "{log}");
}

// spec: SUR-2
#[test]
fn outside_zellij_nothing_runs() {
    let p = project("foo");
    let (code, _, err) = p.review("foo", false);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("review needs zellij: run cardinal-ui in a zellij session"),
        "{err}"
    );
    assert_eq!(p.log(), "");
}

// spec: SUR-2
#[test]
fn an_issue_not_merge_pending_reads_no_pull_request() {
    let p = project("foo");
    let (code, _, err) = p.review("bar", true);
    assert_eq!(code, Some(1));
    assert!(err.contains("bar: not merge pending"), "{err}");
    assert_eq!(p.log(), "");
}

// spec: SUR-2
#[test]
fn a_branch_no_linked_worktree_has_is_refused() {
    let p = project("gone");
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("foo: no linked worktree on branch gone"),
        "{err}"
    );
    assert_eq!(p.log(), "");
}

// spec: SUR-2
#[test]
fn a_pull_request_not_open_or_not_read_is_refused() {
    let p = project("foo");
    p.pulls(r#"[{"number":12,"state":"MERGED"}]"#, 0);
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("foo: pull request #12 merged, not open"),
        "{err}"
    );
    for (list, gh_code) in [("[]", 0), ("", 1)] {
        p.pulls(list, gh_code);
        let (code, _, err) = p.review("foo", true);
        assert_eq!(code, Some(1));
        assert!(
            err.contains("foo: no open pull request read for foo"),
            "{err}"
        );
    }
    assert!(!p.log().contains("zellij"), "{}", p.log());
}

// spec: SUR-2
#[test]
fn a_worktree_without_the_skill_is_refused() {
    let p = project("foo");
    git(&p.ws, &["rm", "-q", SKILL]);
    git(&p.ws, &["commit", "-qm", "off", "--no-verify"]);
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("the skill review-pull-request is turned off"),
        "{err}"
    );
    assert!(!p.log().contains("zellij"), "{}", p.log());
}

// spec: SUR-2
#[test]
fn a_review_tab_still_running_is_not_opened_twice() {
    let mut p = project("foo");
    let pid = p.session(true, false);
    let pane = |exited: bool| {
        format!(
            r#"[{{"id":8,"is_plugin":false,"tab_id":5,"tab_name":"review-foo","terminal_command":"claude /review-pull-request foo","exited":{exited}}}]"#
        )
    };
    p.panes(&pane(false));
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(err.contains("a tab review-foo is already open"), "{err}");
    assert!(alive(pid), "no session ended");
    p.panes(&pane(true));
    let (code, out, err) = p.review("foo", true);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(p.log().ends_with(&p.new_tab()), "{}", p.log());
}

// spec: SUR-3
#[test]
fn a_session_at_work_or_in_a_dirty_worktree_keeps_running() {
    let mut p = project("foo");
    let pid = p.session(false, false);
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    let works = format!("session s1 works in {}", p.ws.display());
    assert!(err.contains(&works), "{err}");
    p.session(true, false);
    std::fs::write(p.ws.join("notes.txt"), "draft\n").unwrap();
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(err.contains(&works), "{err}");
    assert!(alive(pid), "the session still runs");
    assert!(!p.log().contains("new-tab"), "{}", p.log());
}

// spec: SUR-3
#[test]
fn a_session_deaf_to_sighup_opens_no_tab() {
    let mut p = project("foo");
    p.session(true, true);
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(err.contains("session s1 still runs after 10 s"), "{err}");
    assert!(!p.log().contains("new-tab"), "{}", p.log());
}

// spec: SUR-4
#[test]
fn a_new_tab_that_fails_is_named() {
    let p = project("foo");
    std::fs::write(p.path("new-tab-code"), "3").unwrap();
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(err.contains("zellij action new-tab"), "{err}");
}

// spec: SUR-2
#[test]
fn a_worktree_directory_gone_is_named() {
    let p = project("foo");
    std::fs::remove_dir_all(&p.ws).unwrap();
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(
        err.contains(&format!("foo: worktree {} gone", p.ws.display())),
        "{err}"
    );
    assert_eq!(p.log(), "");
}

// spec: SUR-2, SUR-3
#[test]
fn a_git_status_that_fails_is_named_not_taken_for_a_session_at_work() {
    let mut p = project("foo");
    let pid = p.session(true, false);
    std::fs::write(p.ws.join(".git"), "gitdir: /nonexistent\n").unwrap();
    let (code, _, err) = p.review("foo", true);
    assert_eq!(code, Some(1));
    assert!(err.contains("git status"), "{err}");
    assert!(!err.contains("works in"), "{err}");
    assert!(alive(pid), "the session still runs");
}

// spec: SUR-2
#[test]
fn the_usage_line_names_review() {
    let p = project("foo");
    let out = Command::new(env!("CARGO_BIN_EXE_cardinal-ui"))
        .args(["--bogus"])
        .current_dir(&p.repo)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--review <stem>"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The list of the fake `gh`: the pull request `#12` open, its checks `rollup` (SUQ-10).
fn open_with(rollup: &str) -> String {
    format!(r#"[{{"number":12,"state":"OPEN","url":"u","statusCheckRollup":[{rollup}]}}]"#)
}

// spec: SUM-H5, SUM-7
#[test]
fn f_on_a_pull_request_ready_to_merge_starts_its_merge_in_a_tab_of_its_worktree() {
    let mut p = project("foo");
    let pid = p.session(true, false);
    p.pulls(
        &open_with(r#"{"status":"COMPLETED","conclusion":"SUCCESS"}"#),
        0,
    );
    let (code, out, err) = p.merge("foo", true);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(
        out.trim(),
        format!(
            "ended session s1; started the merge of foo in {}",
            p.ws.display()
        )
    );
    assert!(ended(pid), "the waiting session ended first");
    let log = p.log();
    assert!(log.ends_with(&p.merge_tab()), "{log}");
    assert!(
        !log.contains("[pr][merge]"),
        "the UI merges nothing on the host: {log}"
    );
}

// spec: SUM-7
#[test]
fn f_on_a_pull_request_in_conflict_starts_its_merge_whatever_its_checks() {
    let p = project("foo");
    p.pulls(
        r#"[{"number":12,"state":"OPEN","url":"u","statusCheckRollup":[{"status":"COMPLETED","conclusion":"FAILURE"}],"mergeable":"CONFLICTING","headRefOid":"abc","baseRefName":"main"}]"#,
        0,
    );
    let (code, out, err) = p.merge("foo", true);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(
        out.trim(),
        format!("started the merge of foo in {}", p.ws.display())
    );
    assert!(p.log().ends_with(&p.merge_tab()), "{}", p.log());
}

// spec: SUM-7
#[test]
fn the_merge_of_a_ready_pull_request_is_refused_outside_zellij_without_the_skill_or_twice() {
    let p = project("foo");
    p.pulls(&open_with(""), 0);
    let (code, _, err) = p.merge("foo", false);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("merge needs zellij: run cardinal-ui in a zellij session"),
        "{err}"
    );
    p.panes(
        r#"[{"id":8,"is_plugin":false,"tab_id":5,"tab_name":"merge-foo","terminal_command":"claude /merge-pull-request foo"}]"#,
    );
    let (code, _, err) = p.merge("foo", true);
    assert_eq!(code, Some(1));
    assert!(err.contains("a tab merge-foo is already open"), "{err}");
    git(&p.ws, &["rm", "-q", MERGE_SKILL]);
    git(&p.ws, &["commit", "-qm", "off", "--no-verify"]);
    let (code, _, err) = p.merge("foo", true);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("the skill merge-pull-request is turned off"),
        "{err}"
    );
    assert!(!p.log().contains("new-tab"), "{}", p.log());
}
