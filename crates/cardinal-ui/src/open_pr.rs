//! The opening of the pull request of an issue closed on its branch that has none (SUO-1, SUO-2, SUO-3): once its claim
//! is `merge pending`, its branch holds the close, the remote branch the trunk tracks is an ancestor of it and `gh`
//! reads no pull request open or merged for it, the branch is pushed to the remote of the trunk, then `gh pr create`
//! opens its pull request to the trunk, titled after the issue, its body the `done:` items of its tracking. Nothing is
//! rebased nor fetched: a branch behind is refused.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::source::{self, git};
use crate::{bounded, merge, pulls};

/// How long `gh pr create` may run before it is killed (SUO-3).
const CREATE_LIMIT: Duration = Duration::from_secs(60);

/// Pushes the branch of the issue `stem` of the project at `root` and opens its pull request: what was done, or why
/// nothing was (SUO-2).
pub fn open(root: &Path, stem: &str) -> Result<String, String> {
    let branch = merge::pending_branch(root, stem)?;
    if !source::holds_close(root, &branch, stem)? {
        return Err(format!(
            "{branch} does not hold the close of {stem}: commit it first"
        ));
    }
    let (main, trunk) = source::main_worktree(root)?;
    let trunk = trunk.ok_or("main worktree not on a branch")?;
    let upstream = merge::upstream(&main, &trunk)?;
    // the full name: a tag of the same name would win over the branch
    let head = format!("refs/heads/{branch}");
    if !source::is_ancestor(&main, &upstream.full, &head)? {
        return Err(format!(
            "{} has commits {branch} lacks: rebase it first (cardinal run rebase-issue {stem})",
            upstream.name
        ));
    }
    match pulls::list(root, &branch) {
        Ok(Some(pull)) if pull.state != "closed" => {
            return Err(format!(
                "{stem}: pull request #{} {} already",
                pull.number, pull.state
            ))
        }
        Ok(_) => {}
        Err(why) => {
            return Err(format!(
                "gh cannot list the pull requests of {branch}: {why}"
            ))
        }
    }
    let closed = git(&main, &["show", &format!("{head}:issues/done/{stem}.md")])?;
    let (title, body) = describe(&closed, stem);
    let refspec = format!("{head}:{head}");
    merge::remote_git(
        &main,
        &["push", "--quiet", "-u", &upstream.remote, &refspec],
    )?;
    let pushed = format!("pushed {branch} to {}", upstream.remote);
    let url = create(&main, &upstream.base, &branch, &title, &body)
        .map_err(|e| format!("{pushed}; {e}"))?;
    // the pull request just opened, so the help line offers `w` at the next read rather than in a minute
    pulls::forget();
    Ok(format!("{pushed}; opened {url}"))
}

/// Runs `gh pr create` in `dir` from `branch` to `base`: the URL it prints last, or why it failed (SUO-3).
fn create(dir: &Path, base: &str, branch: &str, title: &str, body: &str) -> Result<String, String> {
    let name = "gh pr create";
    let mut command = Command::new(pulls::gh());
    command
        .args([
            "pr", "create", "--base", base, "--head", branch, "--title", title, "--body", body,
        ])
        .current_dir(dir);
    match bounded::run(name, &mut command, CREATE_LIMIT)? {
        Some((out, _, 0)) => Ok(out
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or_default()
            .trim()
            .to_string()),
        Some((_, err, code)) => Err(source::failure(name, code, &err)),
        None => Err(format!(
            "{name}: no answer after {} s",
            CREATE_LIMIT.as_secs()
        )),
    }
}

/// The title and the body of the pull request of the closed issue `text` of `stem`: the text of its first `# `
/// heading (`stem` when it has none), and its items that start with `- done:`, each with its indented continuation
/// lines, one per paragraph (SUO-3).
fn describe(text: &str, stem: &str) -> (String, String) {
    let mut lines = text.lines().peekable();
    // the front matter, whose YAML comments start with `# ` too
    if lines.peek() == Some(&"---") {
        lines.next();
        lines.by_ref().find(|l| *l == "---");
    }
    let title = lines
        .find_map(|l| l.strip_prefix("# "))
        .map_or_else(|| stem.to_string(), |t| t.trim().to_string());
    let mut items: Vec<Vec<&str>> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        if line.starts_with("- done:") {
            items.push(vec![line.trim_end()]);
            open = true;
        } else if open && line.starts_with([' ', '\t']) && !line.trim().is_empty() {
            if let Some(item) = items.last_mut() {
                item.push(line.trim_end());
            }
        } else {
            open = false;
        }
    }
    let body = items
        .iter()
        .map(|i| i.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n");
    (title, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: SUO-3 (internal: the forms of a closed issue, without a repository per form)
    #[test]
    fn the_title_and_the_body_come_from_the_heading_and_the_done_items() {
        let text =
            "# Goal\nx\n- done: one\n  two\n\n  not this\n- red: no\n  nor this\n- done: three\n";
        assert_eq!(
            describe(text, "s"),
            (
                "Goal".to_string(),
                "- done: one\n  two\n\n- done: three".to_string()
            )
        );
        assert_eq!(
            describe("no heading\n", "s"),
            ("s".to_string(), String::new())
        );
        let front = "---\n# keep high\npriority: high\n---\n# Title\n";
        assert_eq!(
            describe(front, "s").0,
            "Title",
            "the front matter holds no title"
        );
    }

    // spec: SUO-1 (internal: the selection moves only in a screen that needs a real terminal)
    #[test]
    fn u_opens_the_pull_request_of_an_issue_of_the_queue_never_a_heading_nor_a_worktree() {
        use crate::keys::tests::queue;
        use crate::keys::{job, Action, Focus, Selection, Task};
        let v = queue(&["#One", "a", "#Two", "c"], &[0, 1, 3, 4]);
        let at = |focus, row| Selection {
            focus,
            row,
            worktree: 0,
        };
        let refused = Err("u acts on an issue of the queue: select one".to_string());
        assert_eq!(job(&Action::OpenPr, at(Focus::Queue, 2), Some(&v)), refused);
        assert_eq!(
            job(&Action::OpenPr, at(Focus::Worktrees, 3), Some(&v)),
            refused
        );
        assert_eq!(
            job(&Action::OpenPr, at(Focus::Queue, 3), Some(&v)),
            Ok(Some((
                Task::OpenPr,
                "opening the pull request of c…".to_string(),
                "c".to_string()
            )))
        );
    }
}
