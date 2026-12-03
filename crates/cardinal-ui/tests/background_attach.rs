//! Behavior test for the sessions asleep (SUB-4, SUB-9, SUB-12), against a throwaway repository, a fake `cardinal` whose
//! queue takes `a` by a claim whose session ended, and a fake `claude` that logs its calls.

mod common;

use common::{command, line, ok, output, project, Project, ROADMAP};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A pid no process has, above the largest the kernel gives.
const ENDED_PID: &str = "4194999";

fn script(path: &Path, body: &str) -> PathBuf {
    std::fs::write(path, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_path_buf()
}

fn mode(p: &Project, mode: &str) {
    std::fs::create_dir_all(p.repo.join(".claude")).unwrap();
    std::fs::write(
        p.repo.join(".claude/cardinal.local.toml"),
        format!("[project]\nui_sessions = \"{mode}\"\n"),
    )
    .unwrap();
}

/// The queue of the issue `a`, claimed in the worktree `ws` by a session `alive`.
fn queue(p: &Project, alive: bool) -> String {
    format!(
        r#"{{"version":1,"next":null,"issues":[{{"stem":"a","title":"A","priority":"low","milestone":"One","depends_on":[],"state":"ready","taken":{{"by":"claim","state":"working","worktree":"{}","branch":"ws","session_alive":{alive}}}}}]}}"#,
        p.ws.display()
    )
}

fn agent(id: &str, name: &str, cwd: &Path, pid: &str, started: u32) -> String {
    format!(
        r#"{{{pid}"id":"{id}","cwd":"{}","kind":"background","startedAt":{started},"sessionId":"session-{id}","name":"{name}","state":"done"}}"#,
        cwd.display()
    )
}

/// A fake `claude` that logs its calls and lists `agents`.
fn claude(p: &Project, agents: &str) -> PathBuf {
    script(
        &p.root.path().join("claude"),
        &format!(
            "echo \"$*\" >> '{}'\nprintf '%s\\n' '{agents}'\n",
            p.root.path().join("log").display()
        ),
    )
}

fn log(p: &Project) -> String {
    std::fs::read_to_string(p.root.path().join("log")).unwrap_or_default()
}

fn ui(p: &Project, alive: bool, claude: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let cardinal = p.cardinal(&ok(&queue(p, alive)), &ok(ROADMAP));
    output(command(&p.repo, &cardinal, args).env("CARDINAL_UI_CLAUDE", claude))
}

// spec: SUB-4, SUB-9
#[test]
fn a_session_claude_can_reopen_reads_asleep_and_another_ended() {
    let p = project();
    mode(&p, "background");
    Project::lock(&p.ws, "session-x", ENDED_PID);
    let asleep = claude(&p, &format!("[{}]", agent("x", "a", &p.ws, "", 1)));
    let (_, out, err) = ui(&p, false, &asleep, &["--print"]);
    assert!(
        line(&out, "claimed in").contains("session asleep"),
        "{out}{err}"
    );
    assert!(out.contains("session session-x asleep"), "{out}");
    assert_eq!(log(&p), "agents --json --all\n");
    for other in [
        agent("x", "a", &p.repo, "", 1),
        agent("y", "other", &p.ws, "", 1),
        agent("y", "a", &p.ws, "\"pid\":1,", 1),
        agent("x", "a", &p.ws, "", 1).replace("background", "interactive"),
    ] {
        let (_, out, _) = ui(&p, false, &claude(&p, &format!("[{other}]")), &["--print"]);
        assert!(
            line(&out, "claimed in").contains("session ended"),
            "{other}\n{out}"
        );
        assert!(out.contains("session session-x ended"), "{other}\n{out}");
    }
}

// spec: SUB-9, STU-3
#[test]
fn the_list_is_read_only_in_the_background_mode_for_a_session_that_ended() {
    let p = project();
    mode(&p, "background");
    Project::lock(&p.ws, "s1", &std::process::id().to_string());
    let c = claude(&p, "[]");
    ui(&p, true, &c, &["--print"]);
    assert_eq!(log(&p), "", "every session runs");
    mode(&p, "zellij");
    let (_, out, _) = ui(&p, false, &c, &["--print"]);
    assert_eq!(log(&p), "", "zellij");
    assert!(out.contains("session ended"), "{out}");
}

// spec: SUB-10
#[test]
fn a_list_that_never_answers_reads_as_ended_after_5_seconds() {
    let p = project();
    mode(&p, "background");
    let hung = script(&p.root.path().join("claude"), "sleep 30\n");
    let start = Instant::now();
    let (_, out, _) = ui(&p, false, &hung, &["--print"]);
    assert!(out.contains("session ended"), "{out}");
    assert!(start.elapsed() < Duration::from_secs(15));
}

// spec: SUB-12
#[test]
fn a_start_on_a_session_asleep_is_refused_in_either_mode_naming_the_newest() {
    for m in ["background", "zellij"] {
        let p = project();
        mode(&p, m);
        let c = claude(
            &p,
            &format!(
                "[{},{}]",
                agent("new", "a", &p.ws, "", 2),
                agent("old", "a", &p.ws, "", 1)
            ),
        );
        let cardinal = p.cardinal(&ok(&queue(&p, false)), &ok(ROADMAP));
        let (code, _, err) = output(
            command(&p.repo, &cardinal, &["--start", "a"])
                .env("ZELLIJ", "0")
                .env("CARDINAL_UI_CLAUDE", c),
        );
        assert_eq!(code, Some(1));
        assert!(
            err.contains("a: session asleep: claude attach new"),
            "{err}"
        );
        assert_eq!(log(&p), "agents --json --all\n");
    }
}

// spec: SUB-12, SUB-2
#[test]
fn in_zellij_a_list_that_cannot_be_read_resumes_the_issue_in_the_background_it_refuses() {
    let p = project();
    mode(&p, "zellij");
    let cardinal = p.cardinal(&ok(&queue(&p, false)), &ok(ROADMAP));
    let zellij = script(&p.root.path().join("zellij"), "exit 0\n");
    let start = || {
        output(
            command(&p.repo, &cardinal, &["--start", "a"])
                .env("ZELLIJ", "0")
                .env("CARDINAL_UI_ZELLIJ", &zellij)
                .env("CARDINAL_UI_CLAUDE", "/nonexistent/claude"),
        )
    };
    let (code, out, err) = start();
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("resumed a in"), "{out}");
    mode(&p, "background");
    let (code, _, err) = start();
    assert_eq!(code, Some(1));
    assert!(
        err.contains("claude agents --json --all: cannot run"),
        "{err}"
    );
}

