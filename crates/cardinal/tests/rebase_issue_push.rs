//! Behavior test for `cardinal tool rebase-issue --onto <ref> --push`: the rebase of a pushed pull request branch onto
//! the trunk of its host, then its push with a lease, against throwaway git repositories and a local bare remote.

mod common;

use common::git;
use common::rebase::{commit, rebase_args, Repo, ROADMAP};

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// `ROADMAP.md` with the list `- a: <a>` then `- b: <b>` at its end.
fn roadmap(a: &str, b: &str) -> String {
    format!("{ROADMAP}- a: {a}\n- b: {b}\n")
}

/// A `Repo` with a bare remote `origin` holding `trunk`, the lines of `roadmap("idea", "idea")` on both.
struct Remote {
    r: Repo,
    bare: PathBuf,
}

impl Remote {
    fn new() -> Self {
        let r = Repo::new();
        commit(&r.main, "ROADMAP.md", &roadmap("idea", "idea"));
        git(&r.ws, &["merge", "-q", "--ff-only", "trunk"]);
        let bare = r.main.with_file_name("origin.git");
        git(
            &r.main,
            &[
                "init",
                "-q",
                "--bare",
                "-b",
                "trunk",
                bare.to_str().unwrap(),
            ],
        );
        git(
            &r.main,
            &["remote", "add", "origin", bare.to_str().unwrap()],
        );
        git(&r.main, &["push", "-q", "-u", "origin", "trunk"]);
        Remote { r, bare }
    }

    /// Commits `text` to `file` on `foo` and pushes `foo` with its upstream set.
    fn push_foo(&self, file: &str, text: &str) {
        commit(&self.r.ws, file, text);
        git(&self.r.ws, &["push", "-q", "-u", "origin", "foo"]);
    }

    /// Commits `text` to `file` on top of the trunk of the host, and fetches it: `origin/trunk` the local trunk lacks.
    fn advance_host_trunk(&self, file: &str, text: &str) {
        git(&self.r.main, &["checkout", "-q", "-b", "up"]);
        commit(&self.r.main, file, text);
        git(&self.r.main, &["push", "-q", "origin", "up:trunk"]);
        git(&self.r.main, &["checkout", "-q", "trunk"]);
        git(&self.r.main, &["fetch", "-q", "origin"]);
    }

    /// The commit of `branch` on the host.
    fn host(&self, branch: &str) -> String {
        git(&self.bare, &["rev-parse", &format!("refs/heads/{branch}")])
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String, String) {
        rebase_args(&self.r.ws, "", args)
    }
}

const PUSH: [&str; 4] = ["foo", "--onto", "origin/trunk", "--push"];

// spec: RBI-H3
// spec: RBI-8
#[test]
fn rebases_settles_and_pushes_a_pull_request_branch() {
    let h = Remote::new();
    h.push_foo("ROADMAP.md", &roadmap("idea", "done"));
    h.advance_host_trunk("ROADMAP.md", &roadmap("done", "idea"));
    let (code, out, err) = h.run(&PUSH);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("settled ROADMAP.md"), "{out}");
    assert!(out.contains("rebased foo onto origin/trunk"), "{out}");
    assert!(out.contains("pushed foo to origin/foo"), "{out}");
    let text = std::fs::read_to_string(h.r.ws.join("ROADMAP.md")).unwrap();
    assert_eq!(text, roadmap("done", "done"));
    assert_eq!(h.host("foo"), h.r.rev("foo"));
    assert_eq!(
        h.host("trunk"),
        h.r.rev("origin/trunk"),
        "the base never moves"
    );
}

// spec: RBI-8
#[test]
fn leaves_the_branch_rebased_when_the_host_moved_since_the_fetch() {
    let h = Remote::new();
    h.push_foo("feature.txt", "f\n");
    h.advance_host_trunk("other.txt", "o\n");
    // another push to `foo` on the host, never fetched here
    let other = h.host("trunk");
    git(&h.bare, &["update-ref", "refs/heads/foo", &other]);
    let (code, out, err) = h.run(&PUSH);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("foo: rebased here, push refused: "), "{err}");
    assert_eq!(h.host("foo"), other, "the other push is kept");
    assert_eq!(
        git(&h.r.main, &["merge-base", "origin/trunk", "foo"]),
        h.r.rev("origin/trunk"),
        "the local branch stays rebased"
    );
}

