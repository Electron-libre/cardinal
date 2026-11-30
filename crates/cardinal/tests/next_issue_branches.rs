//! Behavior test for the branches `cardinal tool next-issue` reads: an issue taken by a worktree or a branch with work
//! of its own, and a branch with nothing off the main branch reported as stale.

use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args([
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?} failed");
}

/// A branch `name` with one commit of its own, cut from `trunk`; the checkout goes back to `trunk`.
fn branch_with_commit(repo: &Path, name: &str) {
    git(repo, &["checkout", "-q", "-b", name]);
    std::fs::write(repo.join(format!("{name}.txt")), "work\n").unwrap();
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-qm", name, "--no-verify"]);
    git(repo, &["checkout", "-q", "trunk"]);
}

// spec: PAR-3, PAR-4, PAR-5, PAR-H1
/// An issue is taken when a worktree has its branch checked out or the branch holds commits that are not on the main
/// branch; `next_issue.rs` skips it, names it, and behaves as before when nothing is taken.
fn taken_checks(script: &Path) -> Vec<(&'static str, bool)> {
    let root = tempfile::tempdir().unwrap().keep();
    let _ = std::fs::remove_dir_all(&root);
    let repo = root.join("repo");
    std::fs::create_dir_all(repo.join("issues")).unwrap();
    for (i, s) in ["a", "b", "c", "d"].into_iter().enumerate() {
        std::fs::write(
            repo.join(format!("issues/{s}.md")),
            format!(
                "---\npriority: {}\n---\n# Title {s}\n",
                ["high", "medium", "low", "low", "low"][i]
            ),
        )
        .unwrap();
    }
    git(&repo, &["init", "-q", "-b", "trunk", "."]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "init", "--no-verify"]);
    let run = |cwd: &Path| {
        let out = tool_command(script)
            .arg("issues")
            .current_dir(cwd)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };

    let (code, free) = run(&repo);
    let mut out = vec![(
        "nothing taken keeps the output",
        code == Some(0) && free.contains("Next: issues/a.md") && !free.contains("aken"),
    )];
    branch_with_commit(&repo, "a");
    let (_, branch) = run(&repo);
    out.push((
        "a branch with commits off the main branch takes the issue, the others keep their position",
        branch.contains("Next: issues/b.md")
            && branch.contains("Taken: a\n")
            && branch.contains("  3. c")
            && branch.contains("  4. d"),
    ));
    let linked = root.join("repo-b");
    git(
        &repo,
        &["worktree", "add", "-q", "-b", "b", linked.to_str().unwrap()],
    );
    let (_, mid) = run(&repo);
    out.push((
        "a worktree path is named",
        mid.contains("Next: issues/c.md")
            && mid.contains("Taken: b (worktree ")
            && mid.contains("repo-b)"),
    ));
    branch_with_commit(&repo, "c");
    branch_with_commit(&repo, "d");
    let (code, all) = run(&repo);
    out.push((
        "all taken is said",
        code == Some(0) && all.contains("Every open issue") && !all.contains("Next:"),
    ));
    let (_, elsewhere) = {
        let o = tool_command(script)
            .arg(repo.join("issues"))
            .current_dir(&root)
            .output()
            .unwrap();
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    };
    out.push((
        "git is queried in the repository of the issues directory",
        elsewhere.contains("Every open issue"),
    ));
    git(&repo, &["branch", "-D", "d"]);
    git(&repo, &["branch", "-m", "trunk", "d"]);
    let (_, trunk) = run(&repo);
    out.push((
        "the branch of the main worktree is not an issue",
        trunk.contains("Taken: a") && !trunk.contains("Taken: d"),
    ));
    git(&repo, &["branch", "-m", "d", "trunk"]);
    branch_with_commit(&repo, "d");
    let (_, from_linked) = run(&linked);
    out.push((
        "the mark is seen from another worktree",
        from_linked.contains("repo-b") && !from_linked.contains("Next:"),
    ));
    let plain = root.join("plain");
    std::fs::create_dir_all(plain.join("issues")).unwrap();
    std::fs::copy(repo.join("issues/a.md"), plain.join("issues/a.md")).unwrap();
    let (code, outside) = run(&plain);
    out.push((
        "outside a git repository nothing is taken",
        code == Some(0) && outside.contains("Next: issues/a.md"),
    ));
    let _ = std::fs::remove_dir_all(&root);
    out
}