// spec: SUB-4, SUB-9, SUB-12
#[test]
fn a_session_renamed_or_with_no_name_is_found_by_the_lock() {
    for name in ["\"name\":\"renamed\"", "\"title\":\"none\""] {
        let p = project();
        mode(&p, "background");
        Project::lock(&p.ws, "session-x", ENDED_PID);
        let x = agent("x", "a", &p.ws, "", 1).replace("\"name\":\"a\"", name);
        let c = claude(&p, &format!("[{x}]"));
        let (_, out, _) = ui(&p, false, &c, &["--print"]);
        assert!(out.contains("session session-x asleep"), "{out}");
        assert!(line(&out, "claimed in").contains("session asleep"), "{out}");
        let (code, _, err) = ui(&p, false, &c, &["--start", "a"]);
        assert_eq!(code, Some(1));
        assert!(err.contains("a: session asleep: claude attach x"), "{err}");
    }
}

// spec: SUB-13
#[test]
fn a_resume_is_refused_next_to_a_running_session_of_the_issue() {
    let p = project();
    mode(&p, "background");
    let x = agent("x", "a", &p.ws, "\"pid\":1,", 1);
    let c = claude(&p, &format!("[{x}]"));
    let (code, _, err) = ui(&p, false, &c, &["--start", "a"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("a: a session a is already running"), "{err}");
    assert_eq!(log(&p), "agents --json --all\n");
}
