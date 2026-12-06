//! Behavior test for `cardinal tool close-issue`: moves tracked and untracked issues, refuses bad targets.

mod common;

use common::{git, git_command, tool_command};

use std::path::{Path, PathBuf};

fn run(script: &Path, cwd: &Path, arg: &str) -> (bool, String) {
    let out = tool_command(script)
        .arg(arg)
        .current_dir(cwd)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

/// Outside a git repository, `--relink` with an empty `issues/done/` has nothing to do and succeeds.
fn relink_outside_git_with_nothing_closed(script: &Path) -> Vec<(&'static str, bool)> {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("issues/done")).unwrap();
    let (ok, out) = run(script, tmp.path(), "--relink");
    vec![(
        "--relink outside git with an empty issues/done/ succeeds",
        ok && !out.contains("not inside a git repository"),
    )]
}

// spec: PAR-18
/// An issue is closed in the worktree that holds it, the main one or a linked one, never from another worktree.
fn closes_only_in_its_own_worktree(script: &Path) -> Vec<(&'static str, bool)> {
    let root = std::fs::canonicalize(tempfile::tempdir().unwrap().keep()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let main = root.join("repo");
    let linked = root.join("repo-foo");
    std::fs::create_dir_all(main.join("issues")).unwrap();
    std::fs::write(main.join("issues/foo.md"), "x").unwrap();
    let git = |args: &[&str]| git(&main, args);
    git(&["init", "-q", "-b", "trunk", "."]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "init", "--no-verify"]);
    git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "foo",
        linked.to_str().unwrap(),
    ]);
    let (by_path, by_path_out) = run(script, &main, "../repo-foo/issues/foo.md");
    let untouched_by_path = linked.join("issues/foo.md").is_file();
    let (from_linked, _) = run(script, &linked, "../repo/issues/foo.md");
    let main_untouched = main.join("issues/foo.md").is_file();
    let (in_linked, out) = run(script, &linked, "issues/foo.md");
    let (relink, _) = run(script, &linked, "--relink");
    let (in_main, _) = run(script, &main, "issues/foo.md");
    let out = vec![
        (
            "a linked worktree closes its own issue",
            in_linked && linked.join("issues/done/foo.md").is_file() && out.contains("moved"),
        ),
        ("--relink runs there too", relink),
        (
            "the linked worktree's issue is refused by path from the main one",
            !by_path && by_path_out.contains("another worktree") && untouched_by_path,
        ),
        (
            "the main worktree's issue is refused by path from a linked one",
            !from_linked && main_untouched,
        ),
        (
            "the main worktree closes the issue",
            in_main && main.join("issues/done/foo.md").is_file(),
        ),
    ];
    let _ = std::fs::remove_dir_all(&root);
    out
}

/// A main worktree with issues and references, and two linked worktrees nested in it; returns (main, the one under
/// `.claude/worktrees`, the one under `docs`).
fn nested_worktrees() -> (PathBuf, PathBuf, PathBuf) {
    let main = std::fs::canonicalize(tempfile::tempdir().unwrap().keep()).unwrap();
    let _ = std::fs::remove_dir_all(&main);
    let nested = main.join(".claude/worktrees/bar");
    let elsewhere = main.join("docs/baz");
    std::fs::create_dir_all(main.join("issues")).unwrap();
    std::fs::create_dir_all(main.join("docs/worktrees")).unwrap();
    std::fs::write(main.join("issues/foo.md"), "x").unwrap();
    std::fs::write(main.join("issues/bar.md"), "x").unwrap();
    std::fs::write(main.join("issues/baz.md"), "x").unwrap();
    std::fs::write(main.join("NOTES.md"), "see issues/foo.md\n").unwrap();
    std::fs::write(main.join("docs/worktrees/w.md"), "see issues/foo.md\n").unwrap();
    // a tracked link into a nested worktree is not followed
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        "../.claude/worktrees/bar/NOTES.md",
        main.join("docs/link.md"),
    )
    .unwrap();
    let git = |args: &[&str]| git(&main, args);
    git(&["init", "-q", "-b", "trunk", "."]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "init", "--no-verify"]);
    git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "bar",
        nested.to_str().unwrap(),
    ]);
    git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "baz",
        elsewhere.to_str().unwrap(),
    ]);
    (main, nested, elsewhere)
}

