//! The check of the native review gate: `cardinal check` reports a missing, modified or conflicting gate, and expects
//! the gate the lock records, no more (SYN-19, SYN-22, SYN-23).
#![cfg(unix)]

mod common;
mod gate_cli_common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use common::{gated, get, put, set_mode, snapshot, Home, RECORD};
use gate_cli_common::*;
use tempfile::TempDir;

const MISSING: &str = "missing: native review gate";
const MODIFIED: &str = "modified: native review gate";

// spec: SYN-23
#[test]
fn check_reports_a_missing_or_modified_gate() {
    let home = Home::new();
    let (_source, root) = synced(&home);
    assert_problems(&check(&home, &root, false), &[]);

    let managed = get(root.path(), ".git/hooks/pre-commit").unwrap();
    fs::write(pre_commit(&root), format!("{managed}# edited\n")).unwrap();
    assert_problems(&check(&home, &root, false), &[MODIFIED]);

    fs::write(pre_commit(&root), &managed).unwrap();
    set_mode(&pre_commit(&root), 0o644);
    assert_problems(&check(&home, &root, false), &[MODIFIED]);

    fs::remove_file(pre_commit(&root)).unwrap();
    assert_problems(&check(&home, &root, false), &[MISSING]);
    // a fresh clone of a CI run has no git hooks
    assert_problems(&check(&home, &root, true), &[]);
    // an empty `CI`, `0` or `false` is no CI run
    for value in ["", "0", "FALSE", " false "] {
        let run = home.harness_env(root.path(), &["check"], &[("CI", value)]);
        assert_problems(&run, &[MISSING]);
    }

    // a hook of the user without ours is a missing gate too
    user_hook(&root, 0);
    assert_problems(&check(&home, &root, false), &[MISSING]);
}

/// The line of `check`, and the error of `sync`, on a hook of the user and a `pre-commit.user` both in `root`.
fn conflict(root: &TempDir) -> String {
    let hooks = root.path().join(".git/hooks");
    let (hook, chained) = (hooks.join("pre-commit"), hooks.join("pre-commit.user"));
    let (hook, chained) = (hook.display(), chained.display());
    format!(
        "{hook} and {chained} both exist: merge them by hand into {chained} (replace it if it is a dangling link), remove {hook}, then run `cardinal sync`, which never overwrites a hook of yours"
    )
}

// spec: SYN-23
#[test]
fn check_names_the_chained_hook_conflict_sync_refuses() {
    let put_chained: [fn(&Path); 2] = [
        |root| put(root, ".git/hooks/pre-commit.user", "kept"),
        |root| symlink("missing", root.join(".git/hooks/pre-commit.user")).unwrap(),
    ];
    for put_chained in put_chained {
        let home = Home::new();
        let (_source, root) = synced(&home);
        user_hook(&root, 0);
        put_chained(root.path());
        let line = format!("conflict: {GATE} ({})", conflict(&root));
        assert_problems(&check(&home, &root, false), &[&line]);
        assert_problems(&check(&home, &root, true), &[]);
        let before = snapshot(root.path());
        let sync = home.harness(root.path(), &["sync"]);
        assert_ne!(sync.code, Some(0), "{sync:?}");
        assert!(sync.stderr.contains(&conflict(&root)), "{sync:?}");
        assert_eq!(snapshot(root.path()), before);
    }
    // the merge the line asks for is one `sync` installs
    let home = Home::new();
    let (_source, root) = synced(&home);
    user_hook(&root, 0);
    put(root.path(), ".git/hooks/pre-commit.user", "kept");
    fs::rename(
        pre_commit(&root),
        root.path().join(".git/hooks/pre-commit.user"),
    )
    .unwrap();
    home.ok(root.path(), &["sync"]);
    assert_problems(&check(&home, &root, false), &[]);
}

