//! Behavior test for `cardinal tool rebase-issue`: the rebase of the branch of a `merge pending` issue onto the trunk,
//! in its worktree, against throwaway git repositories.

mod common;

use common::git;
use common::rebase::{
    commit, dead_pid, push_foo_behind_origin_trunk, rebase, rebase_args, Repo, ROADMAP,
};

use std::os::unix::fs::PermissionsExt;

// spec: RBI-H1
// spec: RBI-1
#[test]
fn rebases_a_diverged_branch_in_its_worktree() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    let trunk = r.rev("trunk");
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("rebased foo onto trunk"), "{out}");
    assert_eq!(git(&r.main, &["merge-base", "trunk", "foo"]), trunk);
    assert_eq!(git(&r.ws, &["rev-parse", "HEAD"]), r.rev("foo"));
    assert!(r.ws.join("other.txt").is_file());
    assert_eq!(git(&r.ws, &["status", "--porcelain"]), "");
    assert_eq!(r.rev("trunk"), trunk, "the trunk never moves");
}

// spec: RBI-1
#[test]
fn rewrites_nothing_on_a_branch_that_holds_the_trunk() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    let foo = r.rev("foo");
    let (code, out, _) = rebase(&r.ws, "", "foo");
    assert_eq!(code, Some(0));
    assert!(out.contains("foo already holds trunk"), "{out}");
    assert_eq!(r.rev("foo"), foo);
}

// spec: RBI-H2
// spec: RBI-2
#[test]
fn settles_lines_added_to_the_same_list_on_both_sides() {
    let r = Repo::new();
    let with = |extra: &str| {
        ROADMAP.replace(
            "  - issues/old.md\n",
            &format!("  - issues/old.md\n{extra}"),
        )
    };
    commit(&r.ws, "ROADMAP.md", &with("  - issues/b.md\n"));
    commit(&r.main, "ROADMAP.md", &with("  - issues/a.md\n"));
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("settled ROADMAP.md"), "{out}");
    assert!(out.contains("rebased foo onto trunk"), "{out}");
    let text = std::fs::read_to_string(r.ws.join("ROADMAP.md")).unwrap();
    assert_eq!(text, with("  - issues/a.md\n  - issues/b.md\n"));
    assert_eq!(git(&r.ws, &["status", "--porcelain"]), "");
    assert!(!r.rebase_in_progress());
}

// spec: RBI-3
#[test]
fn aborts_on_a_line_changed_on_both_sides() {
    let r = Repo::new();
    commit(&r.ws, "README.md", "one\nTWO-branch\nthree\n");
    commit(&r.main, "README.md", "one\nTWO-trunk\nthree\n");
    let foo = r.rev("foo");
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        err.contains("foo: conflict in README.md: rebase aborted, settle it in"),
        "{err}"
    );
    assert!(err.contains(r.ws.to_str().unwrap()), "{err}");
    assert_eq!(r.rev("foo"), foo);
    assert!(!r.rebase_in_progress());
    assert_eq!(git(&r.ws, &["status", "--porcelain"]), "");
}

// spec: RBI-3
#[test]
fn names_only_the_files_it_could_not_settle() {
    let r = Repo::new();
    let with = |extra: &str| {
        ROADMAP.replace(
            "  - issues/old.md\n",
            &format!("  - issues/old.md\n{extra}"),
        )
    };
    std::fs::write(r.ws.join("README.md"), "one\nTWO-branch\nthree\n").unwrap();
    commit(&r.ws, "ROADMAP.md", &with("  - issues/b.md\n"));
    std::fs::write(r.main.join("README.md"), "one\nTWO-trunk\nthree\n").unwrap();
    commit(&r.main, "ROADMAP.md", &with("  - issues/a.md\n"));
    let (code, _, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("foo: conflict in README.md: rebase aborted"),
        "{err}"
    );
    assert!(!err.contains("ROADMAP.md"), "{err}");
    assert!(!r.rebase_in_progress());
}