// spec: PAR-14
/// The issue worktrees nest in the main one (ADR 0008): closing an issue there must not rewrite their files, ignored
/// by git (`info/exclude`) or listed as an embedded repository (a clone that never ran `start-issue`), wherever they are.
fn skips_the_nested_worktrees(script: &Path) -> Vec<(&'static str, bool)> {
    let (main, nested, elsewhere) = nested_worktrees();
    std::fs::write(main.join("docs/draft.md"), "see issues/foo.md\n").unwrap();
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    let kept = |wt: &Path| {
        read(&wt.join("NOTES.md")) == "see issues/foo.md\n"
            && read(&wt.join("docs/worktrees/w.md")) == "see issues/foo.md\n"
    };
    let (closed, _) = run(script, &main, "issues/foo.md");
    let nested_kept = kept(&nested);
    let elsewhere_kept = kept(&elsewhere);
    std::fs::write(main.join(".git/info/exclude"), "/.claude/worktrees/\n").unwrap();
    std::fs::write(main.join("docs/later.md"), "see issues/foo.md\n").unwrap();
    let (relinked, _) = run(script, &main, "--relink");
    std::fs::write(main.join(".git/index"), "corrupt").unwrap();
    let (relink_failed, failed_out) = run(script, &main, "--relink");
    let out = vec![
        (
            "a failing git ls-files fails, naming --relink",
            !relink_failed && failed_out.contains("--relink"),
        ),
        (
            "closing an issue rewrites the main worktree's references",
            closed && read(&main.join("NOTES.md")) == "see issues/done/foo.md\n",
        ),
        (
            "a directory named worktrees elsewhere is still scanned",
            read(&main.join("docs/worktrees/w.md")) == "see issues/done/foo.md\n",
        ),
        (
            "an untracked document of the main worktree is rewritten",
            read(&main.join("docs/draft.md")) == "see issues/done/foo.md\n",
        ),
        (
            "the files of a worktree under .claude/worktrees git does not ignore are untouched",
            nested_kept,
        ),
        (
            "the files of a worktree nested anywhere else are untouched",
            elsewhere_kept,
        ),
        (
            "--relink rewrites an untracked document",
            relinked && read(&main.join("docs/later.md")) == "see issues/done/foo.md\n",
        ),
        (
            "--relink leaves the worktree git ignores untouched",
            kept(&nested) && kept(&elsewhere),
        ),
    ];
    let _ = std::fs::remove_dir_all(&main);
    out
}