// spec: PAR-3, PAR-4
/// A branch with no worktree and nothing off the main branch (left over, empty, or merged by fast-forward, rebase or squash of any number of commits) does not
/// take its issue: it is reported as stale, with the command that removes it.
fn stale_checks(script: &Path) -> Vec<(&'static str, bool)> {
    let root = tempfile::tempdir().unwrap().keep();
    let _ = std::fs::remove_dir_all(&root);
    let repo = root.join("repo");
    std::fs::create_dir_all(repo.join("issues")).unwrap();
    for (i, s) in ["a", "b", "c", "d", "e", "f"].into_iter().enumerate() {
        std::fs::write(
            repo.join(format!("issues/{s}.md")),
            format!(
                "---\npriority: {}\n---\n# Title {s}\n",
                ["high", "medium", "low", "low", "low", "low"][i]
            ),
        )
        .unwrap();
    }
    git(&repo, &["init", "-q", "-b", "trunk", "."]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "init", "--no-verify"]);
    let run = || {
        let out = tool_command(script)
            .arg("issues")
            .current_dir(&repo)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    git(&repo, &["branch", "a"]);
    branch_with_commit(&repo, "b");
    git(&repo, &["cherry-pick", "b"]);
    branch_with_commit(&repo, "c");
    // d: two commits squash-merged into trunk. e: the same, then trunk changes the squashed file again.
    for name in ["d", "e"] {
        branch_with_commit(&repo, name);
        git(&repo, &["checkout", "-q", name]);
        std::fs::write(repo.join(format!("{name}.txt")), "more work\n").unwrap();
        git(&repo, &["commit", "-qam", "more", "--no-verify"]);
        git(&repo, &["checkout", "-q", "trunk"]);
        git(&repo, &["merge", "-q", "--squash", name]);
        git(
            &repo,
            &["commit", "-qm", &format!("squash {name}"), "--no-verify"],
        );
    }
    std::fs::write(repo.join("e.txt"), "trunk rewrote it\n").unwrap();
    git(&repo, &["commit", "-qam", "rewrite e", "--no-verify"]);
    // f: a commit of its own, then trunk fast-forwarded to it
    branch_with_commit(&repo, "f");
    git(&repo, &["merge", "-q", "--ff-only", "f"]);
    let out = run();
    let checks = vec![
        (
            "an empty branch does not take the issue and is reported stale",
            out.contains("Next: issues/a.md")
                && out.contains("Stale: a")
                && out.contains("worktree close a"),
        ),
        (
            "a branch merged by rebase is reported stale",
            out.contains("Stale: b") && !out.contains("Taken: b"),
        ),
        (
            "a branch with commits off the main branch stays taken",
            out.contains("Taken: c") && !out.contains("Stale: c"),
        ),
        (
            "a branch squash-merged from several commits is reported stale",
            out.contains("Stale: d") && !out.contains("Taken: d"),
        ),
        (
            "a squashed branch whose file trunk changed afterwards stays taken",
            out.contains("Taken: e") && !out.contains("Stale: e"),
        ),
        (
            "a branch merged by fast-forward is reported stale",
            out.contains("Stale: f") && !out.contains("Taken: f"),
        ),
    ];
    let _ = std::fs::remove_dir_all(&root);
    checks
}

// spec: PAR-3, PAR-4
/// The trunk is the branch of the main worktree, never a tag of the same name: a branch merged into it is stale even
/// when a tag `trunk` points at an older commit.
fn tag_checks(script: &Path) -> Vec<(&'static str, bool)> {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path();
    std::fs::create_dir_all(repo.join("issues")).unwrap();
    std::fs::write(
        repo.join("issues/g.md"),
        "---\npriority: high\n---\n# Title g\n",
    )
    .unwrap();
    git(repo, &["init", "-q", "-b", "trunk", "."]);
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-qm", "init", "--no-verify"]);
    git(repo, &["tag", "trunk"]);
    branch_with_commit(repo, "g");
    git(repo, &["merge", "-q", "--ff-only", "g"]);
    let out = tool_command(script)
        .arg("issues")
        .current_dir(repo)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&out.stdout);
    vec![(
        "a branch merged into the trunk is stale even when a tag has the trunk's name",
        out.contains("Stale: g") && !out.contains("Taken: g"),
    )]
}

#[test]
fn next_issue_branches() {
    let script = std::path::PathBuf::from("/tools/next_issue.rs");
    let mut failed = false;
    for (name, ok) in taken_checks(&script)
        .into_iter()
        .chain(stale_checks(&script))
        .chain(tag_checks(&script))
    {
        println!("{} - {name}", if ok { "ok  " } else { "FAIL" });
        failed |= !ok;
    }
    assert!(!failed, "a check failed: see the FAIL lines");
}

/// `cardinal tool <name>` for the script path the checks were written against (`next_issue.rs` is `next-issue`).
fn tool_command(script: impl AsRef<std::path::Path>) -> std::process::Command {
    let stem = script
        .as_ref()
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .replace('_', "-");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_cardinal"));
    cmd.arg("tool").arg(stem);
    cmd
}
