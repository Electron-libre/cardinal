//! Behavior test for `cardinal tool review-gate record`: which end of a `code-review` call counts as a review, and what
//! its marker holds (ADR 0041).

mod review_gate_common;

use review_gate_common::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn hook() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_cardinal"))
}

/// A repository of two commits, `a.txt` then `b.txt`, with `c.txt` untracked.
fn project() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    sh(tmp.path(), &["init", "-q", "."]);
    for name in ["a.txt", "b.txt"] {
        fs::write(tmp.path().join(name), "one\n").unwrap();
        sh(tmp.path(), &["add", name]);
        sh(tmp.path(), &["commit", "-qm", name]);
    }
    fs::write(tmp.path().join("c.txt"), "one\n").unwrap();
    tmp
}

fn marker(project: &Path) -> PathBuf {
    git_dir_of(project).join("claude-code-review.json")
}

fn commit_of(project: &Path, revision: &str) -> String {
    let out = Command::new("git")
        .args(["rev-parse", revision])
        .current_dir(project)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

// spec: REV-23, REV-27
#[test]
fn only_a_review_that_returned_its_findings_counts() {
    let tmp = project();
    let project = tmp.path();
    let launched = |response: serde_json::Value| {
        let mut event = review_event(project, "code-review", "low");
        event["tool_response"] = response;
        run(hook(), "record", project, &event)
    };
    let inline = serde_json::json!({"success": true, "commandName": "code-review"});
    let background = serde_json::json!({
        "success": true, "commandName": "code-review", "status": "forked", "background": true, "agentId": "a1",
        "result": "Running in the background as @code-review"
    });

    for response in [&inline, &background] {
        let (code, stderr) = launched(response.clone());
        assert_eq!(code, 2, "{response}");
        assert!(stderr.contains("does not count"), "{stderr}");
        assert!(stderr.contains("separate agent"), "{stderr}");
        assert!(!marker(project).exists(), "{response}");
    }

    review_done(hook(), project, "code-review");
    let recorded = fs::read_to_string(marker(project)).unwrap();
    assert_eq!(native_run(hook(), project, &[]).0, 0);
    fs::write(project.join("d.txt"), "one\n").unwrap();
    launched(inline);
    assert_eq!(fs::read_to_string(marker(project)).unwrap(), recorded);
}

// spec: REV-10
#[test]
fn the_refusal_asks_for_a_review_by_a_separate_agent() {
    let tmp = project();
    let (code, stderr) = native_run(hook(), tmp.path(), &[]);
    assert_eq!(code, 2);
    assert!(stderr.contains("/code-review low"), "{stderr}");
    assert!(stderr.contains("separate agent"), "{stderr}");
    // the marker is taken when the review returns: what changed meanwhile would pass as reviewed
    assert!(stderr.contains("Change no file until"), "{stderr}");
}

// spec: REV-26
#[test]
fn the_marker_holds_the_base_of_the_review_and_the_files_since() {
    let tmp = project();
    let project = tmp.path();
    let first = commit_of(project, "HEAD~1");
    let head = commit_of(project, "HEAD");
    let cases = [
        (
            format!("high git diff '{first}' -- ':/'"),
            &first,
            vec!["b.txt", "c.txt"],
        ),
        (
            format!("high --fix the change of: git diff {first} -- :/"),
            &first,
            vec!["b.txt", "c.txt"],
        ),
        // an agent may wrap the command
        (
            format!("high `git diff '{first}' -- ':/'`"),
            &first,
            vec!["b.txt", "c.txt"],
        ),
        (
            format!("high \"git diff {first} -- :/\""),
            &first,
            vec!["b.txt", "c.txt"],
        ),
        // both can be read as the commit alone, which is not the base of what follows it
        (format!("high {first}"), &head, vec!["c.txt"]),
        (format!("high '{first}' -- ':/'"), &head, vec!["c.txt"]),
        ("low".to_string(), &head, vec!["c.txt"]),
        (
            "low git diff no-such-revision -- :/".to_string(),
            &head,
            vec!["c.txt"],
        ),
        (String::new(), &head, vec!["c.txt"]),
    ];
    for (args, base, seen) in cases {
        review_of(hook(), project, "code-review", &args);
        let text = fs::read_to_string(marker(project)).unwrap();
        let marker: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(marker["base"], **base, "{args}");
        assert_eq!(marker["seen"], serde_json::json!(seen), "{args}");
        assert_eq!(marker["head"], *head, "{args}");
        assert_eq!(marker["files"], serde_json::json!(["c.txt"]), "{args}");
    }
}
