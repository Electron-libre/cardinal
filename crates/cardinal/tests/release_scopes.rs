//! Behavior test for the `changelog_hidden_scopes` of `cardinal tool release`, on temporary git repositories.

mod common;

use common::git;

use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// A repository whose configuration is `config`, tagged `v0.2.0`, with one commit per message of `messages` since.
fn repo(config: &str, messages: &[&str]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main", "."]);
    std::fs::create_dir(root.join(".claude")).unwrap();
    std::fs::write(root.join(".claude/cardinal.toml"), config).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "chore: start", "--no-verify"]);
    git(root, &["tag", "-a", "v0.2.0", "-m", "v0.2.0"]);
    for message in messages {
        git(
            root,
            &[
                "commit",
                "-q",
                "--allow-empty",
                "--no-verify",
                "-m",
                message,
            ],
        );
    }
    dir
}

fn release(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cardinal"))
        .args(["tool", "release"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// The lines of the section `release <version>` writes, without its heading and the blank ones.
fn section(dir: &Path, version: &str) -> Vec<String> {
    let out = release(dir, &[version]);
    assert!(out.status.success(), "{out:?}");
    let changelog = std::fs::read_to_string(dir.join("CHANGELOG.md")).unwrap();
    let heading = format!("## [{version}]");
    changelog
        .lines()
        .skip_while(|l| !l.starts_with(&heading))
        .skip(1)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

const HIDDEN: &str =
    "[project]\ncommit_scopes = [\"site\"]\nchangelog_hidden_scopes = [\"site\"]\n";

// spec: REL-18, REL-H3
#[test]
fn a_hidden_scope_leaves_the_section_but_counts_for_the_version() {
    let dir = repo(
        HIDDEN,
        &[
            "feat(site): add a page",
            "fix(site): repair a menu",
            "fix: repair a save",
        ],
    );
    let out = release(dir.path(), &[]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "0.3.0\n");
    assert_eq!(
        section(dir.path(), "0.3.0"),
        ["### Fixed", "- repair a save"]
    );
}

// spec: REL-18
#[test]
fn a_breaking_commit_of_a_hidden_scope_stays_listed() {
    let dir = repo(
        HIDDEN,
        &[
            "feat(site)!: drop the old address",
            "fix(site): move a page\n\nBREAKING CHANGE: the page moved",
        ],
    );
    assert_eq!(
        section(dir.path(), "1.0.0"),
        ["### Breaking", "- drop the old address", "- move a page"]
    );
}

// spec: REL-18
#[test]
fn only_the_whole_scope_is_hidden() {
    let dir = repo(HIDDEN, &["feat(website): add a map", "feat: add a site"]);
    assert_eq!(
        section(dir.path(), "0.3.0"),
        ["### Added", "- add a map", "- add a site"]
    );
}

// spec: REL-18
#[test]
fn a_release_of_hidden_commits_only_has_an_empty_section() {
    let dir = repo(HIDDEN, &["fix(site): repair a menu"]);
    assert_eq!(section(dir.path(), "0.2.1"), Vec::<String>::new());
}

// spec: REL-18
#[test]
fn a_commit_read_without_the_convention_stays_listed() {
    let dir = repo(
        "[cardinal]\ndisabled = [\"conventional-commits\"]\n\n[project]\nchangelog_hidden_scopes = [\"site\"]\n",
        &["fix(site): repair a menu"],
    );
    assert_eq!(
        section(dir.path(), "0.2.1"),
        ["### Changed", "- fix(site): repair a menu"]
    );
}

// spec: REL-19
#[test]
fn warns_of_each_unknown_hidden_scope() {
    let warning = "release: changelog_hidden_scopes names the unknown scope hots";
    let project =
        "[project]\ncommit_scopes = [\"site\"]\nchangelog_hidden_scopes = [\"site\", \"docs\", \"hots\"]\n";
    let dir = repo(project, &["fix: a"]);
    let out = release(dir.path(), &["0.2.1"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr)
            .lines()
            .collect::<Vec<_>>(),
        [warning]
    );
    assert!(dir.path().join("CHANGELOG.md").exists());

    let off = format!("[cardinal]\ndisabled = [\"conventional-commits\"]\n\n{project}");
    let dir = repo(&off, &["fix: a"]);
    let out = release(dir.path(), &["0.2.1"]);
    assert!(out.status.success(), "{out:?}");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("unknown scope"));
}

// spec: REL-20
#[test]
fn refuses_hidden_scopes_that_are_not_a_list_of_strings() {
    let dir = repo(
        "[project]\nchangelog_hidden_scopes = \"site\"\n",
        &["fix: a"],
    );
    let out = release(dir.path(), &["0.2.1"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("changelog_hidden_scopes"));
    assert!(!dir.path().join("CHANGELOG.md").exists());
}
