//! The managed skills that rebase an open pull request let `rebase-issue --push` replace the pushed branch when it
//! settled the rebase itself, and keep the question for a rebase the agent settles (ADR 0038).

mod common;

use common::repo_root;

/// The text of the managed skill `name`, every markdown file of it, its whitespace folded to single spaces.
fn skill(name: &str) -> String {
    let dir = repo_root().join("files/.claude/skills").join(name);
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    let text: String = files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn merge_pull_request_lets_the_tool_push_the_rebase_it_settled() {
    let text = skill("merge-pull-request");
    for passage in [
        "`cardinal run rebase-issue <stem> --onto <upstream> --push`",
        "no local check, no review and no question",
        "`rebased here, push refused`",
        "ask the user through the question tool to replace the pushed branch",
        "`git push --force-with-lease=<headRefName>:<old head>`",
    ] {
        assert!(
            text.contains(passage),
            "merge-pull-request lacks '{passage}'"
        );
    }
}

#[test]
fn issue_workflow_rebases_an_open_pull_request_with_the_tool() {
    let text = skill("issue-workflow");
    let passage = "`cardinal run rebase-issue <stem> --onto <remote>/<base> --push`";
    assert!(text.contains(passage), "issue-workflow lacks '{passage}'");
}