// spec: CLS-2, CLS-3, CLS-4, CLS-5, CLS-6
/// The Markdown links to a closed issue are resolved against the directory of their file, so the relative ones
/// (`../issues/foo.md` from `docs/`) follow it to `issues/done/`, and those of the moved issue still resolve.
fn relinks_the_markdown_links(script: &Path) -> Vec<(&'static str, bool)> {
    let root = std::fs::canonicalize(tempfile::tempdir().unwrap().keep()).unwrap();
    for dir in ["issues/done", "docs/adr"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let write = |p: &str, text: &str| std::fs::write(root.join(p), text).unwrap();
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    write(
        "issues/foo.md",
        "[bar](bar.md) [q](gone.md#top) [old](done/old.md) [d](../docs/a.md) [u](https://x.org/a.md) [o](../../out.md)\n[c](done/) [docs](../docs/) `[e](bar.md)`\n\n[^1]: Some text\n\n[y]: <bar.md>\n```text\n[f](bar.md)\n```\n",
    );
    write("issues/bar.md", "[foo](foo.md)\n\n[f]: ./foo.md#goal\n");
    write("issues/old.md", "x");
    write(
        "docs/a.md",
        "[a](../issues/foo.md) [g](../issues/foo.md#goal) [s](issues/sibling.md)\n\n[z]: <../issues/foo.md>\n\n`[k](../issues/foo.md)`\n",
    );
    write("docs/adr/b.md", "[b](../../issues/foo.md)\n");
    let code = "`a\n[i](../issues/foo.md)` b\n\n> ```\n> [g](../issues/foo.md)\n> ```\n\n    [h](../issues/foo.md)\n";
    write("docs/code.md", code);
    write(
        "docs/parsed.md",
        "> [z]: ../issues/foo.md\n\n- [w]: ../issues/foo.md\n\n- item\n\n  [v]: <../issues/foo.md#goal>\n",
    );
    let html = "<!-- [c](../issues/foo.md) -->\n\n<div>[d](../issues/foo.md)</div>\n\n\\[e\\](../issues/foo.md) <https://x.org/a](../issues/foo.md)>\n";
    write("docs/html.md", html);
    write(
        "README.md",
        "[x](../issues/foo.md) [y](docs/issues/foo.md)\n",
    );
    write("notes.txt", "(../issues/foo.md)\n");
    git(&root, &["init", "-q"]);
    let (closed, _) = run(script, &root, "issues/foo.md");
    let docs = read("docs/a.md");
    let adr = read("docs/adr/b.md");
    let bar = read("issues/bar.md");
    let moved = read("issues/done/foo.md");
    let readme = read("README.md");
    let notes = read("notes.txt");
    // a link to an issue closed with an older tool, before relative links were followed
    std::fs::rename(root.join("issues/old.md"), root.join("issues/done/old.md")).unwrap();
    write("docs/c.md", "[o](../issues/old.md)\n");
    let (relinked, _) = run(script, &root, "--relink");
    let out = vec![
        ("closing an issue with Markdown links succeeds", closed),
        (
            "a relative link from docs/ and docs/adr/ follows the issue, anchor kept",
            docs == "[a](../issues/done/foo.md) [g](../issues/done/foo.md#goal) [s](issues/sibling.md)\n\n[z]: <../issues/done/foo.md>\n\n`[k](../issues/foo.md)`\n"
                && adr == "[b](../../issues/done/foo.md)\n",
        ),
        (
            "a link in a code span over two lines, a quoted fence or an indented block is untouched",
            read("docs/code.md") == code,
        ),
        (
            "a reference definition in a quote or a list item follows the issue",
            read("docs/parsed.md")
                == "> [z]: ../issues/done/foo.md\n\n- [w]: ../issues/done/foo.md\n\n- item\n\n  [v]: <../issues/done/foo.md#goal>\n",
        ),
        (
            "a link in HTML, escaped brackets or an autolink is untouched",
            read("docs/html.md") == html,
        ),
        (
            "a link between issues follows the issue, inline and reference",
            bar == "[foo](done/foo.md)\n\n[f]: done/foo.md#goal\n",
        ),
        (
            "a link that does not resolve to the issue is untouched",
            readme == "[x](../issues/foo.md) [y](docs/issues/foo.md)\n"
                && notes == "(../issues/foo.md)\n",
        ),
        (
            "the links of the moved issue still resolve from done/",
            moved
                == "[bar](../bar.md) [q](../gone.md#top) [old](old.md) [d](../../docs/a.md) [u](https://x.org/a.md) [o](../../../out.md)\n[c](./) [docs](../../docs/) `[e](bar.md)`\n\n[^1]: Some text\n\n[y]: <../bar.md>\n```text\n[f](bar.md)\n```\n",
        ),
        (
            "--relink repairs a relative link to an issue already in done/",
            relinked && read("docs/c.md") == "[o](../issues/done/old.md)\n",
        ),
    ];
    let _ = std::fs::remove_dir_all(&root);
    out
}

/// `--relink` in `tmp` repairs the references to the done issues only, outside the skipped directories.
fn relink_checks(script: &Path, tmp: &Path) -> Vec<(&'static str, bool)> {
    let mut out = Vec::new();
    let mut check = |name, ok| out.push((name, ok));
    std::fs::write(tmp.join("issues/done/README.md"), "x").unwrap();
    std::fs::write(
        tmp.join("NOTES.md"),
        "issues/untracked.md issues/README.md issues/other.md",
    )
    .unwrap();
    std::fs::write(tmp.join("issues/other.md"), "x").unwrap();
    for dir in [".claude", "vendor/docs", "node_modules/pkg"] {
        std::fs::create_dir_all(tmp.join(dir)).unwrap();
    }
    std::fs::write(
        tmp.join(".claude/cardinal.toml"),
        "[project]\nskipped_dirs = [\"vendor\"]\n",
    )
    .unwrap();
    std::fs::write(tmp.join("vendor/docs/v.md"), "issues/untracked.md").unwrap();
    std::fs::write(tmp.join("node_modules/pkg/n.md"), "issues/untracked.md").unwrap();
    let (ok, _) = run(script, tmp, "--relink");
    let notes = std::fs::read_to_string(tmp.join("NOTES.md")).unwrap();
    check(
        "--relink repairs done issues only",
        ok && notes == "issues/done/untracked.md issues/README.md issues/other.md",
    );
    let untouched =
        |p: &str| std::fs::read_to_string(tmp.join(p)).unwrap() == "issues/untracked.md";
    check(
        "skipped_dirs and node_modules are not rewritten",
        untouched("vendor/docs/v.md") && untouched("node_modules/pkg/n.md"),
    );
    out
}

// spec: CLS-7
/// After the move, the output ends on the issue `next-issue` offers once the closed one is gone; `--relink` names none.
fn prints_the_next_issue(script: &Path) -> Vec<(&'static str, bool)> {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("issues")).unwrap();
    std::fs::write(
        root.join("issues/foo.md"),
        "---\npriority: high\n---\n# Foo\n",
    )
    .unwrap();
    std::fs::write(
        root.join("issues/bar.md"),
        "---\npriority: medium\n---\n# Bar\n",
    )
    .unwrap();
    std::fs::write(
        root.join("issues/baz.md"),
        "---\npriority: low\n---\n# Baz\n",
    )
    .unwrap();
    let git = |args: &[&str]| git(root, args);
    git(&["init", "-q", "-b", "trunk", "."]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "init", "--no-verify"]);
    let worktree = root.join("baz-worktree");
    git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "baz",
        worktree.to_str().unwrap(),
    ]);
    let stdout = |arg: &str| {
        let out = tool_command(script)
            .arg(arg)
            .current_dir(root)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    let (first, first_out) = stdout("issues/foo.md");
    let (relink, relink_out) = stdout("--relink");
    let (taken, taken_out) = stdout("issues/bar.md");
    git(&["worktree", "remove", "--force", worktree.to_str().unwrap()]);
    git(&["branch", "-D", "baz"]);
    let (last, last_out) = stdout("issues/baz.md");
    vec![
        (
            "closing an issue ends on the next one and its title",
            first && first_out.trim_end().ends_with("Next: issues/bar.md\n  Bar"),
        ),
        (
            "--relink names no next issue",
            relink && !relink_out.contains("Next:"),
        ),
        (
            "an issue taken by a worktree is skipped: `Every open issue is taken.`",
            taken && taken_out.trim_end().ends_with("Every open issue is taken."),
        ),
        (
            "closing the last issue ends on `No open issue.`",
            last && last_out.trim_end().ends_with("No open issue."),
        ),
    ]
}

