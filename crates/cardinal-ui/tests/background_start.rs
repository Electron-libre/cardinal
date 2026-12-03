//! Behavior test for the starts of `cardinal-ui` in the background mode (SUB), against a throwaway repository, a fake
//! `cardinal`, a fake `gh` and a fake `claude` that logs its directory and its arguments.

mod common;

use common::{command, git, ok, output, project, Project, QUEUE, ROADMAP};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const SETTINGS: &str = r#"{"worktree":{"bgIsolation":"none"}}"#;

/// A queue of `b` ready and free, and of `foo` merge pending on the branch `ws`.
const ISSUES: &str = r#"{"version":1,"next":"b","issues":[{"stem":"b","priority":"high","milestone":null,"state":"ready","taken":null},{"stem":"foo","priority":"high","milestone":null,"state":"ready","taken":{"by":"claim","state":"merge pending","worktree":"WS","branch":"ws","session_alive":false}}]}"#;
const MILESTONES: &str = r#"{"version":1,"milestones":[{"name":"Two","state":"idea","on_hold":null,"released":null,"document":"ROADMAP.md","issues":[]}]}"#;
const RELEASE: &str = r#"{"version":1,"proposed":"0.3.0","prepared":false,"milestones":[{"name":"New","document":"ROADMAP.md"}]}"#;

fn script(path: &Path, body: &str) -> PathBuf {
    std::fs::write(path, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_path_buf()
}

/// Writes `text` as the personal file of the worktree `dir`.
fn personal(dir: &Path, text: &str) {
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(dir.join(".claude/cardinal.local.toml"), text).unwrap();
}

/// A project whose worktrees hold every skill the UI starts, in the background mode, and its fakes.
struct Setup {
    p: Project,
    cardinal: PathBuf,
    gh: PathBuf,
}

fn setup() -> Setup {
    let p = project();
    for dir in [&p.repo, &p.ws] {
        std::fs::write(dir.join(".gitignore"), "cardinal.local.toml\n").unwrap();
        for skill in [
            "release",
            "prioritize-issues",
            "audit-code",
            "create-issue",
            "review-pull-request",
            "merge-pull-request",
        ] {
            let dir = dir.join(".claude/skills").join(skill);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("SKILL.md"), "skill\n").unwrap();
        }
        git(dir, &["add", "."]);
        git(dir, &["commit", "-qm", "skills", "--no-verify"]);
    }
    personal(&p.repo, "[project]\nui_sessions = \"background\"\n");
    let wt = p.root.path().join("repo-b");
    let cardinal = script(
        &p.root.path().join("cardinal"),
        &format!(
            "case \"$1 $2\" in\n'run next-issue') echo '{ISSUES}' ;;\n'run roadmap') echo '{MILESTONES}' ;;\n'run release') echo '{RELEASE}' ;;\n'run worktree') mkdir -p '{w}'; echo '{w}' ;;\n*) exit 9 ;;\nesac\n",
            w = wt.display()
        ),
    );
    let gh = script(
        &p.root.path().join("gh"),
        "echo '[{\"number\":12,\"state\":\"OPEN\",\"url\":\"\",\"statusCheckRollup\":[]}]'\n",
    );
    Setup { p, cardinal, gh }
}

impl Setup {
    /// A fake `claude` whose `agents` prints `agents` and whose other calls log their directory and arguments, one
    /// per line, then run `body`.
    fn claude(&self, agents: &str, body: &str) -> PathBuf {
        script(
            &self.p.root.path().join("claude"),
            &format!(
                "if [ \"$*\" = 'agents --json --all' ]; then printf '%s\\n' '{agents}'; exit 0; fi\n{{ pwd -P; for a in \"$@\"; do printf '%s\\n' \"$a\"; done; }} >> '{}'\n{body}\n",
                self.log().display()
            ),
        )
    }

    fn log(&self) -> PathBuf {
        self.p.root.path().join("log")
    }

    fn logged(&self) -> String {
        std::fs::read_to_string(self.log()).unwrap_or_default()
    }

    /// `cardinal-ui <args>` in the linked worktree, outside zellij; its exit code, stdout and stderr.
    fn ui(&self, claude: &Path, args: &[&str]) -> (Option<i32>, String, String) {
        output(
            command(&self.p.ws, &self.cardinal, args)
                .env("CARDINAL_UI_CLAUDE", claude)
                .env("CARDINAL_UI_GH", &self.gh),
        )
    }

