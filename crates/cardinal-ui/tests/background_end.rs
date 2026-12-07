//! Behavior test for the end of a merged issue whose sessions run in the background (SUB-5, SUB-14), against a
//! throwaway repository, processes standing for its sessions, a fake `cardinal` and a fake `claude` that logs its
//! calls and whose `stop <id>` ends the process of that session.

mod common;

use common::{command, git, ok, output, project, Project, QUEUE, ROADMAP};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn script(path: &Path, body: &str) -> PathBuf {
    std::fs::write(path, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_path_buf()
}

/// A process standing for a session, killed at the end of the test.
struct Running(u32);

impl Running {
    fn new() -> Self {
        let mut child = Command::new("sleep").arg("60").spawn().unwrap();
        let pid = child.id();
        // reaped at once, so `kill -0` no longer sees it once it ended
        std::thread::spawn(move || child.wait());
        Self(pid)
    }

    fn ended(&self) -> bool {
        let start = Instant::now();
        let alive = || {
            Command::new("kill")
                .args(["-0", &self.0.to_string()])
                .stderr(std::process::Stdio::null())
                .status()
                .unwrap()
                .success()
        };
        while alive() && start.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(20));
        }
        !alive()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if !self.ended() {
            let _ = Command::new("kill")
                .args(["-9", &self.0.to_string()])
                .status();
        }
    }
}

/// The issue `ws` merged into the trunk from the linked worktree `ws`, in the background mode.
struct Setup {
    p: Project,
}

fn setup() -> Setup {
    let p = project();
    std::fs::create_dir_all(p.ws.join("issues/done")).unwrap();
    std::fs::write(p.ws.join("issues/done/ws.md"), "closed\n").unwrap();
    git(&p.ws, &["add", "."]);
    git(&p.ws, &["commit", "-qm", "close", "--no-verify"]);
    git(&p.repo, &["merge", "-q", "--ff-only", "ws"]);
    let s = Setup { p };
    s.mode("background");
    s
}

impl Setup {
    fn mode(&self, mode: &str) {
        std::fs::create_dir_all(self.p.repo.join(".claude")).unwrap();
        std::fs::write(
            self.p.repo.join(".claude/cardinal.local.toml"),
            format!("[project]\nui_sessions = \"{mode}\"\n"),
        )
        .unwrap();
    }

    /// A waiting session `id` of the process `pid` holds the lock of the worktree.
    fn lock(&self, id: &str, pid: u32) {
        Project::lock(&self.p.ws, id, &pid.to_string());
        Project::waiting(&self.p.ws, id, 1, "stop");
    }

    /// An entry of `claude agents`: the background session `id` (its session id too) named `name` in `cwd`.
    fn agent(id: &str, name: &str, cwd: &Path, pid: Option<u32>) -> String {
        let pid = pid.map_or_else(String::new, |p| format!("\"pid\":{p},"));
        format!(
            r#"{{{pid}"id":"{id}","cwd":"{}","kind":"background","startedAt":1,"sessionId":"{id}","name":"{name}","state":"done"}}"#,
            cwd.display()
        )
    }

    /// `cardinal-ui --end ws` with the sessions `agents` listed, a `stop` that runs `stop` then ends its process.
    fn end(&self, agents: &str, stop: &str) -> (Option<i32>, String, String) {
        let root = self.p.root.path();
        let claude = script(
            &root.join("claude"),
            &format!(
                "echo \"claude $*\" >> '{log}'\ncase \"$1\" in\nagents) printf '%s\\n' '{agents}' ;;\nstop) {stop}\npid=$(printf '%s' '{agents}' | tr '{{' '\\n' | grep \"\\\"id\\\":\\\"$2\\\"\" | sed 's/.*\"pid\":\\([0-9]*\\).*/\\1/'); kill -HUP $pid ;;\nesac\n",
                log = root.join("log").display()
            ),
        );
        let cardinal = script(
            &root.join("cardinal"),
            &format!("echo \"$2 $3\" >> '{}'\n", root.join("log").display()),
        );
        output(command(&self.p.repo, &cardinal, &["--end", "ws"]).env("CARDINAL_UI_CLAUDE", claude))
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.p.root.path().join("log")).unwrap_or_default()
    }
}

const LIST: &str = "claude agents --json --all\n";
const CLOSE: &str = "worktree release\n";