// spec: CLS-8
/// After the move, the milestones with no issue left open are set `done` and named, whether they list the closed
/// issue or not; the others stay as they are.
fn sets_the_milestone_done(script: &Path) -> Vec<(&'static str, bool)> {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("issues/done")).unwrap();
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    std::fs::write(
        root.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"./ROADMAP.md\"]\n",
    )
    .unwrap();
    for f in ["foo.md", "baz.md", "done/bar.md", "done/qux.md"] {
        std::fs::write(root.join("issues").join(f), "# X\n").unwrap();
    }
    let roadmap = "# Roadmap\n\n\
## One\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md)\n  - [bar](issues/done/bar.md)\n\n\
## Two\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md)\n  - [baz](issues/baz.md)\n\n\
## Three\n\n- State: shaped\n- Issues:\n  - [foo](issues/foo.md)\n\n\
## Four\n\n- State: in issues\n- Issues:\n  - [qux](issues/done/qux.md)\n\n\
## Five\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md)\n  - [gone](issues/done/gone.md)\n\n\
## Six\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md) ([PR](https://example.com/pull/3), [ADR](docs/adr/1.md))\n\n\
## Seven\n\n- State: in issues\n\n```markdown\n## Example\n```\n\n- Issues:\n  - [foo](issues/foo.md)\n\n\
<!--\n## Template\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md)\n-->\n";
    std::fs::write(root.join("ROADMAP.md"), roadmap).unwrap();
    let git = |args: &[&str]| git(root, args);
    git(&["init", "-q", "-b", "trunk", "."]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "init", "--no-verify"]);
    let (closed, out) = run(script, root, "issues/foo.md");
    let after = std::fs::read_to_string(root.join("ROADMAP.md")).unwrap();
    let expected = roadmap
        .replace("issues/foo.md", "issues/done/foo.md")
        .replacen("- State: in issues", "- State: done", 1)
        .replace("## Six\n\n- State: in issues", "## Six\n\n- State: done")
        .replace("## Four\n\n- State: in issues", "## Four\n\n- State: done")
        .replace(
            "## Seven\n\n- State: in issues",
            "## Seven\n\n- State: done",
        );
    vec![
        (
            "only the milestones whose issues are all closed are set done, listing the closed one or not, other links aside",
            closed && after == expected,
        ),
        (
            "a fenced `## ` line cuts no milestone and a commented template milestone stays as it is",
            after.contains("## Seven\n\n- State: done")
                && after.contains("## Template\n\n- State: in issues")
                && out.contains("milestone Seven done")
                && !out.contains("milestone Template"),
        ),
        (
            "the milestone set done is printed",
            out.contains("milestone One done in ./ROADMAP.md")
                && out.contains("milestone Six done")
                && out.contains("milestone Four done")
                && !out.contains("milestone Two"),
        ),
    ]
}

