//! The marker of a code review: what the review of the work tree covered, written once the review returned its findings.

use super::git_file;

use std::path::{Path, PathBuf};

const REVIEW_SKILL: &str = "code-review";

/// What the working tree holds relative to `HEAD`.
#[derive(Debug, PartialEq)]
pub(super) struct Snapshot {
    pub head: String,
    pub hash: String,
    pub files: Vec<String>,
}

/// The stdout of `git args` in `cwd` fed `stdin`, empty when it fails.
pub(super) fn git(cwd: &Path, args: &[&str], stdin: &[u8]) -> Vec<u8> {
    crate::git::run_stdin(cwd, args, stdin).unwrap_or_default()
}

/// Names from `-z` output (NUL separated, never quoted by git).
pub(super) fn names(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| *b == 0)
        .filter(|n| !n.is_empty())
        .map(|n| String::from_utf8_lossy(n).into_owned())
        .collect()
}

/// The object id `git` gives the content of each file of the work tree, which it reads itself (`--stdin-paths`: the content
/// of a large file never goes through this process). `-` stands for what is not a readable file (a directory such as a
/// nested repository, a dangling link); a name `--stdin-paths` cannot carry (it holds a line break) is hashed on its own.
pub(super) fn content_hashes(cwd: &Path, names: &[String]) -> Vec<String> {
    let hash_one = |name: &str| {
        let out = git(cwd, &["hash-object", "--no-filters", "--", name], b"");
        String::from_utf8_lossy(&out).trim().to_string()
    };
    let hashable = |name: &String| cwd.join(name).metadata().is_ok_and(|m| m.is_file());
    let batch: Vec<&String> = names
        .iter()
        .filter(|n| hashable(n) && !n.contains(['\n', '\r']))
        .collect();
    if batch.is_empty() {
        return names.iter().map(|_| "-".to_string()).collect();
    }
    let mut listing = String::new();
    for name in &batch {
        listing.push_str(name);
        listing.push('\n');
    }
    let out = git(
        cwd,
        &["hash-object", "--no-filters", "--stdin-paths"],
        listing.as_bytes(),
    );
    let mut batched: Vec<String> = String::from_utf8_lossy(&out)
        .lines()
        .map(str::to_string)
        .collect();
    // a file git could not read stops the batch: hash each one on its own
    if batched.len() != batch.len() {
        batched = batch.iter().map(|n| hash_one(n)).collect();
    }
    let mut batched = batch
        .into_iter()
        .zip(batched)
        .collect::<std::collections::HashMap<_, _>>();
    names
        .iter()
        .map(|n| {
            batched
                .remove(n)
                .or_else(|| hashable(n).then(|| hash_one(n)))
                .filter(|h| !h.is_empty())
                .unwrap_or_else(|| "-".into())
        })
        .collect()
}

/// The files of the work tree that differ from `base`, then the untracked ones; `None` when git fails, which must not
/// pass for no change.
pub(super) fn changed_since(cwd: &Path, base: &str) -> Option<(Vec<String>, Vec<String>)> {
    let read = |args: &[&str]| crate::git::run_stdin(cwd, args, b"").ok();
    let tracked = read(&["diff", base, "--name-only", "--no-renames", "-z"])?;
    let untracked = read(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    Some((names(&tracked), names(&untracked)))
}

pub(super) fn snapshot(cwd: &Path) -> Snapshot {
    let head = String::from_utf8_lossy(&git(cwd, &["rev-parse", "-q", "--verify", "HEAD"], b""))
        .trim()
        .to_string();
    // the empty tree stands for HEAD in a repository without commit
    let base = if head.is_empty() {
        "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
    } else {
        "HEAD"
    };
    let mut content = git(
        cwd,
        &[
            "diff",
            base,
            "--binary",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
        ],
        b"",
    );
    let (mut files, untracked) = changed_since(cwd, base).unwrap_or_default();
    let hashes = content_hashes(cwd, &untracked);
    for (name, hash) in untracked.iter().zip(hashes) {
        content.extend(format!("\0{name}\0{hash}\0").into_bytes());
    }
    files.extend(untracked);
    files.sort();
    let hash = String::from_utf8_lossy(&git(cwd, &["hash-object", "--stdin"], &content))
        .trim()
        .to_string();
    Snapshot { head, hash, files }
}

pub(super) fn marker_path(cwd: &Path) -> Option<PathBuf> {
    git_file(cwd, "claude-code-review.json")
}

/// What a `PostToolUse` event of `Skill` says of a code review.
#[derive(Debug, PartialEq)]
pub(super) enum Review {
    /// Another skill, or a call that failed.
    None,
    /// The call returned before the review was over: the skill was loaded in the conversation, or runs in the background.
    Unfinished,
    /// The review returned its findings.
    Finished,
}

pub(super) fn review_of(event: &serde_json::Value) -> Review {
    let skill = event["tool_input"]["skill"].as_str().unwrap_or_default();
    let response = &event["tool_response"];
    if skill.rsplit(':').next() != Some(REVIEW_SKILL) || response["success"] != true {
        return Review::None;
    }
    let finished = response["status"] == "forked"
        && response["background"] != true
        && response["result"].is_string();
    if finished {
        Review::Finished
    } else {
        Review::Unfinished
    }
}

/// The commit the review of `args` started from, when its target is a line of `review-target`: the `<base>`, quoted or
/// not, of `git diff <base> --`. Any other target (a pull request, a path, a commit, which `<base> --` alone can be read
/// as) names no base.
fn base_of(cwd: &Path, args: &str) -> Option<String> {
    // an agent may wrap the command, or its base, in quotes or backticks
    let words: Vec<&str> = args
        .split_whitespace()
        .map(|word| word.trim_matches(['\'', '"', '`']))
        .collect();
    let end = words.iter().position(|w| *w == "--")?;
    let [.., "git", "diff", base] = words[..end] else {
        return None;
    };
    commit_of(cwd, base)
}

/// The commit `revision` names, if any.
pub(super) fn commit_of(cwd: &Path, revision: &str) -> Option<String> {
    let revision = format!("{revision}^{{commit}}");
    crate::git::run(cwd, &["rev-parse", "--verify", "-q", &revision])
        .ok()
        .map(|commit| commit.trim().to_string())
        .filter(|commit| !commit.is_empty())
}

/// Writes the marker of the review `args` asked for: the state of the work tree against `HEAD`, which `native` judges,
/// then the commit the review started from and the files changed since (REV-26).
pub(super) fn record(cwd: &Path, args: &str) -> std::io::Result<()> {
    let Some(path) = marker_path(cwd) else {
        return Ok(());
    };
    let snap = snapshot(cwd);
    let base = base_of(cwd, args).unwrap_or_else(|| snap.head.clone());
    let seen = if base == snap.head {
        snap.files.clone()
    } else {
        let (mut files, untracked) = changed_since(cwd, &base).unwrap_or_default();
        files.extend(untracked);
        files.sort();
        files
    };
    let marker = serde_json::json!({
        "head": snap.head, "hash": snap.hash, "files": snap.files, "base": base, "seen": seen,
    });
    std::fs::write(path, marker.to_string())
}
