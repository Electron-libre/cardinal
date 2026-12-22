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

/// Records a finished review of everything since `base`.
fn review_from(dir: &Path, base: &str) {
    let args = format!("high git diff '{base}' -- ':/'");
    review_of(hook(), dir, "code-review", &args);
}

fn close(dir: &Path, stem: &str) -> (i32, String) {
    tool(dir, &["close-issue", &format!("issues/{stem}.md")])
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

    let (code, text) = close(dir, "foo");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains(&format!("review-target {base}")), "{text}");
    assert!(text.contains("separate agent"), "{text}");
    assert!(is_open(dir, "foo"));
    assert!(!dir.join("issues/done").exists());

    review_of(
        hook(),
        dir,
        "code-review",
        &format!("high git diff '{base}' -- ':/'"),
    );
    let (code, text) = close(dir, "foo");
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
    let (tmp, base) = project();
    let dir = tmp.path();
    let linked = tempfile::tempdir().unwrap();
    let linked = linked.path().join("ws");
    let path = linked.to_str().unwrap();
    sh(dir, &["worktree", "add", "-q", "-b", "ws", path]);
    assert_eq!(tool(&linked, &["issue-claim", "issues/foo.md"]).0, 0);
    issue(&linked, "foo", &format!("- Base commit: {base}\n"));
    for worktree in [dir, &linked] {
        fs::write(worktree.join("a.txt"), "two\n").unwrap();
    }
    assert_eq!(native_run(hook(), &linked, &[]).0, 0);
    assert_eq!(native_run(hook(), dir, &[]).0, 2);

    // closed on its branch, the claim is `merge pending`: the review of the issue is past, a new commit needs its own
    sh(&linked, &["checkout", "-q", "a.txt"]);
    let (code, text) = close(&linked, "foo");
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("merge pending"), "{text}");
    sh(&linked, &["commit", "-qam", "close foo"]);
    fs::write(linked.join("a.txt"), "two\n").unwrap();
    assert_eq!(native_run(hook(), &linked, &[]).0, 2);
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
    review_from(dir, &last);
    let (code, text) = close(dir, "foo");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("base of the issue"), "{text}");

    // a file added after the review, untracked or committed
    review_from(dir, &base);
    fs::write(dir.join("d.txt"), "late\n").unwrap();
    for committed in [false, true] {
        if committed {
            deliver(dir, "d.txt");
        }
        let (code, text) = close(dir, "foo");
        assert_eq!(code, 1, "{text}");
        assert!(text.contains("never saw d.txt"), "{text}");
        assert!(is_open(dir, "foo"));
    }

    // a base git does not know, of a validated plan
    issue(dir, "bar", "- Base commit: 0123456789abcdef\n");
    let bar = fs::read_to_string(dir.join("issues/bar.md")).unwrap();
    let bar = bar.replace("# Tracking\n", "# Tracking\n\nPlan: validated by x\n");
    fs::write(dir.join("issues/bar.md"), bar).unwrap();
    let (code, text) = close(dir, "bar");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("0123456789abcdef"), "{text}");
}

// spec: REV-25, REV-29
#[test]
fn one_review_covers_a_fix_and_every_issue_of_its_queue() {
    let (tmp, base) = project();
    let dir = tmp.path();
    fs::create_dir_all(dir.join(".claude")).unwrap();
    let config = "[project]\nroadmap = [\"ROADMAP.md\"]\n";
    fs::write(dir.join(".claude/cardinal.toml"), config).unwrap();
    let roadmap = "# Roadmap\n\n## M\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md)\n\n  - [bar](issues/bar.md)\n";
    fs::write(dir.join("ROADMAP.md"), roadmap).unwrap();
    sh(dir, &["add", ".claude", "ROADMAP.md"]);
    deliver(dir, "b.txt");
    let second = git(dir, &["rev-parse", "HEAD"]);
    issue(dir, "bar", &format!("- Base commit: `{second}`\n"));
    deliver(dir, "c.txt");
    sh(dir, &["add", "issues"]);
    review_from(dir, &base);
    fs::write(dir.join("b.txt"), "fixed\n").unwrap();
    sh(dir, &["commit", "-qam", "fix"]);
    // files of the user, uncommitted, which the closes leave as they are
    fs::write(dir.join("notes.txt"), "mine\n").unwrap();
    fs::write(dir.join("a.txt"), "mine\n").unwrap();
    review_from(dir, &base);
    // the first close rewrites the roadmap, which no review needs to see again
    for stem in ["foo", "bar"] {
        let (code, text) = close(dir, stem);
        assert_eq!(code, 0, "{text}");
        let roadmap = fs::read_to_string(dir.join("ROADMAP.md")).unwrap();
        assert!(roadmap.contains(&format!("issues/done/{stem}.md")));
        sh(dir, &["commit", "-qm", stem]);
    }
}

