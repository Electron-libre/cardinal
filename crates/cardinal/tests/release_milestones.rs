//! Behavior test for the warning of `cardinal tool release` on a milestone left `in issues` with every issue closed
//! (REL-17), on a temporary git repository.

mod common;

use common::git;

use std::path::Path;
use std::process::{Command, Output};

fn release(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cardinal"))
        .args(["tool", "release"])
        .args(args)
        .env("GIT_CONFIG_COUNT", "4")
        .env("GIT_CONFIG_KEY_0", "user.email")
        .env("GIT_CONFIG_VALUE_0", "t@t")
        .env("GIT_CONFIG_KEY_1", "user.name")
        .env("GIT_CONFIG_VALUE_1", "t")
        .env("GIT_CONFIG_KEY_2", "commit.gpgsign")
        .env("GIT_CONFIG_VALUE_2", "false")
        .env("GIT_CONFIG_KEY_3", "tag.gpgsign")
        .env("GIT_CONFIG_VALUE_3", "false")
        .current_dir(dir)
        .output()
        .unwrap()
}

// spec: REL-17
#[test]
fn warns_of_a_milestone_whose_issues_are_all_closed() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    std::fs::create_dir_all(dir.join("issues/done")).unwrap();
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(
        dir.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"./ROADMAP.md\", \"ROADMAP.md\"]\n",
    )
    .unwrap();
    for f in ["done/a.md", "done/b.md", "open.md"] {
        std::fs::write(dir.join("issues").join(f), "# X\n").unwrap();
    }
    std::fs::write(
        dir.join("ROADMAP.md"),
        "## Both\n\n- State: in issues\n- Issues:\n  - [a](issues/done/a.md)\n\n  - [b](issues/done/b.md)\n\n\
## Open\n\n- State: in issues\n- Issues:\n  - [a](issues/done/a.md)\n  - [open](issues/open.md)\n\n\
## Stale\n\n- State: in issues\n- Issues:\n  - [a](issues/a.md)\n",
    )
    .unwrap();
    git(dir, &["init", "-q", "-b", "main", "."]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "feat: start", "--no-verify"]);
    let warning =
        "release: milestone Both in ./ROADMAP.md has every issue closed but is in issues: \
run cardinal run close-issue --relink";
    let stderr = |out: &Output| String::from_utf8_lossy(&out.stderr).to_string();

    let proposed = release(dir, &[]);
    assert!(proposed.status.success(), "{proposed:?}");
    assert_eq!(String::from_utf8_lossy(&proposed.stdout), "0.1.0\n");
    assert!(stderr(&proposed).contains(warning), "{proposed:?}");
    assert!(
        !stderr(&proposed).contains("milestone Open"),
        "{proposed:?}"
    );

    assert_eq!(
        stderr(&proposed).matches("milestone Both").count(),
        1,
        "{proposed:?}"
    );
    assert!(
        stderr(&proposed).contains("release: milestone Stale in ./ROADMAP.md"),
        "a link --relink rewrites to issues/done/ counts: {proposed:?}"
    );

    let json = release(dir, &["--json"]);
    assert!(
        json.status.success() && stderr(&json).contains(warning),
        "{json:?}"
    );

    let prepared = release(dir, &["0.3.0"]);
    assert!(
        prepared.status.success() && stderr(&prepared).contains(warning),
        "{prepared:?}"
    );
    let changelog = std::fs::read_to_string(dir.join("CHANGELOG.md")).unwrap();
    let roadmap = std::fs::read_to_string(dir.join("ROADMAP.md")).unwrap();
    assert!(
        !changelog.contains("Both") && !roadmap.contains("Released:"),
        "{changelog}\n{roadmap}"
    );

    git(dir, &["add", "-A"]);
    git(
        dir,
        &["commit", "-qm", "chore: release 0.3.0", "--no-verify"],
    );
    let tagged = release(dir, &["0.3.0", "--tag"]);
    assert!(
        tagged.status.success() && stderr(&tagged).contains(warning),
        "{tagged:?}"
    );
}