// spec: CLS-11
/// `--relink` sets `done` the milestones whose issues are all closed, and names them; one with an open issue stays.
fn relink_sets_the_milestone_done(script: &Path) -> Vec<(&'static str, bool)> {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("issues/done")).unwrap();
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    std::fs::write(
        root.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"ROADMAP.md\"]\n",
    )
    .unwrap();
    for f in ["open.md", "done/a.md", "done/b.md"] {
        std::fs::write(root.join("issues").join(f), "# X\n").unwrap();
    }
    let roadmap = "## Ten\n\n- State: in issues\n- Issues:\n  - [a](issues/a.md)\n  - [b](issues/done/b.md)\n\n\
## Eleven\n\n- State: in issues\n- Issues:\n  - [a](issues/done/a.md)\n  - [open](issues/open.md)\n";
    std::fs::write(root.join("ROADMAP.md"), roadmap).unwrap();
    git(root, &["init", "-q", "-b", "trunk", "."]);
    let (ok, out) = run(script, root, "--relink");
    let after = std::fs::read_to_string(root.join("ROADMAP.md")).unwrap();
    let expected = roadmap
        .replace("(issues/a.md)", "(issues/done/a.md)")
        .replacen("- State: in issues", "- State: done", 1);
    vec![
        (
            "--relink sets done, once its references are rewritten, only the milestone whose issues are all closed",
            ok && after == expected,
        ),
        (
            "--relink names the milestone it set done",
            out.contains("milestone Ten done in ROADMAP.md") && !out.contains("milestone Eleven"),
        ),
        (
            "--relink sets done a milestone of closed issues whose names no stem matches",
            relinks_with_no_stem(script),
        ),
    ]
}

/// `--relink` in a repository whose `issues/done/` holds only names that are no stem (`Fix.API.md`): the milestone
/// listing them is still set `done`.
fn relinks_with_no_stem(script: &Path) -> bool {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("issues/done")).unwrap();
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    std::fs::write(
        root.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"ROADMAP.md\"]\n",
    )
    .unwrap();
    std::fs::write(root.join("issues/done/Fix.API.md"), "# X\n").unwrap();
    std::fs::write(
        root.join("ROADMAP.md"),
        "## Odd\n\n- State: in issues\n- Issues:\n  - [f](issues/done/Fix.API.md)\n",
    )
    .unwrap();
    git(root, &["init", "-q", "-b", "trunk", "."]);
    let (ok, out) = run(script, root, "--relink");
    ok && out.contains("milestone Odd done")
        && std::fs::read_to_string(root.join("ROADMAP.md"))
            .unwrap()
            .contains("- State: done")
}