// spec: REV-29
#[test]
fn a_review_that_closed_an_issue_covers_no_later_work() {
    // the next issue, planned after the review or with the reviewed one, changes a file that review saw
    for planned_together in [false, true] {
        let (tmp, base) = project();
        let dir = tmp.path();
        fs::write(dir.join("a.txt"), "foo\n").unwrap();
        sh(dir, &["commit", "-qam", "foo work"]);
        review_from(dir, &base);
        assert_eq!(close(dir, "foo").0, 0);
        sh(dir, &["commit", "-qam", "close foo"]);
        let start = if planned_together {
            base
        } else {
            git(dir, &["rev-parse", "HEAD"])
        };
        issue(dir, "bar", &format!("- Base commit: {start}\n"));
        fs::write(dir.join("a.txt"), "bar\n").unwrap();
        sh(dir, &["commit", "-qam", "bar work"]);
        let (code, text) = close(dir, "bar");
        assert_eq!(code, 1, "planned together {planned_together}: {text}");
        review_from(dir, &start);
        assert_eq!(close(dir, "bar").0, 0);
    }
}

// spec: REV-29
#[test]
fn work_in_a_file_an_earlier_close_rewrote_waits_for_a_review() {
    let (tmp, base) = project();
    let dir = tmp.path();
    issue(dir, "bar", &format!("- Base commit: {base}\n"));
    fs::write(dir.join("doc.md"), "[foo](issues/foo.md)\n").unwrap();
    sh(dir, &["add", "doc.md", "issues"]);
    sh(dir, &["commit", "-qm", "foo work"]);
    review_from(dir, &base);
    assert_eq!(close(dir, "foo").0, 0);
    let doc = fs::read_to_string(dir.join("doc.md")).unwrap();
    assert!(doc.contains("issues/done/foo.md"), "{doc}");
    sh(dir, &["commit", "-qam", "close foo"]);
    fs::write(dir.join("doc.md"), doc + "bar work\n").unwrap();
    sh(dir, &["commit", "-qam", "bar work"]);
    let (code, text) = close(dir, "bar");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("doc.md changed since"), "{text}");
}

// spec: REV-24
#[test]
fn a_commit_no_close_will_check_waits_for_its_own_review() {
    let (tmp, base) = project();
    let dir = tmp.path();
    sh(dir, &["add", "issues"]);
    sh(dir, &["commit", "-qm", "plan"]);
    assert_eq!(tool(dir, &["issue-claim", "issues/foo.md"]).0, 0);
    fs::write(dir.join("a.txt"), "two\n").unwrap();
    assert_eq!(native_run(hook(), dir, &[]).0, 0);
    // on another branch than the one of the claim
    sh(dir, &["checkout", "-q", "-b", "hotfix"]);
    assert_eq!(native_run(hook(), dir, &[]).0, 2);
    sh(dir, &["checkout", "-q", "trunk"]);
    // with no base yet, none git resolves, then one
    let placeholder = "- Base commit: <set at validation>\n";
    let named = format!("- Base commit: {base}\n");
    for (decisions, code) in [("", 2), (placeholder, 2), (named.as_str(), 0)] {
        issue(dir, "foo", decisions);
        assert_eq!(native_run(hook(), dir, &[]).0, code, "{decisions}");
    }
}

