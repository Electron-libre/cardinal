//! Behavior test for the review of a whole issue: the commits of a claimed issue wait for no review, `close-issue`
//! does (ADR 0041).

mod review_gate_common;

use review_gate_common::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn hook() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_cardinal"))
}

/// The stdout of `git args`, trimmed.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Exit code, stdout and stderr of `cardinal tool args` in `dir`, as a live Claude Code session.
fn tool(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(hook())
        .arg("tool")
        .args(args)
        .current_dir(dir)
        .env("CLAUDE_CODE_SESSION_ID", "s1")
        .env("CLAUDE_PID", std::process::id().to_string())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap_or(-1), text.into_owned())
}

/// A repository with the issue `foo` whose tracking names its base, and its base.
fn project() -> (tempfile::TempDir, String) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    sh(dir, &["init", "-q", "-b", "trunk", "."]);
    fs::create_dir_all(dir.join("issues")).unwrap();
    fs::write(dir.join("a.txt"), "one\n").unwrap();
    issue(dir, "foo", "");
    sh(dir, &["add", "a.txt", "issues"]);
    sh(dir, &["commit", "-qm", "init"]);
    let base = git(dir, &["rev-parse", "HEAD"]);
    issue(dir, "foo", &format!("- Base commit: {base}\n"));
    (tmp, base)
}

fn issue(dir: &Path, stem: &str, decisions: &str) {
    let text = format!("# {stem}\n\n# Tracking\n\n## Decisions\n- Mode: autonomous\n{decisions}");
    fs::write(dir.join(format!("issues/{stem}.md")), text).unwrap();
}

/// Commits `name` as a deliverable, past any hook.
fn deliver(dir: &Path, name: &str) {
    fs::write(dir.join(name), "work\n").unwrap();
    sh(dir, &["add", name]);
    sh(dir, &["commit", "-qm", name]);
}

fn waiver(dir: &Path) -> PathBuf {
    git_dir_of(dir).join(["claude-review", "waived"].join("-"))
}

fn is_open(dir: &Path, stem: &str) -> bool {
    dir.join(format!("issues/{stem}.md")).exists()
        && !dir.join(format!("issues/done/{stem}.md")).exists()
}

