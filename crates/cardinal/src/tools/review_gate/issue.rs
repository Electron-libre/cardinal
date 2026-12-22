//! The review of a whole issue: the commits of a claimed issue wait for no review, its close does (ADR 0041).

use super::marker::{changed_since, commit_of, marker_path};
use super::{fix_waiver, waived, SEPARATE_AGENT};
use crate::features;
use crate::tools::{issue_claim, issue_file};

use std::path::Path;

/// Whether the worktree `cwd` is the top of holds the claim of an issue, at work or closed but not merged yet, whether
/// or not its session still runs (REV-24).
pub(super) fn holds_claim(cwd: &Path) -> bool {
    let here = std::fs::canonicalize(cwd).ok();
    here.is_some()
        && issue_claim::all(cwd).iter().any(|(_, _, claim)| {
            ["working", "merge pending"].contains(&claim.state.as_str())
                && std::fs::canonicalize(&claim.worktree).ok() == here
        })
}

/// The commit on the last `- Base commit:` line of the `# Tracking` section of an issue.
fn base_commit(issue: &str) -> Option<&str> {
    let mut lines = issue.lines();
    lines.find(|l| issue_file::names_section(l, "Tracking"))?;
    lines
        .filter_map(|l| l.trim_start().strip_prefix("- Base commit:"))
        .next_back()?
        .split_whitespace()
        .next()
        .map(|word| word.trim_matches('`'))
}

/// Why the issue of text `issue` cannot close yet, with what to do, or `None` when its review covers it or it needs
/// none (REV-25, REV-28); `issues` is the directory of the issues from `root`, `/`-separated.
pub(in crate::tools) fn unreviewed_close(root: &Path, issues: &str, issue: &str) -> Option<String> {
    if features::is_off(root, features::REVIEW_GATE) {
        return None;
    }
    let base = base_commit(issue)?;
    let (why, review) = match commit_of(root, base) {
        None => (
            format!("git cannot resolve its base commit `{base}`"),
            "Set the `Base commit:` line to the commit the issue started from, then run"
                .to_string(),
        ),
        Some(commit) => (unseen(root, issues, &commit)?, "Run".to_string()),
    };
    let head = commit_of(root, "HEAD").unwrap_or_default();
    let broken = match waived(root, &head) {
        Ok(true) => return None,
        Ok(false) => String::new(),
        Err(broken) => format!("\n{}", fix_waiver(&broken)),
    };
    Some(format!(
        "{why}.\n{review} /code-review high on the whole issue, its target the line `cardinal run review-target {base}` \
         prints, fix what it finds, then close it.\n{SEPARATE_AGENT}{broken}"
    ))
}

/// What the last recorded review misses of the changes since `base` outside the directory `issues`.
fn unseen(root: &Path, issues: &str, base: &str) -> Option<String> {
    let (mut changed, untracked) = changed_since(root, base);
    changed.extend(untracked);
    changed.retain(|f| {
        f.strip_prefix(issues)
            .is_none_or(|rest| !rest.starts_with('/'))
    });
    if changed.is_empty() {
        return None;
    }
    let marker = marker_path(root)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    let Some(marker) = marker else {
        return Some("no code review has run in this project".into());
    };
    // a marker of an older `cardinal` holds no base: its review was of the diff against its `HEAD`
    let field = |new: &str, old: &str| marker.get(new).unwrap_or(&marker[old]).clone();
    let from = field("base", "head");
    let from = from.as_str().unwrap_or_default();
    let covers = !from.is_empty()
        && crate::git::run(root, &["merge-base", "--is-ancestor", from, base]).is_ok();
    if !covers {
        return Some("the last code review did not start from the base of the issue".into());
    }
    let seen = field("seen", "files");
    let seen: Vec<&str> = seen
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f.as_str())
        .collect();
    changed
        .iter()
        .find(|f| !seen.contains(&f.as_str()))
        .map(|f| format!("the last code review never saw {f}"))
}

#[cfg(test)]
mod tests {
    use super::base_commit;

    #[test]
    fn the_base_is_the_first_word_of_the_line_of_the_tracking() {
        let issue = |line: &str| format!("# Goal\n- Base commit: no\n\n# Tracking\n\n{line}\n");
        assert_eq!(
            base_commit(&issue("- Base commit: `abc` (main)")),
            Some("abc")
        );
        assert_eq!(base_commit(&issue("- Base commit: abc")), Some("abc"));
        assert_eq!(base_commit(&issue("- Base commit:")), None);
        assert_eq!(base_commit("# Goal\n- Base commit: no\n"), None);
    }
}