// spec: SYN-19, SYN-23
#[test]
fn an_install_killed_between_the_link_and_the_rename_is_finished() {
    let home = Home::new();
    let (_source, root) = synced(&home);
    user_hook(&root, 0);
    // what a `sync` killed after linking the hook of the user as `pre-commit.user` leaves
    let chained = root.path().join(".git/hooks/pre-commit.user");
    fs::hard_link(pre_commit(&root), &chained).unwrap();
    put(root.path(), ".git/hooks/pre-commit.cardinal-new", "staged");
    assert_problems(&check(&home, &root, false), &[MISSING]);
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), Some("added"), "{sync:?}");
    // the move was the killed run's
    assert_eq!(sync.outcome(MOVED), None, "{sync:?}");
    assert!(get(root.path(), ".git/hooks/pre-commit")
        .unwrap()
        .contains("native review gate"));
    assert!(get(root.path(), ".git/hooks/pre-commit.user")
        .unwrap()
        .contains("user"));
    assert!(!root
        .path()
        .join(".git/hooks/pre-commit.cardinal-new")
        .exists());
    assert_problems(&check(&home, &root, false), &[]);
    let bin = fake_cardinal(0);
    assert_eq!(run_hook(&home, &root, bin.path(), &["a"]).code, Some(0));
    assert_eq!(get(root.path(), "ran").as_deref(), Some("user a\n"));
}

// spec: SYN-22, SYN-23
#[test]
fn a_review_hook_named_before_the_rename_gets_no_gate() {
    let home = Home::new();
    let (source, root) = gated(&home);
    let old = RECORD.replacen("cardinal", "harness", 1);
    let fragment = serde_json::json!({"hooks": {"PostToolUse": [{"matcher": "Skill", "hooks": [
        {"type": "command", "command": old}]}]}});
    put(
        source.path(),
        "entries/.claude/settings.json",
        &fragment.to_string(),
    );
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), None, "{sync:?}");
    assert!(!pre_commit(&root).exists());
    assert_problems(&check(&home, &root, false), &[]);
}

// spec: SYN-23
#[test]
fn check_expects_the_gate_the_lock_records_even_once_out_of_the_settings() {
    let home = Home::new();
    let (_source, root) = synced(&home);
    fs::remove_file(pre_commit(&root)).unwrap();
    put(root.path(), ".claude/settings.json", "{}");
    let entry = format!(".claude/settings.json hook PostToolUse Skill {RECORD}");
    let missing_entry = format!("missing: {entry}");
    assert_problems(&check(&home, &root, false), &[&missing_entry, MISSING]);
    // a fresh clone of a CI run has no git hooks
    assert_problems(&check(&home, &root, true), &[&missing_entry]);
}

// spec: SYN-23
#[test]
fn check_expects_no_gate_it_cannot_or_need_not_install() {
    let home = Home::new();
    // core.hooksPath set
    let (_source, root) = synced(&home);
    fs::remove_file(pre_commit(&root)).unwrap();
    home.git(root.path(), &["config", "core.hooksPath", ".githooks"]);
    assert_problems(&check(&home, &root, false), &[]);

    // a source that manages no hook of the review gate
    let (source, root) = gated(&home);
    fs::remove_file(source.path().join("entries/.claude/settings.json")).unwrap();
    home.ok(root.path(), &["sync"]);
    assert_problems(&check(&home, &root, false), &[]);

    // not a repository
    let (_source, root) = gated(&home);
    fs::remove_dir_all(root.path().join(".git")).unwrap();
    home.ok(root.path(), &["sync"]);
    assert_problems(&check(&home, &root, false), &[]);
}

// spec: SYN-22, SYN-23
#[test]
fn a_source_of_an_older_revision_still_gets_and_checks_the_gate() {
    let home = Home::new();
    let (source, root) = gated(&home);
    fs::remove_file(source.path().join("entries/.claude/settings.json")).unwrap();
    put(
        source.path(),
        &format!("files/{LEGACY_HOOK}"),
        "// the review hook",
    );
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), Some("added"), "{sync:?}");
    fs::remove_file(pre_commit(&root)).unwrap();
    assert_problems(&check(&home, &root, false), &[MISSING]);
    // even with its hook script deleted since
    fs::remove_file(root.path().join(LEGACY_HOOK)).unwrap();
    assert_problems(
        &check(&home, &root, false),
        &[&format!("missing: {LEGACY_HOOK}"), MISSING],
    );
}