// spec: RBI-3
#[test]
fn aborts_on_a_file_deleted_on_one_side_and_changed_on_the_other() {
    let r = Repo::new();
    commit(&r.ws, "README.md", "one\ntwo\nthree\nfour\n");
    git(&r.main, &["rm", "-q", "README.md"]);
    git(&r.main, &["commit", "-qm", "rm", "--no-verify"]);
    let (code, _, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("conflict in README.md"), "{err}");
    assert!(!r.rebase_in_progress());
}

// spec: RBI-4
#[test]
fn refuses_a_worktree_with_an_untracked_file() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    std::fs::write(r.ws.join("stray.txt"), "s").unwrap();
    let foo = r.rev("foo");
    let (code, _, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1));
    assert!(
        err.contains(&format!(
            "worktree {} has uncommitted changes or untracked files",
            r.ws.display()
        )),
        "{err}"
    );
    assert_eq!(r.rev("foo"), foo);
}

// spec: RBI-4
#[test]
fn refuses_a_worktree_another_running_session_holds() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    let foo = r.rev("foo");
    r.lock("live", std::process::id());
    let (code, _, err) = rebase(&r.main, "other", "foo");
    assert_eq!(code, Some(1));
    assert!(
        err.contains(&format!("session live works in {}", r.ws.display())),
        "{err}"
    );
    assert_eq!(r.rev("foo"), foo);
    let (code, out, err) = rebase(&r.ws, "live", "foo");
    assert_eq!(
        code,
        Some(0),
        "the holder rebases its own worktree: {out}{err}"
    );
}

// spec: RBI-4
#[test]
fn rebases_a_worktree_whose_session_ended() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    r.lock("gone", dead_pid());
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
}

// spec: RBI-4
#[test]
fn rebases_a_worktree_whose_pid_another_process_took() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    let lock = r.lock("gone", std::process::id());
    // long before the test binary started, however long it ran
    let written = std::time::UNIX_EPOCH + std::time::Duration::from_hours(24);
    std::fs::File::options()
        .write(true)
        .open(&lock)
        .unwrap()
        .set_modified(written)
        .unwrap();
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
}

// spec: RBI-4
#[test]
fn refuses_a_pushed_branch() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    let foo = r.rev("foo");
    git(&r.main, &["update-ref", "refs/remotes/origin/foo", &foo]);
    let (code, _, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1));
    assert!(err.contains("foo was pushed: rebase it by hand"), "{err}");
    assert_eq!(r.rev("foo"), foo);
}

// spec: RBI-4
#[test]
fn refuses_an_issue_that_is_not_merge_pending() {
    let r = Repo::new();
    let (code, _, err) = rebase(&r.main, "", "bar");
    assert_eq!(code, Some(1));
    assert!(err.contains("bar: not merge pending"), "{err}");
}

// spec: RBI-4
#[test]
fn refuses_a_branch_checked_out_nowhere() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    git(&r.ws, &["checkout", "-q", "--detach"]);
    let (code, _, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1));
    assert!(err.contains("foo is checked out in no worktree"), "{err}");
}

// spec: RBI-3
#[test]
fn aborts_on_a_binary_file_changed_on_both_sides() {
    let r = Repo::new();
    commit(&r.main, "logo.bin", "\0base\n");
    git(&r.ws, &["rebase", "-q", "trunk"]);
    commit(&r.ws, "logo.bin", "\0base\n\0branch\n");
    commit(&r.main, "logo.bin", "\0base\n\0trunk\n");
    let foo = r.rev("foo");
    let (code, _, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("foo: conflict in logo.bin: rebase aborted"),
        "{err}"
    );
    assert_eq!(r.rev("foo"), foo);
    assert!(!r.rebase_in_progress());
    let kept = std::fs::read(r.ws.join("logo.bin")).unwrap();
    assert_eq!(kept, b"\0base\n\0branch\n");
    assert_eq!(git(&r.ws, &["status", "--porcelain"]), "");
}