// spec: CLS-8
/// A staged close reads the closed issues in the index, as the commit gate does: an untracked file of `issues/done/`
/// closes no milestone.
fn reads_the_closed_issues_of_a_staged_close_in_the_index(
    script: &Path,
) -> Vec<(&'static str, bool)> {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("issues/done")).unwrap();
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    std::fs::write(
        root.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"ROADMAP.md\"]\n",
    )
    .unwrap();
    for f in ["foo.md", "done/old.md"] {
        std::fs::write(root.join("issues").join(f), "# X\n").unwrap();
    }
    std::fs::write(
        root.join("ROADMAP.md"),
        "## Legacy\n\n- State: in issues\n- Issues:\n  - [o](issues/done/old.md)\n  - [l](issues/done/legacy.md)\n\n\
## Tracked\n\n- State: in issues\n- Issues:\n  - [o](issues/done/old.md)\n",
    )
    .unwrap();
    git(root, &["init", "-q", "-b", "trunk", "."]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "init", "--no-verify"]);
    std::fs::write(root.join("issues/done/legacy.md"), "# X\n").unwrap();
    let (ok, out) = run(script, root, "issues/foo.md");
    let after = std::fs::read_to_string(root.join("ROADMAP.md")).unwrap();
    vec![(
        "a staged close sets done no milestone that lists an untracked closed issue",
        ok && after.contains("## Legacy\n\n- State: in issues")
            && after.contains("## Tracked\n\n- State: done")
            && !out.contains("milestone Legacy"),
    )]
}

// spec: CLS-8
/// Two branches each close one of the last two open issues of a milestone: neither sets it `done`, the merge keeps
/// `in issues`, and the next close on the merge sets it `done`.
fn sets_done_a_milestone_closed_on_two_branches(script: &Path) -> Vec<(&'static str, bool)> {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("issues/done")).unwrap();
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    std::fs::write(
        root.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"ROADMAP.md\"]\n",
    )
    .unwrap();
    for f in ["a.md", "b.md", "c.md"] {
        std::fs::write(root.join("issues").join(f), "# X\n").unwrap();
    }
    std::fs::write(
        root.join("ROADMAP.md"),
        "## Nine\n\n- State: in issues\n- Issues:\n  - [a](issues/a.md)\n\n  - [b](issues/b.md)\n",
    )
    .unwrap();
    let git = |args: &[&str]| git(root, args);
    git(&["init", "-q", "-b", "trunk", "."]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "init", "--no-verify"]);
    git(&["checkout", "-q", "-b", "other"]);
    let (on_other, _) = run(script, root, "issues/a.md");
    git(&["commit", "-qm", "close a", "--no-verify"]);
    git(&["checkout", "-q", "trunk"]);
    let (on_trunk, _) = run(script, root, "issues/b.md");
    git(&["commit", "-qm", "close b", "--no-verify"]);
    git(&["merge", "-q", "--no-edit", "--no-verify", "other"]);
    let read = || std::fs::read_to_string(root.join("ROADMAP.md")).unwrap();
    let merged = read();
    let (next, out) = run(script, root, "issues/c.md");
    vec![
        (
            "two closes on two branches merge with the milestone still in issues",
            on_other && on_trunk && merged.contains("- State: in issues"),
        ),
        (
            "the next close on the merge sets the milestone done",
            next && read().contains("- State: done") && out.contains("milestone Nine done"),
        ),
    ]
}

// spec: CLS-8
/// A loose `Issues:` list (a blank line between its items, RMP-9) is read whole: the milestone stays open while an
/// item after the blank line is open, and is set `done` when it closes.
fn reads_a_loose_issue_list(script: &Path) -> Vec<(&'static str, bool)> {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("issues/done")).unwrap();
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    std::fs::write(
        root.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"ROADMAP.md\"]\n",
    )
    .unwrap();
    for f in ["foo.md", "bar.md"] {
        std::fs::write(root.join("issues").join(f), "# X\n").unwrap();
    }
    std::fs::write(
        root.join("ROADMAP.md"),
        "## Eight\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md)\n\n  - [bar](issues/bar.md)\n",
    )
    .unwrap();
    git(root, &["init", "-q", "-b", "trunk", "."]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "init", "--no-verify"]);
    let read = || std::fs::read_to_string(root.join("ROADMAP.md")).unwrap();
    let (first, first_out) = run(script, root, "issues/foo.md");
    let open = read().contains("- State: in issues") && !first_out.contains("milestone Eight");
    let (last, last_out) = run(script, root, "issues/bar.md");
    vec![
        (
            "an open item after a blank line of the list keeps the milestone open",
            first && open,
        ),
        (
            "closing the item after the blank line sets the milestone done",
            last && read().contains("- State: done") && last_out.contains("milestone Eight done"),
        ),
    ]
}