// spec: SUB-14
#[test]
fn the_background_session_of_a_merged_issue_is_stopped_then_its_worktree_closed() {
    let s = setup();
    let session = Running::new();
    s.lock("s1", session.0);
    let list = format!("[{}]", Setup::agent("s1", "ws", &s.p.ws, Some(session.0)));
    let (code, out, err) = s.end(&list, "");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(session.ended());
    assert_eq!(s.log(), format!("{LIST}claude stop s1\n{CLOSE}"));
}

// spec: SUB-14
#[test]
fn a_session_renamed_since_is_found_by_the_lock() {
    let s = setup();
    let session = Running::new();
    s.lock("s1", session.0);
    let list = format!(
        "[{}]",
        Setup::agent("s1", "renamed", &s.p.ws, Some(session.0))
    );
    let (code, out, err) = s.end(&list, "");
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(s.log(), format!("{LIST}claude stop s1\n{CLOSE}"));
}

// spec: SUB-14
#[test]
fn a_session_started_by_hand_gets_sighup_and_those_of_others_are_left() {
    let s = setup();
    let (session, other) = (Running::new(), Running::new());
    s.lock("s1", session.0);
    let list = format!(
        "[{},{},{}]",
        Setup::agent("s2", "ws", &s.p.repo, Some(other.0)),
        Setup::agent("s3", "other", &s.p.ws, Some(other.0)),
        Setup::agent("s4", "ws", &s.p.ws, None)
    );
    let (code, out, err) = s.end(&list, "");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(session.ended());
    assert!(!other.ended());
    assert_eq!(s.log(), format!("{LIST}{CLOSE}"));
}

// spec: SUB-14
#[test]
fn the_review_and_the_merge_are_stopped_and_the_session_of_the_lock_signalled() {
    let s = setup();
    let (session, review, merge) = (Running::new(), Running::new(), Running::new());
    s.lock("s1", session.0);
    let list = format!(
        "[{},{}]",
        Setup::agent("s2", "review-ws", &s.p.ws, Some(review.0)),
        Setup::agent("s3", "merge-ws", &s.p.ws, Some(merge.0))
    );
    let (code, out, err) = s.end(&list, "");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(session.ended() && review.ended() && merge.ended());
    assert_eq!(
        s.log(),
        format!("{LIST}claude stop s2\nclaude stop s3\n{CLOSE}")
    );
}

// spec: SUB-14
#[test]
fn a_list_that_cannot_be_read_counts_as_no_session() {
    let s = setup();
    let session = Running::new();
    s.lock("s1", session.0);
    let (code, out, err) = s.end("oops", "");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(session.ended());
    assert_eq!(s.log(), format!("{LIST}{CLOSE}"));
}

// spec: SUB-14
#[test]
fn a_stop_that_fails_ends_it_there_naming_what_was_stopped() {
    let s = setup();
    let (session, review) = (Running::new(), Running::new());
    s.lock("s1", session.0);
    let list = format!(
        "[{},{}]",
        Setup::agent("s1", "ws", &s.p.ws, Some(session.0)),
        Setup::agent("s2", "review-ws", &s.p.ws, Some(review.0))
    );
    let (code, _, err) = s.end(&list, "[ \"$2\" = s2 ] && { echo no >&2; exit 4; }");
    assert_eq!(code, Some(1));
    assert!(
        err.contains("stopped session ws; claude stop s2: exit 4: no"),
        "{err}"
    );
    assert!(!s.log().contains(CLOSE), "{}", s.log());
}

// spec: SUB-H2, SUB-5, SUB-2
#[test]
fn back_to_zellij_a_background_session_still_shows_and_is_ended_by_sighup() {
    let s = setup();
    let session = Running::new();
    s.lock("s1", session.0);
    let list = format!("[{}]", Setup::agent("s1", "ws", &s.p.ws, Some(session.0)));
    std::fs::remove_file(s.p.repo.join(".claude/cardinal.local.toml")).unwrap();
    let cardinal = s.p.cardinal(&ok(QUEUE), &ok(ROADMAP));
    let (_, out, _) = common::ui(&s.p.repo, &cardinal, &["--print"]);
    assert!(out.contains("session s1  waiting since"), "{out}");
    let (code, out, err) = s.end(&list, "");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(session.ended());
    assert_eq!(s.log(), CLOSE);
}