// spec: RBI-4
#[test]
fn refuses_a_worktree_with_a_modified_tracked_file() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    std::fs::write(r.ws.join("README.md"), "changed\n").unwrap();
    let foo = r.rev("foo");
    let (code, _, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(1));
    let why = format!(
        "worktree {} has uncommitted changes or untracked files",
        r.ws.display()
    );
    assert!(err.contains(&why), "{err}");
    assert_eq!(r.rev("foo"), foo);
}

// spec: RBI-4
#[test]
fn refuses_a_branch_that_is_the_trunk() {
    let r = Repo::new();
    r.claim("bar", "trunk", &r.main);
    let trunk = r.rev("trunk");
    let (code, _, err) = rebase(&r.main, "", "bar");
    assert_eq!(code, Some(1));
    assert!(err.contains("trunk is the trunk"), "{err}");
    assert_eq!(r.rev("trunk"), trunk);
}

// spec: RBI-4
#[test]
fn refuses_a_main_worktree_not_on_a_branch() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    commit(&r.main, "other.txt", "o\n");
    git(&r.main, &["checkout", "-q", "--detach"]);
    let foo = r.rev("foo");
    let (code, _, err) = rebase(&r.ws, "", "foo");
    assert_eq!(code, Some(1));
    assert!(err.contains("main worktree not on a branch"), "{err}");
    assert_eq!(r.rev("foo"), foo);
}

// spec: RBI-4
#[test]
fn refuses_a_bare_repository() {
    let r = Repo::new();
    let bare = r.main.with_file_name("bare.git");
    let (from, to) = (r.main.to_str().unwrap(), bare.to_str().unwrap());
    git(&r.main, &["clone", "-q", "--mirror", from, to]);
    let (code, _, err) = rebase(&bare, "", "foo");
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("no main worktree: the repository is bare"),
        "{err}"
    );
}

// spec: RBI-5
#[test]
fn runs_no_hook_on_the_commits_it_replays() {
    let r = Repo::new();
    let with = |extra: &str| {
        ROADMAP.replace(
            "  - issues/old.md\n",
            &format!("  - issues/old.md\n{extra}"),
        )
    };
    commit(&r.ws, "ROADMAP.md", &with("  - issues/b.md\n"));
    commit(&r.main, "ROADMAP.md", &with("  - issues/a.md\n"));
    let hooks = r.main.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    for hook in ["pre-commit", "commit-msg", "pre-rebase"] {
        let path = hooks.join(hook);
        std::fs::write(&path, "#!/bin/sh\nexit 1\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("settled ROADMAP.md"), "{out}");
}

// spec: RBI-2
#[test]
fn keeps_once_the_lines_both_sides_added_alike() {
    let r = Repo::new();
    let with = |extra: &str| format!("{ROADMAP}{extra}");
    commit(&r.ws, "ROADMAP.md", &with("\n## Three\n\n- issues/b.md\n"));
    commit(
        &r.main,
        "ROADMAP.md",
        &with("\n## Three\n\n- issues/a.md\n"),
    );
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
    let text = std::fs::read_to_string(r.ws.join("ROADMAP.md")).unwrap();
    assert_eq!(text, with("\n## Three\n\n- issues/a.md\n- issues/b.md\n"));
}

// spec: RBI-2
#[test]
fn settles_a_file_whose_name_holds_glob_characters() {
    let r = Repo::new();
    commit(&r.main, "[d].md", "- one\n");
    git(&r.ws, &["rebase", "-q", "trunk"]);
    commit(&r.ws, "[d].md", "- one\n- branch\n");
    commit(&r.main, "[d].md", "- one\n- trunk\n");
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("settled [d].md"), "{out}");
    let text = std::fs::read_to_string(r.ws.join("[d].md")).unwrap();
    assert_eq!(text, "- one\n- trunk\n- branch\n");
}

// spec: RBI-7
#[test]
fn settles_adjacent_lines_each_changed_on_one_side() {
    let r = Repo::new();
    let roadmap = |a: &str, b: &str| format!("{ROADMAP}- a: {a}\n- b: {b}\n");
    commit(&r.main, "ROADMAP.md", &roadmap("idea", "idea"));
    git(&r.ws, &["merge", "-q", "--ff-only", "trunk"]);
    commit(&r.ws, "ROADMAP.md", &roadmap("idea", "done"));
    commit(&r.main, "ROADMAP.md", &roadmap("done", "idea"));
    let (code, out, err) = rebase(&r.main, "", "foo");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("settled ROADMAP.md"), "{out}");
    let text = std::fs::read_to_string(r.ws.join("ROADMAP.md")).unwrap();
    assert_eq!(text, roadmap("done", "done"));
}