// spec: CLS-9
/// A close of a tracked issue is staged whole, so a bare `git commit` holds it; a file the user had changed stays theirs.
fn stages_the_close(script: &Path) -> Vec<(&'static str, bool)> {
    let tmp = std::fs::canonicalize(tempfile::tempdir().unwrap().keep()).unwrap();
    let git = |args: &[&str]| git(&tmp, args);
    git(&["init", "-q"]);
    std::fs::create_dir_all(tmp.join("issues")).unwrap();
    std::fs::create_dir_all(tmp.join("docs")).unwrap();
    std::fs::write(tmp.join("issues/foo.md"), "# Foo\n\n[bar](bar.md)\n").unwrap();
    std::fs::write(tmp.join("issues/bar.md"), "# Bar\n").unwrap();
    std::fs::write(tmp.join("docs/a.md"), "see issues/foo.md\n").unwrap();
    std::fs::write(tmp.join("docs/b.md"), "see issues/foo.md\n").unwrap();
    std::fs::write(tmp.join("docs/c.md"), "see issues/foo.md\n").unwrap();
    // a name git would read as a glob matching `docs/na.md`
    std::fs::write(tmp.join("docs/n[ab].md"), "see issues/foo.md\n").unwrap();
    std::fs::write(tmp.join("docs/na.md"), "x\n").unwrap();
    std::fs::create_dir_all(tmp.join(".claude")).unwrap();
    std::fs::write(
        tmp.join(".claude/cardinal.toml"),
        "[project]\nroadmap = [\"ROADMAP.md\"]\n",
    )
    .unwrap();
    std::fs::write(
        tmp.join("ROADMAP.md"),
        "# Roadmap\n\n## One\n\n- State: in issues\n- Issues:\n  - [foo](issues/foo.md)\n",
    )
    .unwrap();
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "init"]);
    std::fs::write(tmp.join("docs/b.md"), "see issues/foo.md\nmine\n").unwrap();
    std::fs::write(tmp.join("docs/c.md"), "see issues/foo.md\nstaged\n").unwrap();
    git(&["add", "docs/c.md"]);
    std::fs::write(tmp.join("docs/na.md"), "mine\n").unwrap();
    std::fs::write(
        tmp.join("issues/foo.md"),
        "# Foo\n\n[bar](bar.md)\n\n# Tracking\n",
    )
    .unwrap();
    let (ok, out) = run(script, &tmp, "issues/foo.md");
    let commit = git_command(&tmp, &["commit", "-q", "-m", "close"])
        .status()
        .unwrap()
        .success();
    let left = git(&["status", "--porcelain"]);
    let roadmap = git(&["show", "HEAD:ROADMAP.md"]);
    let shown = git(&["show", "--stat", "--format=", "HEAD"]);
    let untracked = tmp.join("issues/baz.md");
    std::fs::write(&untracked, "# Baz\n").unwrap();
    let (plain, plain_out) = run(script, &tmp, "issues/baz.md");
    let _ = std::fs::remove_dir_all(&tmp);
    vec![
        (
            "a bare git commit holds the move and every rewrite of the close",
            ok && commit
                && left == " M docs/b.md\n M docs/c.md\n M docs/na.md"
                && shown.contains("docs/a.md")
                && shown.contains("docs/n[ab].md")
                && roadmap.contains("- State: done")
                && roadmap.contains("issues/done/foo.md")
                && shown.contains("issues/done/foo.md")
                && shown.contains("issues/foo.md"),
        ),
        (
            "the close says it is staged and names the file of the user it left out",
            out.contains(
                "staged: commit the close with `git commit` (no `git add` of issues/foo.md: git mv staged its removal)"
            ) && out.contains("not staged: docs/b.md (it held changes of yours)")
                && out.contains("not staged: docs/c.md (it held changes of yours)")
                && out.contains(
                    "staged before the close: docs/c.md (a bare `git commit` takes it too)"
                )
                && !out.contains("docs/na.md"),
        ),
        (
            "an untracked issue stages nothing and says nothing of it",
            plain && !plain_out.contains("staged"),
        ),
    ]
}

