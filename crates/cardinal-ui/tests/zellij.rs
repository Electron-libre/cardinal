//! Behavior test for the `zellij` calls of `cardinal-ui` (SUZ): a call that does not answer, against a throwaway
//! repository whose main worktree holds the skill `audit-code` (SUA-24), a fake `cardinal` and a fake `zellij`.

mod common;

use common::{git, ok, project, ui_in, Project, QUEUE, ROADMAP};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn script(path: &Path, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A project whose main worktree holds the skill `audit-code`, committed, so `--audit` opens its tab (SUA-24).
fn audited() -> Project {
    let p = project();
    let skill = p.repo.join(".claude/skills/audit-code");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "audit\n").unwrap();
    git(&p.repo, &["add", "."]);
    git(&p.repo, &["commit", "-qm", "skill", "--no-verify"]);
    p
}

/// A fake `zellij` whose call `action <hung>` starts a `sleep 30`, writes its pid to `pid` and waits for it; every
/// other call prints `[]` and exits 0.
fn hanging(p: &Project, hung: &str) -> (PathBuf, PathBuf) {
    let path = p.root.path().join("zellij");
    let pid = p.root.path().join("pid");
    script(
        &path,
        &format!(
            "if [ \"$2\" = {hung} ]; then sleep 30 & echo $! > '{}'; wait; fi\necho '[]'\n",
            pid.display()
        ),
    );
    (path, pid)
}

/// Whether the process whose pid the file `pid` holds still runs, a second after the call: the time for its new
/// parent to reap it once killed. A zombie counts as ended.
fn runs(pid: &Path) -> bool {
    let pid = std::fs::read_to_string(pid).unwrap();
    let stat = format!("/proc/{}/stat", pid.trim());
    let running = || {
        std::fs::read_to_string(&stat)
            .ok()
            .and_then(|s| {
                s.rsplit_once(')')
                    .map(|(_, rest)| !rest.trim_start().starts_with('Z'))
            })
            .unwrap_or(false)
    };
    let until = Instant::now() + Duration::from_secs(1);
    while running() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    running()
}

// spec: SUZ-2, SUZ-4
#[test]
fn a_new_tab_that_never_answers_fails_after_5_seconds_and_leaves_no_process() {
    let p = audited();
    let (zellij, pid) = hanging(&p, "new-tab");
    let cardinal = p.root.path().join("cardinal");
    script(&cardinal, "echo \"bad call: $*\" >&2; exit 9\n");
    let start = Instant::now();
    let (code, out, err) = ui_in(&p.ws, &cardinal, Some(&zellij), &["--audit"]);
    let took = start.elapsed();
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        err.contains("zellij action new-tab: no answer after 5 s (zellij session renamed?)"),
        "{err}"
    );
    assert!(
        took >= Duration::from_secs(5) && took < Duration::from_secs(15),
        "{took:?}"
    );
    assert!(!runs(&pid), "the sleep of the call still runs");
}

// spec: SUZ-2, SUZ-4
#[test]
fn a_list_tabs_that_never_answers_reads_as_no_tab_after_5_seconds() {
    let p = project();
    let cardinal = p.cardinal(&ok(QUEUE), &ok(ROADMAP));
    let (zellij, pid) = hanging(&p, "list-tabs");
    let start = Instant::now();
    let (code, out, err) = ui_in(&p.repo, &cardinal, Some(&zellij), &["--print"]);
    let took = start.elapsed();
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(!common::line(&out, "  ⠿ a  ").contains("tab"), "{out}");
    assert!(took < Duration::from_secs(15), "{took:?}");
    assert!(!runs(&pid), "the sleep of the call still runs");
}

/// A fake `zellij` that logs, for each call, the `ZELLIJ_SESSION_NAME` it runs with and its action, then prints `[]`.
fn logging(p: &Project) -> (PathBuf, PathBuf) {
    let path = p.root.path().join("zellij");
    let log = p.root.path().join("log");
    script(
        &path,
        &format!(
            "echo \"$ZELLIJ_SESSION_NAME $2\" >> '{}'; echo '[]'\n",
            log.display()
        ),
    );
    (path, log)
}