// spec: RBI-6
#[test]
fn rebases_a_pushed_branch_onto_the_named_ref() {
    let r = Repo::new();
    let with = |extra: &str| {
        ROADMAP.replace(
            "  - issues/old.md\n",
            &format!("  - issues/old.md\n{extra}"),
        )
    };
    commit(&r.ws, "ROADMAP.md", &with("  - issues/b.md\n"));
    let foo = push_foo_behind_origin_trunk(&r, "ROADMAP.md", &with("  - issues/a.md\n"));
    let trunk = r.rev("trunk");
    let (code, out, err) = rebase_args(&r.ws, "", &["foo", "--onto", "origin/trunk"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("settled ROADMAP.md"), "{out}");
    assert!(out.contains("rebased foo onto origin/trunk"), "{out}");
    assert_eq!(
        git(&r.main, &["merge-base", "origin/trunk", "foo"]),
        r.rev("origin/trunk")
    );
    let text = std::fs::read_to_string(r.ws.join("ROADMAP.md")).unwrap();
    assert_eq!(text, with("  - issues/a.md\n  - issues/b.md\n"));
    assert_eq!(r.rev("origin/foo"), foo, "nothing is pushed");
    assert_eq!(r.rev("trunk"), trunk, "the trunk never moves");
}

// spec: RBI-6
#[test]
fn aborts_a_pushed_branch_on_a_conflict_it_cannot_settle() {
    let r = Repo::new();
    commit(&r.ws, "README.md", "one\nTWO-branch\nthree\n");
    let foo = push_foo_behind_origin_trunk(&r, "README.md", "one\nTWO-trunk\nthree\n");
    let (code, out, err) = rebase_args(&r.ws, "", &["foo", "--onto", "origin/trunk"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("foo: conflict in README.md"), "{err}");
    assert_eq!(r.rev("foo"), foo);
    assert!(!r.rebase_in_progress());
}

// spec: RBI-6
#[test]
fn refuses_an_onto_that_names_no_commit() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    let foo = r.rev("foo");
    let (code, out, err) = rebase_args(&r.ws, "", &["foo", "--onto", "nope"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("merge-base"), "{err}");
    assert_eq!(r.rev("foo"), foo);
}

// spec: RBI-6
#[test]
fn refuses_onto_from_a_worktree_without_the_branch() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    let foo = push_foo_behind_origin_trunk(&r, "other.txt", "o\n");
    let (code, out, err) = rebase_args(&r.main, "", &["foo", "--onto", "origin/trunk"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("foo is not checked out here"), "{err}");
    assert_eq!(r.rev("foo"), foo);
}

// spec: RBI-6
#[test]
fn refuses_onto_in_a_dirty_worktree() {
    let r = Repo::new();
    commit(&r.ws, "feature.txt", "f\n");
    let foo = push_foo_behind_origin_trunk(&r, "other.txt", "o\n");
    std::fs::write(r.ws.join("stray.txt"), "s\n").unwrap();
    let (code, out, err) = rebase_args(&r.ws, "", &["foo", "--onto", "origin/trunk"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("has uncommitted changes"), "{err}");
    assert_eq!(r.rev("foo"), foo);
}
