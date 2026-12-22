//! The review of a whole issue: the commits of a claimed issue wait for no review, its close does (ADR 0041).

use super::marker::{changed_since, commit_of, content_hashes, marker_path};
use super::{fix_waiver, waived, ISSUES_DIR, SEPARATE_AGENT};
use crate::features;
use crate::tools::{issue_claim, issue_file};

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Whether the worktree `cwd` is the top of holds, on the branch checked out, the claim of an issue at work whose close
/// will check the review: its tracking names a base git resolves (REV-24). A closed one awaiting its merge does not
/// count: the review of its close is past.
pub(super) fn holds_claim(cwd: &Path) -> bool {
    let here = std::fs::canonicalize(cwd).ok();
    here.is_some()
        && issue_claim::all(cwd).iter().any(|(stem, _, claim)| {
            claim.state == "working"
                && std::fs::canonicalize(&claim.worktree).ok() == here
                && claim.branch == issue_claim::current_branch(cwd)
                && std::fs::read_to_string(cwd.join(format!("{ISSUES_DIR}{stem}.md")))
                    .is_ok_and(|text| base_commit(&text).and_then(|b| commit_of(cwd, b)).is_some())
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

/// Whether the plan of an issue was validated, the `Plan:` line of its `# Tracking` section saying so.
fn is_planned(issue: &str) -> bool {
    issue
        .lines()
        .skip_while(|l| !issue_file::names_section(l, "Tracking"))
        .any(|l| l.starts_with("Plan: validated"))
}

/// What the gate says of the close of an issue.
pub(in crate::tools) enum Close {
    /// The recorded review covers it.
    Reviewed,
    /// It closes without: why, when the user should know.
    Unchecked(Option<&'static str>),
    /// It cannot close: why, and what to do.
    Refused(String),
}

/// Whether the issue of text `issue` may close: its review covers it, or it needs none (REV-25, REV-28); `issues` is
/// the directory of the issues from `root`, `/`-separated.
pub(in crate::tools) fn review_of_close(root: &Path, issues: &str, issue: &str) -> Close {
    if features::is_off(root, features::REVIEW_GATE) {
        return Close::Unchecked(None);
    }
    let base = base_commit(issue);
    let commit = base.and_then(|b| commit_of(root, b));
    let why = match (&base, &commit) {
        (_, None) if !is_planned(issue) => {
            return Close::Unchecked(Some("no plan was validated: its review was not checked"));
        }
        (None, _) => {
            "its plan is validated but no `- Base commit: <commit>` line names its base".into()
        }
        (Some(base), None) => format!("git cannot resolve its base commit `{base}`"),
        (_, Some(commit)) => match changed_outside(root, issues, commit) {
            None => format!("git cannot tell what changed since its base commit {commit}"),
            Some(changed) if changed.is_empty() => return Close::Unchecked(None),
            Some(changed) => match unseen(root, issues, commit, &changed) {
                None => return Close::Reviewed,
                Some(why) => why,
            },
        },
    };
    let head = commit_of(root, "HEAD").unwrap_or_default();
    let broken = match waived(root, &head) {
        Ok(true) => return Close::Unchecked(Some("the user waived its review")),
        Ok(false) => String::new(),
        Err(broken) => format!("\n{}", fix_waiver(&broken)),
    };
    let (first, target) = match (base, commit) {
        (Some(base), Some(_)) => ("Run", base),
        _ => (
            "Write that line with the commit the issue started from, then run",
            "<base>",
        ),
    };
    Close::Refused(format!(
        "{why}.\n{first} /code-review high on the whole issue, its target the line `cardinal run review-target {target}` \
         prints, fix what it finds, then close it.\n{SEPARATE_AGENT}{broken}"
    ))
}

/// The files changed since `base`, untracked ones included, outside the directory `issues`; `None` when git fails.
fn changed_outside(root: &Path, issues: &str, base: &str) -> Option<Vec<String>> {
    let (mut changed, untracked) = changed_since(root, base)?;
    changed.extend(untracked);
    changed.retain(|f| {
        f.strip_prefix(issues)
            .is_none_or(|rest| !rest.starts_with('/'))
    });
    Some(changed)
}

/// The recorded marker, if any.
fn marker(root: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(marker_path(root)?).ok()?;
    serde_json::from_str(&text).ok()
}

/// The paths of a list of the marker.
fn paths(list: &Value) -> Vec<&str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Why the last recorded review does not cover `changed`, the files changed since `base`.
fn unseen(root: &Path, issues: &str, base: &str, changed: &[String]) -> Option<String> {
    let Some(marker) = marker(root) else {
        return Some("no code review has run in this project".into());
    };
    let is_ancestor = |old: &str, new: &str| {
        !old.is_empty() && crate::git::run(root, &["merge-base", "--is-ancestor", old, new]).is_ok()
    };
    // a marker of an older `cardinal` holds no base: its review was of the diff against its `HEAD`
    let head = marker["head"].as_str().unwrap_or_default();
    let from = marker["base"].as_str().unwrap_or(head);
    if head != base && is_ancestor(head, base) {
        return Some("the last code review ended before the issue started".into());
    }
    if !is_ancestor(from, base) {
        return Some("the last code review did not start from the base of the issue".into());
    }
    if !is_ancestor(head, "HEAD") {
        return Some("the last code review was of commits this branch does not hold".into());
    }
    // the closes made on this review: what they left is no work to review, any other content is (`record_close`)
    let closed = &marker["closed"];
    if let Some(at) = closed["head"].as_str() {
        let Some(since) = changed_outside(root, issues, at) else {
            return Some(format!(
                "git cannot tell what changed since the close at {at}"
            ));
        };
        let hashes = content_hashes(root, &since);
        let left = |(f, hash): &(&String, String)| closed["left"][f.as_str()] == hash.as_str();
        if let Some((f, _)) = since.iter().zip(hashes).find(|f| !left(f)) {
            return Some(format!(
                "the last code review already closed an issue, and {f} changed since"
            ));
        }
    }
    let rewritten = paths(&closed["rewritten"]);
    let seen = paths(marker.get("seen").unwrap_or(&marker["files"]));
    changed
        .iter()
        .find(|f| !seen.contains(&f.as_str()) && !rewritten.contains(&f.as_str()))
        .map(|f| format!("the last code review never saw {f}"))
}

/// Notes in the marker that an issue closed on its review at `HEAD`, the files the close rewrote and the content of each
/// file it left uncommitted: the review then covers the other issues of its queue, and nothing written later (REV-29).
pub(in crate::tools) fn record_close(root: &Path, issues: &str, written: &[PathBuf]) {
    let (Some(path), Some(mut marker)) = (marker_path(root), marker(root)) else {
        return;
    };
    let mut rewritten: Vec<String> = paths(&marker["closed"]["rewritten"])
        .into_iter()
        .map(str::to_string)
        .collect();
    rewritten.extend(
        written
            .iter()
            .filter_map(|f| Some(f.strip_prefix(root).ok()?.to_string_lossy().into_owned())),
    );
    // a failed read leaves no content: the next close is then refused, never let through
    let files = changed_outside(root, issues, "HEAD").unwrap_or_default();
    let hashes = content_hashes(root, &files);
    let left: BTreeMap<_, _> = files.into_iter().zip(hashes).collect();
    marker["closed"] = serde_json::json!({
        "head": commit_of(root, "HEAD"), "rewritten": rewritten, "left": left,
    });
    if let Err(e) = std::fs::write(path, marker.to_string()) {
        eprintln!("could not note the close in the review marker: {e}");
    }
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
