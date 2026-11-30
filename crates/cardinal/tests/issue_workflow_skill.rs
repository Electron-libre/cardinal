//! The size of the `issue-workflow` skill: its `SKILL.md` keeps the path every issue takes, `details.md` the rest.

mod common;

use common::repo_root;
use std::fs;

/// `issue-workflow` is read in every issue session and stays in its context: its `SKILL.md` holds the path every
/// issue takes under a byte budget, and each rare branch is a section of `details.md` that `SKILL.md` names, not one
/// of its own.
#[test]
fn the_issue_workflow_keeps_its_rare_branches_in_details() {
    let dir = repo_root().join("files/.claude/skills/issue-workflow");
    let skill = fs::read_to_string(dir.join("SKILL.md")).unwrap();
    let details = fs::read_to_string(dir.join("details.md")).unwrap();
    assert!(
        skill.len() <= 12_000,
        "SKILL.md is {} bytes, over its budget of 12,000: move a rare branch to details.md",
        skill.len()
    );
    let flat = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for section in [
        "Resume",
        "Advisor",
        "Close",
        "Pick the next issue",
        "A sync that adds a hook",
    ] {
        assert!(
            details.contains(&format!("\n## {section}\n")),
            "details.md has no section '{section}'"
        );
        assert!(
            !skill.contains(&format!("\n## {section}\n")),
            "SKILL.md still holds the section '{section}'"
        );
        assert!(
            flat.contains(&format!("\"{section}\"")),
            "SKILL.md never points to the section '{section}' of details.md"
        );
    }
}