/// `cardinal-ui --audit` in the linked worktree, in the zellij session `a` of the environment, run by a shell whose
/// command line names the server socket `<root>/run/contract_version_1/abc123`, as zellij runs the shell of a pane;
/// `env` set last.
fn audit_under_server(
    p: &Project,
    zellij: &Path,
    env: &[(&str, &Path)],
) -> (Option<i32>, String, String) {
    let cardinal = p.root.path().join("cardinal");
    script(&cardinal, "echo \"bad call: $*\" >&2; exit 9\n");
    let socket = p.root.path().join("run/contract_version_1/abc123");
    let mut cmd = Command::new("sh");
    cmd.arg("-c")
        .arg(format!(
            "'{}' --audit; exit $?",
            env!("CARGO_BIN_EXE_cardinal-ui")
        ))
        .args(["zellij", "--server"])
        .arg(&socket)
        .current_dir(&p.ws)
        .env("CARDINAL_UI_CARDINAL", &cardinal)
        .env("ZELLIJ", "0")
        .env("ZELLIJ_SESSION_NAME", "a")
        .env("CARDINAL_UI_ZELLIJ", zellij)
        .env("CARDINAL_UI_GH", "/nonexistent/gh")
        .env("XDG_CACHE_HOME", p.root.path().join("cache"))
        .envs(env.iter().copied());
    common::output(&mut cmd)
}

/// Records `name` as the current name of the session `abc123`, as zellij does in its cache `<root>/cache`.
fn record(p: &Project, name: &str) {
    record_in(&p.root.path().join("cache"), name);
}

/// Records `name` as the current name of the session `abc123` in the cache `cache`.
fn record_in(cache: &Path, name: &str) {
    let dir = cache.join("zellij/contract_version_1/session_info/abc123");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("session-metadata.kdl"),
        format!("name \"{name}\"\ntabs {{\n}}\n"),
    )
    .unwrap();
}

// spec: SUZ-H1, SUZ-1, SUZ-3
#[test]
fn a_renamed_session_is_addressed_by_the_name_zellij_records() {
    let p = audited();
    let (zellij, log) = logging(&p);
    record(&p, "b");
    let (code, out, err) = audit_under_server(&p, &zellij, &[]);
    assert_eq!(code, Some(0), "{out}{err}");
    let log = std::fs::read_to_string(log).unwrap();
    assert_eq!(log, "b list-panes\nb new-tab\n");
}

// spec: SUZ-3
#[test]
fn with_no_record_of_the_session_the_name_of_the_environment_is_kept() {
    let p = audited();
    let (zellij, log) = logging(&p);
    let (code, out, err) = audit_under_server(&p, &zellij, &[]);
    assert_eq!(code, Some(0), "{out}{err}");
    let log = std::fs::read_to_string(log).unwrap();
    assert_eq!(log, "a list-panes\na new-tab\n");
}

// spec: SUZ-3
#[test]
fn a_relative_cache_home_reads_the_record_of_home() {
    let p = audited();
    let (zellij, log) = logging(&p);
    let home = p.root.path().join("home");
    record_in(&home.join(".cache"), "b");
    // the relative value would name `<worktree>/cache`: a record there must not be read
    record_in(&p.ws.join("cache"), "c");
    let env = [("XDG_CACHE_HOME", Path::new("cache")), ("HOME", &home)];
    let (code, out, err) = audit_under_server(&p, &zellij, &env);
    assert_eq!(code, Some(0), "{out}{err}");
    let log = std::fs::read_to_string(log).unwrap();
    assert_eq!(log, "b list-panes\nb new-tab\n");
}

// spec: SUZ-2, SUZ-4
#[test]
fn a_call_that_exits_leaving_a_process_on_its_output_does_not_wait_for_it() {
    let p = audited();
    let zellij = p.root.path().join("zellij");
    let pid = p.root.path().join("pid");
    script(
        &zellij,
        &format!(
            "if [ \"$2\" = new-tab ]; then sleep 30 & echo $! > '{}'; fi\necho '[]'\n",
            pid.display()
        ),
    );
    let cardinal = p.root.path().join("cardinal");
    script(&cardinal, "echo \"bad call: $*\" >&2; exit 9\n");
    let start = Instant::now();
    let (code, out, err) = ui_in(&p.ws, &cardinal, Some(&zellij), &["--audit"]);
    let took = start.elapsed();
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(took < Duration::from_secs(5), "{took:?}");
    assert!(!runs(&pid), "the sleep of the call still runs");
}