    /// A background session `claude agents` lists, running when `pid`.
    fn agent(name: &str, cwd: &Path, kind: &str, pid: bool) -> String {
        let pid = if pid { r#""pid":1,"# } else { "" };
        format!(
            r#"[{{{pid}"id":"abc","cwd":"{}","kind":"{kind}","startedAt":1,"sessionId":"s1","name":"{name}","state":"done"}}]"#,
            cwd.display()
        )
    }
}

// spec: SUB-H1, SUB-1, SUB-8
#[test]
fn a_ready_issue_starts_in_a_background_session_of_its_worktree() {
    let s = setup();
    let (code, out, err) = s.ui(&s.claude("[]", ""), &["--start", "b"]);
    assert_eq!(code, Some(0), "{out}{err}");
    let wt = std::fs::canonicalize(s.p.root.path().join("repo-b")).unwrap();
    assert_eq!(
        s.logged(),
        format!(
            "{}\n--bg\n--name\nb\n/issue-workflow issues/b.md\n",
            wt.display()
        )
    );
}

// spec: SUB-1, SUB-8
#[test]
fn the_skill_sessions_start_in_the_main_worktree_with_no_isolation() {
    for (args, name, message) in [
        (&["--release"][..], "release", "/release"),
        (&["--prioritize"], "prioritize", "/prioritize-issues"),
        (&["--audit"], "audit", "/audit-code"),
        (
            &["--cut", "Two"],
            "Two",
            "/create-issue cut the milestone Two into issues",
        ),
    ] {
        let s = setup();
        let (code, out, err) = s.ui(&s.claude("[]", ""), args);
        assert_eq!(code, Some(0), "{out}{err}");
        assert_eq!(
            s.logged(),
            format!(
                "{}\n--bg\n--name\n{name}\n--settings\n{SETTINGS}\n{message}\n",
                s.p.repo.display()
            )
        );
    }
}

// spec: SUB-1
#[test]
fn the_review_and_the_merge_of_a_pull_request_start_in_their_worktree() {
    for (arg, name, message) in [
        ("--review", "review-foo", "/review-pull-request foo"),
        ("--merge", "merge-foo", "/merge-pull-request foo"),
    ] {
        let s = setup();
        let (code, out, err) = s.ui(&s.claude("[]", ""), &[arg, "foo"]);
        assert_eq!(code, Some(0), "{out}{err}");
        assert_eq!(
            s.logged(),
            format!("{}\n--bg\n--name\n{name}\n{message}\n", s.p.ws.display())
        );
    }
}

// spec: SUB-2, SUB-6
#[test]
fn only_the_personal_file_of_the_main_worktree_sets_the_mode() {
    let s = setup();
    let claude = s.claude("[]", "");
    // the copy of the linked worktree the UI runs in is not read
    personal(&s.p.ws, "[project]\nui_sessions = \"zellij\"\n");
    assert_eq!(s.ui(&claude, &["--audit"]).0, Some(0));
    let background = "[project]\nui_sessions = \"background\"\n";
    personal(&s.p.ws, background);
    for text in [
        "",
        "[project]\n",
        "[other]\nui_sessions = \"background\"\n",
        "[project]\nui_sessions = \"zellij\"\n",
    ] {
        personal(&s.p.repo, text);
        let (code, _, err) = s.ui(&claude, &["--audit"]);
        assert_eq!(code, Some(1));
        assert!(err.contains("audit needs zellij"), "{err}");
    }
    // nor the shared file, nor the copy of a linked worktree when the main one has none
    std::fs::remove_file(s.p.repo.join(".claude/cardinal.local.toml")).unwrap();
    std::fs::write(s.p.repo.join(".claude/cardinal.toml"), background).unwrap();
    let (_, _, err) = s.ui(&claude, &["--audit"]);
    assert!(err.contains("audit needs zellij"), "{err}");
}

// spec: SUB-7
#[test]
fn an_unknown_mode_or_a_broken_file_stops_every_usage() {
    let s = setup();
    let claude = s.claude("[]", "");
    for (text, why) in [
        (
            "[project]\nui_sessions = \"tmux\"\n",
            "ui_sessions: \"tmux\", not \"zellij\" nor \"background\"",
        ),
        (
            "[project]\nui_sessions = 1\n",
            "ui_sessions: 1, not \"zellij\" nor \"background\"",
        ),
        ("project = 1\n", "project: not a table"),
        ("[project\n", ""),
    ] {
        personal(&s.p.repo, text);
        for args in [&["--print"][..], &["--audit"], &["--end-merged"], &[]] {
            let (code, out, err) = output(
                command(&s.p.ws, Path::new("/nonexistent/cardinal"), args)
                    .env("CARDINAL_UI_CLAUDE", &claude),
            );
            assert_eq!(code, Some(1), "{text} {args:?} {out}{err}");
            let line = format!("cardinal-ui: .claude/cardinal.local.toml: {why}");
            assert!(err.starts_with(&line), "{err}");
            assert_eq!(out, "");
        }
    }
}

// spec: SUB-13
#[test]
fn only_a_running_background_session_of_that_name_and_directory_refuses_a_start() {
    let s = setup();
    let running = Setup::agent("audit", &s.p.repo, "background", true);
    let (code, _, err) = s.ui(&s.claude(&running, ""), &["--audit"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("a session audit is already running"), "{err}");
    let review = Setup::agent("review-foo", &s.p.ws, "background", true);
    let (_, _, err) = s.ui(&s.claude(&review, ""), &["--review", "foo"]);
    assert!(
        err.contains("a session review-foo is already running"),
        "{err}"
    );
    assert_eq!(s.logged(), "");
    for other in [
        Setup::agent("audit", &s.p.repo, "background", false),
        Setup::agent("audit", &s.p.ws, "background", true),
        Setup::agent("audit", &s.p.repo, "interactive", true),
        Setup::agent("other", &s.p.repo, "background", true),
    ] {
        assert_eq!(s.ui(&s.claude(&other, ""), &["--audit"]).0, Some(0));
    }
}

// spec: SUB-13, SUB-10
#[test]
fn a_list_that_cannot_be_read_starts_nothing() {
    let s = setup();
    let (code, _, err) = s.ui(&s.claude("oops", ""), &["--audit"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("claude agents --json --all: not JSON"),
        "{err}"
    );
    let hung = script(&s.p.root.path().join("claude"), "sleep 30\n");
    let start = Instant::now();
    let (code, _, err) = s.ui(&hung, &["--audit"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("claude agents --json --all: no answer after 5 s"),
        "{err}"
    );
    assert!(start.elapsed() < Duration::from_secs(15));
}

// spec: SUB-10
#[test]
fn the_process_a_start_leaves_behind_goes_on_and_holds_nothing() {
    let s = setup();
    let pid = s.p.root.path().join("pid");
    let body = format!("sleep 20 & echo $! > '{}'", pid.display());
    let start = Instant::now();
    let (code, out, err) = s.ui(&s.claude("[]", &body), &["--audit"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(start.elapsed() < Duration::from_secs(10));
    let pid = std::fs::read_to_string(pid).unwrap();
    let killed = std::process::Command::new("kill").arg(pid.trim()).status();
    assert!(killed.unwrap().success(), "the process left was killed");
}

// spec: SUB-16
#[test]
fn a_refused_start_says_why_and_leaves_the_worktree_open() {
    let s = setup();
    let claude = s.claude("[]", "echo 'Workspace not trusted. Run claude' >&2; exit 1");
    let (code, _, err) = s.ui(&claude, &["--start", "b"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("claude --bg: exit 1: Workspace not trusted. Run claude"),
        "{err}"
    );
    assert!(s.p.root.path().join("repo-b").is_dir());
}

// spec: SUB-15
#[test]
fn the_keys_of_zellij_are_offered_everywhere_and_no_zellij_runs() {
    let p = project();
    personal(&p.repo, "[project]\nui_sessions = \"background\"\n");
    let cardinal = p.cardinal(&ok(QUEUE), &ok(ROADMAP));
    let ran = p.root.path().join("zellij-ran");
    let zellij = script(
        &p.root.path().join("zellij"),
        &format!("touch '{}'\necho '[{{\"name\":\"b\"}}]'\n", ran.display()),
    );
    for inside in [false, true] {
        let mut cmd = command(&p.repo, &cardinal, &["--print"]);
        cmd.env("CARDINAL_UI_CLAUDE", "/nonexistent/claude")
            .env("CARDINAL_UI_ZELLIJ", &zellij);
        if inside {
            cmd.env("ZELLIJ", "0");
        }
        let (_, out, err) = output(&mut cmd);
        assert!(
            out.lines().last().unwrap().contains("s start"),
            "{out}{err}"
        );
        assert!(!ran.exists(), "zellij ran");
    }
}

// spec: SUB-14
#[test]
fn the_review_stops_the_waiting_background_session_of_its_issue_first() {
    let s = setup();
    let mut child = std::process::Command::new("sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let pid = child.id();
    std::thread::spawn(move || child.wait());
    Project::lock(&s.p.ws, "s1", &pid.to_string());
    Project::waiting(&s.p.ws, "s1", 1, "stop");
    let agents = Setup::agent("foo", &s.p.ws, "background", true);
    let claude = s.claude(
        &agents,
        &format!("[ \"$1\" = stop ] && kill -HUP {pid}; true"),
    );
    let (code, out, err) = s.ui(&claude, &["--review", "foo"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.starts_with("stopped session foo; ended session s1; started the review of foo in"),
        "{out}"
    );
}