// spec: REV-25
#[test]
fn the_review_of_another_branch_does_not_close_an_issue() {
    let (tmp, base) = project();
    let dir = tmp.path();
    issue(dir, "bar", &format!("- Base commit: {base}\n"));
    sh(dir, &["checkout", "-q", "-b", "foo"]);
    fs::write(dir.join("a.txt"), "foo\n").unwrap();
    sh(dir, &["commit", "-qam", "foo work"]);
    review_from(dir, &base);
    sh(dir, &["checkout", "-q", "-b", "bar", &base]);
    fs::write(dir.join("a.txt"), "bar\n").unwrap();
    sh(dir, &["commit", "-qm", "bar work", "--", "a.txt"]);
    let (code, text) = close(dir, "bar");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("this branch does not hold"), "{text}");
}

// spec: REV-25
#[test]
fn a_change_git_cannot_read_does_not_pass_for_none() {
    let (tmp, base) = project();
    let dir = tmp.path();
    deliver(dir, "b.txt");
    let tree = git(dir, &["rev-parse", &format!("{base}^{{tree}}")]);
    fs::remove_file(dir.join(format!(".git/objects/{}/{}", &tree[..2], &tree[2..]))).unwrap();
    let (code, text) = close(dir, "foo");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("git cannot tell what changed"), "{text}");
}

// spec: REV-25
#[test]
fn a_validated_plan_with_no_readable_base_does_not_close() {
    let (tmp, _) = project();
    let dir = tmp.path();
    deliver(dir, "b.txt");
    let text = "# foo\n\n# Tracking\n\nPlan: validated by x <x@y> on 2026-01-01\n\n## Decisions\n* Base commit: abc\n";
    fs::write(dir.join("issues/foo.md"), text).unwrap();
    let (code, text) = close(dir, "foo");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("- Base commit: <commit>"), "{text}");
}

// spec: REV-24, REV-28
#[test]
fn a_waiver_given_for_a_commit_of_a_claimed_issue_is_spent_by_it() {
    let (tmp, _) = project();
    let dir = tmp.path();
    assert_eq!(tool(dir, &["issue-claim", "issues/foo.md"]).0, 0);
    fs::write(waiver(dir), "").unwrap();
    fs::write(dir.join("b.txt"), "work\n").unwrap();
    assert_eq!(native_run(hook(), dir, &[]).0, 0);
    deliver(dir, "b.txt");
    let (code, text) = close(dir, "foo");
    assert_eq!(code, 1, "{text}");
}

// spec: REV-28
#[test]
fn an_issue_with_nothing_to_review_closes() {
    let closed = |prepare: &dyn Fn(&Path)| {
        let (tmp, _) = project();
        deliver(tmp.path(), "b.txt");
        prepare(tmp.path());
        close(tmp.path(), "foo")
    };
    let (code, text) = closed(&|_| {});
    assert_eq!(code, 1, "{text}");
    for decisions in ["", "- Base commit: <set at validation>\n"] {
        let (code, text) = closed(&|dir| issue(dir, "foo", decisions));
        assert_eq!(code, 0, "no plan: {text}");
        assert!(text.contains("not checked"), "{text}");
    }
    let (code, text) = closed(&|dir| {
        let head = git(dir, &["rev-parse", "HEAD"]);
        issue(dir, "foo", &format!("- Base commit: {head}\n"));
    });
    assert_eq!(code, 0, "nothing changed outside issues/: {text}");
    let (code, text) = closed(&|dir| {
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
    let (code, text) = close(dir, "foo");
    assert_eq!(code, 0, "waived: {text}");
    assert!(text.contains("waived its review"), "{text}");
    let stamp = fs::read_to_string(waiver(dir)).unwrap();
    assert_eq!(stamp, git(dir, &["rev-parse", "HEAD"]));
}
