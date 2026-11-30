//! The removal of the native review gate: `sync` removes it once the source no longer manages it or the project turns
//! it off, and gives the chained hook of the user back (SYN-60, FEA-24, FEA-25).
#![cfg(unix)]

mod common;
mod gate_cli_common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use common::{executable, gated, get, put, script, snapshot, Home, CONFIG, RECORD};
use gate_cli_common::*;
use tempfile::TempDir;

const RESTORED: &str = "pre-commit.user -> pre-commit";

/// Make the source of `gated` manage no hook of the review gate any more.
fn drop_gate(source: &TempDir) {
    put(source.path(), "entries/.claude/settings.json", "{}");
}

// spec: SYN-60
#[test]
fn sync_removes_the_gate_once_the_source_no_longer_manages_it() {
    let home = Home::new();
    let (source, root) = synced(&home);
    drop_gate(&source);
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), Some("removed"), "{sync:?}");
    assert_eq!(sync.outcome(RESTORED), None, "{sync:?}");
    assert!(fs::symlink_metadata(pre_commit(&root)).is_err());
    assert_eq!(home.ok(root.path(), &["sync"]).outcome(GATE), None);

    // an edited gate, or one of the revisions that wrote the other mark, is ours too
    for (from, to) in [
        ("cardinal: review", "x"),
        ("# harness: native", "# cardinal: native"),
    ] {
        let (source, root) = synced(&home);
        let managed = get(root.path(), ".git/hooks/pre-commit").unwrap();
        fs::write(pre_commit(&root), managed.replace(from, to)).unwrap();
        drop_gate(&source);
        let sync = home.ok(root.path(), &["sync"]);
        assert_eq!(sync.outcome(GATE), Some("removed"), "{to}: {sync:?}");
        assert!(fs::symlink_metadata(pre_commit(&root)).is_err(), "{to}");
    }
}

// spec: SYN-60
#[test]
fn removing_the_gate_gives_the_chained_hook_of_the_user_back() {
    let home = Home::new();
    let (source, root) = gated(&home);
    user_hook(&root, 1);
    let user = get(root.path(), ".git/hooks/pre-commit").unwrap();
    home.ok(root.path(), &["sync"]);
    drop_gate(&source);
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), Some("removed"), "{sync:?}");
    assert_eq!(sync.outcome(RESTORED), Some("moved"), "{sync:?}");
    assert_eq!(
        get(root.path(), ".git/hooks/pre-commit").as_deref(),
        Some(user.as_str())
    );
    assert!(executable(&pre_commit(&root)));
    assert!(!root.path().join(".git/hooks/pre-commit.user").exists());
    // the user's hook runs as the commit's hook again
    let hook = run_hook(&home, &root, Path::new("/usr/bin:/bin"), &["x"]);
    assert_eq!(hook.code, Some(1), "{hook:?}");
    assert_eq!(get(root.path(), "ran").as_deref(), Some("user x\n"));
}

// spec: SYN-60
#[test]
fn removing_the_gate_gives_a_symlinked_hook_of_the_user_back_as_a_link() {
    let home = Home::new();
    let (source, root) = gated(&home);
    script(&root.path().join("scripts/hook"), "echo linked >> ran\n");
    fs::create_dir_all(root.path().join(".git/hooks")).unwrap();
    symlink("../../scripts/hook", pre_commit(&root)).unwrap();
    home.ok(root.path(), &["sync"]);
    drop_gate(&source);
    home.ok(root.path(), &["sync"]);
    assert!(fs::symlink_metadata(pre_commit(&root))
        .unwrap()
        .is_symlink());
    assert_eq!(
        fs::canonicalize(pre_commit(&root)).unwrap(),
        fs::canonicalize(root.path().join("scripts/hook")).unwrap()
    );
}