// spec: CLS-1, CLS-H1
#[test]
fn close_issue() {
    let script = std::path::PathBuf::from("/tools/close_issue.rs");
    let tmp = tempfile::tempdir().unwrap().keep();
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("issues")).unwrap();
    let git = |args: &[&str]| git(&tmp, args);
    git(&["init", "-q"]);
    for f in ["tracked.md", "untracked.md"] {
        std::fs::write(tmp.join("issues").join(f), "x").unwrap();
    }
    git(&["add", "issues/tracked.md"]);
    std::fs::write(tmp.join("PLAN.md"), "see issues/tracked.md and my_issues/tracked.md, docs/issues/tracked.md, issues/tracked.md.bak2 (`issues/tracked.md`) issues/tracked_two.md issues/done/untracked.md").unwrap();

    let mut failed = false;
    let mut check = |name: &str, ok: bool| {
        println!("{} - {name}", if ok { "ok  " } else { "FAIL" });
        failed |= !ok;
    };
    let (ok, _) = run(&script, &tmp, "issues/tracked.md");
    let index = |path: &str| !git(&["ls-files", "--", path]).is_empty();
    let staged = index("issues/done/tracked.md") && !index("issues/tracked.md");
    check(
        "tracked issue is moved with git mv",
        ok && staged
            && tmp.join("issues/done/tracked.md").is_file()
            && !tmp.join("issues/tracked.md").exists(),
    );
    let plan = std::fs::read_to_string(tmp.join("PLAN.md")).unwrap();
    check("references are pointed at done/", plan == "see issues/done/tracked.md and my_issues/tracked.md, docs/issues/tracked.md, issues/done/tracked.md.bak2 (`issues/done/tracked.md`) issues/tracked_two.md issues/done/untracked.md");
    let (ok, _) = run(&script, &tmp, "issues/untracked.md");
    let outside_index = !index("issues/done/untracked.md");
    check(
        "untracked issue is moved and left out of the index",
        ok && outside_index && tmp.join("issues/done/untracked.md").is_file(),
    );
    for (name, ok) in relink_checks(&script, &tmp) {
        check(name, ok);
    }
    std::fs::remove_dir_all(tmp.join("node_modules")).unwrap();
    std::fs::create_dir_all(tmp.join("elsewhere")).unwrap();
    std::fs::write(tmp.join("elsewhere/x.md"), "x").unwrap();
    let (ok, out) = run(&script, &tmp, "elsewhere/x.md");
    check(
        "file outside issues/ is refused",
        !ok && out.contains("not an issue"),
    );
    let (ok, _) = run(&script, &tmp, "issues/missing.md");
    check("missing file is refused", !ok);
    std::fs::write(tmp.join("issues/tracked.md"), "y").unwrap();
    let (ok, out) = run(&script, &tmp, "issues/tracked.md");
    check(
        "existing target is not overwritten",
        !ok && out.contains("already exists"),
    );
    std::fs::write(tmp.join("issues/absolute.md"), "x").unwrap();
    git(&["add", "issues/absolute.md"]);
    let outside = std::fs::canonicalize(std::env::temp_dir()).unwrap();
    let (ok, out) = run(
        &script,
        &outside,
        tmp.join("issues/absolute.md").to_str().unwrap(),
    );
    let staged = index("issues/done/absolute.md") && !index("issues/absolute.md");
    check(
        "an absolute path from outside the repo is moved with git mv",
        ok && staged && out.contains("git mv"),
    );

    for (name, ok) in closes_only_in_its_own_worktree(&script)
        .into_iter()
        .chain(skips_the_nested_worktrees(&script))
        .chain(relinks_the_markdown_links(&script))
        .chain(prints_the_next_issue(&script))
        .chain(sets_the_milestone_done(&script))
        .chain(relink_sets_the_milestone_done(&script))
        .chain(reads_the_closed_issues_of_a_staged_close_in_the_index(
            &script,
        ))
        .chain(sets_done_a_milestone_closed_on_two_branches(&script))
        .chain(reads_a_loose_issue_list(&script))
        .chain(stages_the_close(&script))
        .chain(relink_outside_git_with_nothing_closed(&script))
    {
        check(name, ok);
    }

    let _ = std::fs::remove_dir_all(&tmp);
    assert!(!failed, "a check failed: see the FAIL lines");
}