// spec: REV-H1, REV-24, REV-25
#[test]
fn an_issue_is_reviewed_once_as_a_whole_before_it_closes() {
    let (tmp, base) = project();
    let dir = tmp.path();
    assert_eq!(tool(dir, &["issue-claim", "issues/foo.md"]).0, 0);
    for name in ["b.txt", "c.txt"] {
        fs::write(dir.join(name), "work\n").unwrap();
        assert_eq!(native_run(hook(), dir, &[]).0, 0, "{name}");
        deliver(dir, name);
    }

    let (code, text) = tool(dir, &["close-issue", "issues/foo.md"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains(&format!("review-target {base}")), "{text}");
    assert!(text.contains("separate agent"), "{text}");
    assert!(is_open(dir, "foo"));
    assert!(!dir.join("issues/done").exists());

    review_of(
        hook(),
        dir,
        "code-review",
        &format!("high '{base}' -- ':/'"),
    );
    let (code, text) = tool(dir, &["close-issue", "issues/foo.md"]);
    assert_eq!(code, 0, "{text}");
    assert!(!is_open(dir, "foo"));
}

// spec: REV-H2, REV-9, REV-10
#[test]
fn a_change_outside_any_issue_waits_for_its_own_review() {
    let (tmp, _) = project();
    let dir = tmp.path();
    fs::write(dir.join("a.txt"), "two\n").unwrap();
    let (code, text) = native_run(hook(), dir, &[]);
    assert_eq!(code, 2);
    assert!(text.contains("/code-review low"), "{text}");
    review_done(hook(), dir, "code-review");
    assert_eq!(native_run(hook(), dir, &[]).0, 0);
}

// spec: REV-24
#[test]
fn only_a_claim_of_this_worktree_lets_a_commit_through() {
    let (tmp, _) = project();
    let dir = tmp.path();
    let linked = tempfile::tempdir().unwrap();
    let linked = linked.path().join("ws");
    let path = linked.to_str().unwrap();
    sh(dir, &["worktree", "add", "-q", "-b", "ws", path]);
    assert_eq!(tool(&linked, &["issue-claim", "issues/foo.md"]).0, 0);
    for worktree in [dir, &linked] {
        fs::write(worktree.join("a.txt"), "two\n").unwrap();
    }
    assert_eq!(native_run(hook(), &linked, &[]).0, 0);
    assert_eq!(native_run(hook(), dir, &[]).0, 2);

    // closed on its branch, the claim is `merge pending`: the commits before the merge still go through
    sh(&linked, &["checkout", "-q", "a.txt"]);
    let (code, text) = tool(&linked, &["close-issue", "issues/foo.md"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("merge pending"), "{text}");
    fs::write(linked.join("a.txt"), "two\n").unwrap();
    assert_eq!(native_run(hook(), &linked, &[]).0, 0);
}

// spec: REV-25
#[test]
fn the_close_is_refused_for_what_the_review_never_saw() {
    let (tmp, base) = project();
    let dir = tmp.path();
    deliver(dir, "b.txt");
    let last = git(dir, &["rev-parse", "HEAD"]);
    deliver(dir, "c.txt");

    // a review of the last commit only
    review_of(hook(), dir, "code-review", &format!("high {last}"));
    let (code, text) = tool(dir, &["close-issue", "issues/foo.md"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("base of the issue"), "{text}");

    // a file added after the review, untracked or committed
    review_of(hook(), dir, "code-review", &format!("high {base}"));
    fs::write(dir.join("d.txt"), "late\n").unwrap();
    for committed in [false, true] {
        if committed {
            deliver(dir, "d.txt");
        }
        let (code, text) = tool(dir, &["close-issue", "issues/foo.md"]);
        assert_eq!(code, 1, "{text}");
        assert!(text.contains("never saw d.txt"), "{text}");
        assert!(is_open(dir, "foo"));
    }

    // a base git does not know
    issue(dir, "bar", "- Base commit: 0123456789abcdef\n");
    let (code, text) = tool(dir, &["close-issue", "issues/bar.md"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("0123456789abcdef"), "{text}");
}

// spec: REV-25
#[test]
fn a_fix_in_a_reviewed_file_and_the_next_issue_of_a_queue_stay_covered() {
    let (tmp, base) = project();
    let dir = tmp.path();
    deliver(dir, "b.txt");
    let second = git(dir, &["rev-parse", "HEAD"]);
    issue(dir, "bar", &format!("- Base commit: `{second}`\n"));
    deliver(dir, "c.txt");
    review_of(hook(), dir, "code-review", &format!("high {base}"));
    fs::write(dir.join("b.txt"), "fixed\n").unwrap();
    for stem in ["foo", "bar"] {
        let (code, text) = tool(dir, &["close-issue", &format!("issues/{stem}.md")]);
        assert_eq!(code, 0, "{text}");
    }
}

// spec: REV-28
#[test]
fn an_issue_with_nothing_to_review_closes() {
    let close = |prepare: &dyn Fn(&Path)| {
        let (tmp, _) = project();
        deliver(tmp.path(), "b.txt");
        prepare(tmp.path());
        tool(tmp.path(), &["close-issue", "issues/foo.md"])
    };
    let (code, text) = close(&|_| {});
    assert_eq!(code, 1, "{text}");
    let (code, text) = close(&|dir| issue(dir, "foo", ""));
    assert_eq!(code, 0, "no base: {text}");
    let (code, text) = close(&|dir| {
        let head = git(dir, &["rev-parse", "HEAD"]);
        issue(dir, "foo", &format!("- Base commit: {head}\n"));
    });
    assert_eq!(code, 0, "nothing changed outside issues/: {text}");
    let (code, text) = close(&|dir| {
        fs::create_dir_all(dir.join(".claude")).unwrap();
        let off = "[cardinal]\ndisabled = [\"review-gate\"]\n";
        fs::write(dir.join(".claude/cardinal.toml"), off).unwrap();
    });
    assert_eq!(code, 0, "gate off: {text}");

    // the waiver is stamped, then spent by the commit of the close
    let (tmp, _) = project();
    let dir = tmp.path();
    deliver(dir, "b.txt");
    fs::write(waiver(dir), "").unwrap();
    let (code, text) = tool(dir, &["close-issue", "issues/foo.md"]);
    assert_eq!(code, 0, "waived: {text}");
    let stamp = fs::read_to_string(waiver(dir)).unwrap();
    assert_eq!(stamp, git(dir, &["rev-parse", "HEAD"]));
}