// spec: RBI-8
#[test]
fn pushes_nothing_when_the_host_already_holds_the_branch() {
    let h = Remote::new();
    h.push_foo("feature.txt", "f\n");
    let pushed = h.host("foo");
    let (code, out, err) = h.run(&PUSH);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("foo already holds origin/trunk"), "{out}");
    assert!(!out.contains("pushed"), "{out}");
    assert_eq!(h.host("foo"), pushed);
}

// spec: RBI-8
#[test]
fn pushes_a_branch_rebased_by_a_run_whose_push_failed() {
    let h = Remote::new();
    h.push_foo("feature.txt", "f\n");
    h.advance_host_trunk("other.txt", "o\n");
    let pushed = h.host("foo");
    let away = h.bare.with_file_name("away.git");
    std::fs::rename(&h.bare, &away).unwrap();
    let (code, out, err) = h.run(&PUSH);
    std::fs::rename(&away, &h.bare).unwrap();
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("foo: rebased here, push refused: "), "{err}");
    assert_eq!(h.host("foo"), pushed);
    let (code, out, err) = h.run(&PUSH);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("foo already holds origin/trunk"), "{out}");
    assert!(out.contains("pushed foo to origin/foo"), "{out}");
    assert_eq!(h.host("foo"), h.r.rev("foo"));
}

// spec: RBI-8
#[test]
fn runs_the_pre_push_hook_of_the_project() {
    let h = Remote::new();
    h.push_foo("feature.txt", "f\n");
    h.advance_host_trunk("other.txt", "o\n");
    let pushed = h.host("foo");
    let hooks = PathBuf::from(git(&h.r.main, &["rev-parse", "--absolute-git-dir"])).join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("pre-push");
    std::fs::write(&hook, "#!/bin/sh\necho blocked by pre-push >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (code, out, err) = h.run(&PUSH);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("foo: rebased here, push refused: "), "{err}");
    assert_eq!(h.host("foo"), pushed);
}

// spec: RBI-9
#[test]
fn refuses_a_branch_with_no_upstream() {
    let h = Remote::new();
    commit(&h.r.ws, "feature.txt", "f\n");
    h.advance_host_trunk("other.txt", "o\n");
    let foo = h.r.rev("foo");
    let (code, out, err) = h.run(&PUSH);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        err.contains("foo has no upstream of its own: push it first"),
        "{err}"
    );
    assert_eq!(h.r.rev("foo"), foo);
}

// spec: RBI-9
#[test]
fn refuses_a_branch_that_tracks_another_branch() {
    let h = Remote::new();
    commit(&h.r.ws, "feature.txt", "f\n");
    git(
        &h.r.ws,
        &["branch", "-q", "--set-upstream-to", "origin/trunk"],
    );
    h.advance_host_trunk("other.txt", "o\n");
    let foo = h.r.rev("foo");
    let trunk = h.host("trunk");
    let onto_old = ["foo", "--onto", "origin/trunk", "--push"];
    let (code, out, err) = h.run(&onto_old);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        err.contains("foo has no upstream of its own: push it first"),
        "{err}"
    );
    assert_eq!(h.r.rev("foo"), foo);
    assert_eq!(h.host("trunk"), trunk, "the trunk of the host never moves");
}

// spec: RBI-9
#[test]
fn refuses_an_upstream_that_holds_commits_the_branch_lacks() {
    let h = Remote::new();
    h.push_foo("feature.txt", "f\n");
    h.advance_host_trunk("other.txt", "o\n");
    // a commit pushed to `foo` from elsewhere, fetched here but not merged
    let other = h.host("trunk");
    git(&h.bare, &["update-ref", "refs/heads/foo", &other]);
    git(&h.r.main, &["fetch", "-q", "origin"]);
    let foo = h.r.rev("foo");
    let (code, out, err) = h.run(&PUSH);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        err.contains("origin/foo holds commits foo lacks: bring them in first"),
        "{err}"
    );
    assert_eq!(h.r.rev("foo"), foo);
}

// spec: RBI-9
#[test]
fn refuses_push_without_onto() {
    let h = Remote::new();
    let (code, out, err) = h.run(&["foo", "--push"]);
    assert_eq!(code, Some(2), "{out}{err}");
    assert!(err.contains("usage:"), "{err}");
}
