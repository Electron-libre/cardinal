//! Structural check of the skills that have code reviewed: the review runs in a separate agent, once per issue, since a
//! call of `/code-review` by the session itself does not count for the gate (ADR 0041).

mod common;

use common::repo_root;
use std::fs;

/// The text of `file` of the skill `name`, its line breaks as spaces.
fn text(name: &str, file: &str) -> String {
    let path = repo_root().join(format!("files/.claude/skills/{name}/{file}"));
    let text = fs::read_to_string(path).unwrap();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn every_review_a_skill_asks_for_runs_in_a_separate_agent() {
    for (skill, args) in [
        ("issue-workflow", "`high <target>`"),
        ("release", "`low <target>`"),
        ("review-pull-request", "`medium <number>`"),
    ] {
        let text = text(skill, "SKILL.md");
        for passage in ["one agent with the Agent tool", "unchanged", args] {
            assert!(text.contains(passage), "{skill} lacks {passage}");
        }
        assert!(
            !text.to_lowercase().contains("invoke `/code-review"),
            "{skill} has the session run the review itself"
        );
    }
    assert!(
        text("merge-pull-request", "SKILL.md").contains("have an agent run `/code-review medium")
    );
}

#[test]
fn an_issue_is_reviewed_once_not_per_deliverable() {
    let workflow = text("issue-workflow", "SKILL.md") + &text("issue-workflow", "details.md");
    for passage in [
        "## 4. Review the issue",
        "by an agent that did not write it",
        "Change no file until it returns",
        "No code review here",
        "from the base of the first one",
        "while that line shows changes, is no review: start the agent again",
    ] {
        assert!(workflow.contains(passage), "missing: {passage}");
    }
    assert!(
        !text("issue-workflow", "SKILL.md").contains("`low`"),
        "a review per deliverable is back"
    );
}