// spec: SYN-60
#[test]
fn without_the_gate_sync_leaves_the_hooks_of_the_user_alone() {
    let home = Home::new();
    // a hook of the user that is not ours
    let (source, root) = gated(&home);
    drop_gate(&source);
    user_hook(&root, 0);
    let hooks = root.path().join(".git/hooks");
    put(&hooks, "pre-commit.user", "#!/bin/sh\n");
    let before = snapshot(&hooks);
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), None, "{sync:?}");
    assert_eq!(snapshot(&hooks), before);

    // a `pre-commit.user` alone, with no gate
    fs::remove_file(pre_commit(&root)).unwrap();
    let before = snapshot(&hooks);
    assert_eq!(home.ok(root.path(), &["sync"]).outcome(RESTORED), None);
    assert_eq!(snapshot(&hooks), before);

    // core.hooksPath set: the gate under .git/hooks is not the one git runs, it stays
    let (source, root) = synced(&home);
    home.git(root.path(), &["config", "core.hooksPath", ".githooks"]);
    drop_gate(&source);
    let hooks = root.path().join(".git/hooks");
    let before = snapshot(&hooks);
    assert_eq!(home.ok(root.path(), &["sync"]).outcome(GATE), None);
    assert_eq!(snapshot(&hooks), before);
}

// spec: SYN-60
#[test]
fn dry_run_reports_the_removal_and_writes_nothing() {
    let home = Home::new();
    let (source, root) = gated(&home);
    user_hook(&root, 0);
    home.ok(root.path(), &["sync"]);
    drop_gate(&source);
    let hooks = root.path().join(".git/hooks");
    let before = snapshot(&hooks);
    let dry = home.ok(root.path(), &["sync", "--dry-run"]);
    assert_eq!(dry.outcome(GATE), Some("removed"), "{dry:?}");
    assert_eq!(dry.outcome(RESTORED), Some("moved"), "{dry:?}");
    assert_eq!(snapshot(&hooks), before);
}

/// Set `disabled` in the `[cardinal]` table of the project's configuration.
fn disable(root: &TempDir, value: &str) {
    let config = get(root.path(), CONFIG).unwrap();
    let config: String = config
        .lines()
        .filter(|l| !l.starts_with("disabled = "))
        .flat_map(|l| [l, "\n"])
        .collect();
    let config = config.replacen(
        "[cardinal]\n",
        &format!("[cardinal]\ndisabled = {value}\n"),
        1,
    );
    put(root.path(), CONFIG, &config);
}

// spec: FEA-24, FEA-25, SYN-60
#[test]
fn a_review_gate_turned_off_is_removed_and_checked_no_more() {
    let home = Home::new();
    let (source, root) = gated(&home);
    let entry = format!("hook PostToolUse Skill {RECORD}");
    put(
        source.path(),
        "features.toml",
        &format!("[review-gate]\nentries = [\"{entry}\"]\n"),
    );
    user_hook(&root, 0);
    let sync = home.ok(root.path(), &["sync"]);
    // the source manages no deny rule of the waiver: the warnings of SYN-24
    assert!(sync.stderr.contains("lacks the deny rule"), "{sync:?}");

    disable(&root, "[\"review-gate\"]");
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), Some("removed"), "{sync:?}");
    assert_eq!(sync.outcome(RESTORED), Some("moved"), "{sync:?}");
    assert!(!sync.stderr.contains("deny rule"), "{sync:?}");
    let run = check(&home, &root, false);
    assert_problems(&run, &[]);
    assert!(!run.stderr.contains("deny rule"), "{run:?}");
    // no gate is expected any more, not even a missing one
    fs::remove_file(pre_commit(&root)).unwrap();
    assert_problems(&check(&home, &root, false), &[]);
    user_hook(&root, 0);

    // turned on again: the gate is back, the user's hook chained again
    disable(&root, "[]");
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), Some("added"), "{sync:?}");
    assert_eq!(sync.outcome(MOVED), Some("moved"), "{sync:?}");
}

// spec: SYN-60
#[test]
fn a_gate_whose_settings_are_left_alone_stays() {
    let home = Home::new();
    let (source, root) = synced(&home);
    // settings sync cannot read keep the review hook, and the lock records it still
    put(root.path(), ".claude/settings.json", "{ not json");
    drop_gate(&source);
    let sync = home.ok(root.path(), &["sync"]);
    assert_eq!(sync.outcome(GATE), None, "{sync:?}");
    assert!(get(root.path(), ".git/hooks/pre-commit").is_some_and(|t| t.contains(GATE)));
}
