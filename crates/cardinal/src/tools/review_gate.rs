//! `review-gate <mode>`: the code review gate of a commit. Three modes: `record` (`PostToolUse` on `Skill`) stores a marker once the
//! `code-review` skill returned its findings; `native`, run by the git `pre-commit` hook that `cardinal sync` installs, compares the diff
//! with the marker and fails the commit when the review is missing; `check` (`PreToolUse` on `Bash`) refuses what would
//! skip that native hook, and a `git add` of every file, which stages personal and unrelated files with the
//! deliverable (`specs/review-gate.md`, ADR 0005).
//!
//! The marker, `claude-code-review.json` in the git directory of the repository (so it is never a file of the
//! work tree, whatever the ignore rules), holds the `HEAD`, a hash of the diff against `HEAD` (tracked
//! changes and untracked files, the state an add of everything followed by a commit commits) and the files it covers.
//! A commit moves `HEAD`, which retires the marker. The `PostToolUse` of `code-review` fires at its launch when it is
//! loaded in the conversation or runs in the background, and with its findings when an agent called it: only that one
//! is recorded (ADR 0041). Changes made afterwards (the fixes of the review) pass as long
//! as they stay in files the review saw. A commit with nothing to commit, an amend of a clean tree
//! included, one made while the worktree holds the claim of an issue (`close-issue` then checks the review of the
//! whole issue, `issue.rs`), one that only touches `issues/` (the work tree, or the index it records), one whose index changes nothing
//! outside `issues/` but the references `close-issue` rewrote for the issues it moves to `issues/done/` and the
//! milestones it set `done` (recomputed from the index), and a machine without `git` are not gated; with the feature
//! `issue-files` off, `issues/` is gated as any other directory (FEA-36). The user waives the
//! review of the next commit by creating `claude-review-waived` in the git directory (`cardinal run waive-review`); the hook
//! stamps it with `HEAD` when it lets a commit through and removes it, without using it, at the first check after
//! `HEAD` moved (a command that does not commit, such as `--dry-run`, leaves it usable; after a commit the user
//! creates it again). The deny rules `cardinal sync` manages in `.claude/settings.json` keep the tool, its recipe and the file from the agent.
//!
//! `native` judges the repository git resolved (`GIT_DIR`, `GIT_WORK_TREE`, the current directory), whatever the text
//! of the command was, and reads no event. A native hook does not run under `--no-verify` / `-n` or a moved
//! `core.hooksPath`, so `check` refuses a commit carrying either and any command that sets `core.hooksPath` (`--get`
//! and the words of a message excepted). It reads the text only: the gate catches mistakes, not deliberate bypasses.

mod issue;
mod marker;

pub(super) use issue::{record_close, review_of_close, Close};

use marker::{marker_path, names, record, review_of, snapshot, Review};

use super::close_issue;
use super::shell::{self, GIT_VALUE_OPTIONS};

use crate::features;

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

/// A commit of files under this directory only (the issues) needs no review, unless the issue files are off.
const ISSUES_DIR: &str = "issues/";
/// Created by the user, in the git directory, to waive the review of the next commit; the hook removes it.
const WAIVER: &str = "claude-review-waived";
/// How to run a review that counts: the call returns with the findings only from an agent (ADR 0041).
const SEPARATE_AGENT: &str = "Run it from a separate agent: with the Agent tool, ask one to invoke the code-review skill with that level \
and target and to return the findings unchanged. Change no file until it returns.";
/// Stamp of a waiver used in a repository without commit.
const NO_HEAD: &str = "no-head";

/// Global options of `git` that do not take the next word as value.
const SKIPPED_OPTIONS: [&str; 8] = [
    "--no-pager",
    "--paginate",
    "-p",
    "-P",
    "--no-optional-locks",
    "--bare",
    "--no-replace-objects",
    "--literal-pathspecs",
];

/// Completes `first`, the start of a value, with the next words of `words` when it opens a quote it does not close.
fn quoted<'a, 'b: 'a>(first: &str, words: &mut impl Iterator<Item = &'a &'b str>) -> String {
    let mut value = first.to_string();
    if let Some(quote) = first.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        if first.len() == 1 || !first.ends_with(quote) {
            for w in words.by_ref() {
                value = format!("{value} {w}");
                if w.ends_with(quote) {
                    break;
                }
            }
        }
    }
    value
}

/// Takes the value of an option from `words`: a quoted value may span several words.
fn take_value<'a, 'b: 'a>(words: &mut impl Iterator<Item = &'a &'b str>) -> Option<String> {
    let first = *words.next()?;
    Some(quoted(first, words))
}

/// Long options of the commit subcommand that take the next word as value.
const COMMIT_VALUE_OPTIONS: [&str; 12] = [
    "message",
    "file",
    "author",
    "date",
    "reuse-message",
    "reedit-message",
    "fixup",
    "squash",
    "template",
    "cleanup",
    "pathspec-from-file",
    "trailer",
];

/// Whether the arguments of a commit skip its hooks: `--no-verify` (or an abbreviation git accepts) and `-n`, alone or
/// in a bundle (`-anm x`). The value of an option (`-m "fix -n"`, `--message x`) is not read; `--` ends the options.
fn skips_verification(args: &[&str]) -> bool {
    let mut args = args.iter();
    while let Some(w) = args.next() {
        if *w == "--" {
            return false;
        }
        if let Some(long) = w.strip_prefix("--") {
            if w.len() >= "--no-v".len() && "--no-verify".starts_with(w) {
                return true;
            }
            if COMMIT_VALUE_OPTIONS.contains(&long) {
                take_value(&mut args);
            }
        } else if let Some(shorts) = w.strip_prefix('-') {
            for (i, c) in shorts.char_indices() {
                if c == 'n' {
                    return true;
                }
                // the rest of a bundle after one of these is its value, which is the next word when nothing follows
                if "mFCctSu".contains(c) {
                    if i + 1 == shorts.len() && !"Su".contains(c) {
                        take_value(&mut args);
                    }
                    break;
                }
            }
        }
    }
    false
}

/// The commands of a line, split at the separators and brackets (a heredoc body or a quoted message is cut too, which
/// can only hide words from the readers below, never add some).
fn segments(command: &str) -> impl Iterator<Item = &str> {
    command
        .split([';', '|', '&', '(', ')', '`', '\n'])
        .filter(|s| !s.trim().is_empty())
}

/// The subcommand of a `git` command, its first word once the global options are skipped (`SKIPPED_OPTIONS`,
/// `GIT_VALUE_OPTIONS` as two words or as `--option=value`, a quoted value included), quotes around it trimmed;
/// `None` at any other option. `words` is left on the arguments of the subcommand.
fn subcommand<'s>(words: &mut std::slice::Iter<'_, &'s str>) -> Option<&'s str> {
    while let Some(w) = words.next() {
        if GIT_VALUE_OPTIONS.contains(w) {
            take_value(words);
        } else if let Some(value) = GIT_VALUE_OPTIONS
            .iter()
            .find_map(|o| w.strip_prefix(o)?.strip_prefix('='))
        {
            quoted(value, words);
        } else if !SKIPPED_OPTIONS.contains(w) {
            return (!w.starts_with('-')).then(|| w.trim_end_matches(['\'', '"']));
        }
    }
    None
}

/// The `git` commands of `segment` (one command of a line), each as its subcommand (`subcommand`) and its arguments.
fn git_commands<'w, 's>(
    words: &'w [&'s str],
) -> impl Iterator<Item = (&'s str, &'w [&'s str])> + 'w {
    let is_git =
        |w: &&str| w.trim_start_matches(['$', '\'', '"']).rsplit('/').next() == Some("git");
    (0..words.len())
        .filter(move |i| is_git(&words[*i]))
        .filter_map(move |at| {
            let mut rest = words[at + 1..].iter();
            let name = subcommand(&mut rest)?;
            Some((name, rest.as_slice()))
        })
}

/// Whether a `git` command of `segment` commits skipping its hooks (`skips_verification`).
fn commit_skips_hooks(segment: &str) -> bool {
    let words: Vec<&str> = segment.split_whitespace().collect();
    let skips =
        git_commands(&words).any(|(name, args)| name == "commit" && skips_verification(args));
    skips
}

/// Whether some commit of the line skips its hooks, each command of the line read apart (a continued line joined).
fn skips_hooks(command: &str) -> bool {
    segments(&command.replace("\\\n", " ")).any(commit_skips_hooks)
}

/// Whether a command of the line sets `core.hooksPath` (`-c core.hooksPath=…`, `--config-env=core.hooksPath=…`,
/// `git config core.hooksPath value`, `GIT_CONFIG_KEY_n=core.hooksPath`), which moves the hooks away from the native
/// gate. Reading it (`--get`), unsetting it and the words of a commit message are not setting it; the exemptions hold
/// for the command they stand in only.
fn sets_hooks_path(command: &str) -> bool {
    segments(command).any(|segment| {
        let words: Vec<&str> = segment.split_whitespace().collect();
        let mentions_git = words.iter().any(|w| {
            w.trim_start_matches(['$', '\'', '"']).rsplit('/').next() == Some("git")
                || w.starts_with("GIT_CONFIG")
        });
        if !mentions_git
            || words
                .iter()
                .any(|w| w.starts_with("--get") || w.starts_with("--unset"))
        {
            return false;
        }
        let configuring = words.contains(&"config");
        let mut rest = words.iter();
        while let Some(w) = rest.next() {
            if *w == "--message" || (w.starts_with('-') && !w.starts_with("--") && w.ends_with('m'))
            {
                take_value(&mut rest);
                continue;
            }
            if let Some(message) = w.strip_prefix("--message=").or_else(|| {
                w.strip_prefix("-m")
                    .filter(|m| !m.is_empty() && !w.starts_with("--"))
            }) {
                quoted(message, &mut rest);
                continue;
            }
            let lower = w.to_lowercase();
            let assigned = lower.starts_with("core.hookspath=")
                || lower.starts_with("--config-env=core.hookspath")
                || (w.starts_with("GIT_CONFIG_KEY") && lower.ends_with("=core.hookspath"))
                || (w.starts_with("GIT_CONFIG_PARAMETERS") && lower.contains("core.hookspath"));
            // `git config core.hooksPath value` sets it, `git config core.hooksPath` reads it
            if assigned || (configuring && lower == "core.hookspath" && rest.len() > 0) {
                return true;
            }
        }
        false
    })
}

/// The root of the work tree `cwd` is in (git lists untracked files under the current directory only).
fn toplevel(cwd: &Path) -> PathBuf {
    crate::git::toplevel(cwd).unwrap_or_else(|| cwd.to_path_buf())
}

/// A file of the git directory of the repository `cwd` belongs to, `None` outside a repository.
/// The waiver of the worktree of `cwd`, where `native` reads it, `None` outside git.
pub(super) fn waiver_path(cwd: &Path) -> Option<PathBuf> {
    git_file(cwd, WAIVER)
}

fn git_file(cwd: &Path, name: &str) -> Option<PathBuf> {
    crate::git::run(cwd, &["rev-parse", "--git-path", name])
        .ok()
        .filter(|path| !path.is_empty())
        .map(|path| cwd.join(path))
}

/// Why the commit must wait for a review, and the waiver the hook could not use, if any.
struct Refusal {
    why: &'static str,
    /// A waiver that waives nothing because the hook could not use it: its path and what failed (`read`, `stamped`).
    broken_waiver: Option<BrokenWaiver>,
}

/// The waiver of the repository as the hook finds it.
enum Waiver {
    Absent,
    /// It exists but reading it failed: it is neither stamped nor dropped.
    Unreadable(PathBuf),
    /// Its content, trimmed: empty while unspent, then the `HEAD` it was stamped with.
    Text(PathBuf, String),
}

/// The output of `git args` run on the index git commits (`index`, when git handed one, else the repository's), or
/// `None` when git fails: unlike `git`, a failed read must not pass for an empty one.
fn on_index(cwd: &Path, index: Option<&Path>, args: &[&str]) -> Option<Vec<u8>> {
    let mut git = crate::git::command(cwd);
    git.args(args);
    if let Some(index) = index {
        git.env("GIT_INDEX_FILE", index);
    }
    crate::git::exec(git, None).ok()
}

/// A file the index git commits changes against `HEAD`, as `git diff --raw` gives it.
struct Staged {
    status: String,
    path: String,
    /// The mode and the object id in `HEAD`, then in the index.
    before: (String, String),
    after: (String, String),
}

/// What the index git commits changes against `HEAD`; empty when git cannot tell (no `HEAD`).
fn staged(cwd: &Path, index: Option<&Path>) -> Vec<Staged> {
    let raw = on_index(
        cwd,
        index,
        &[
            "diff",
            "--cached",
            "HEAD",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "-z",
        ],
    )
    .unwrap_or_default();
    let fields = names(&raw);
    let (pairs, _) = fields.as_chunks::<2>();
    pairs
        .iter()
        .filter_map(|[meta, path]| {
            let [old_mode, new_mode, old_id, new_id, status] = meta
                .trim_start_matches(':')
                .split_whitespace()
                .collect::<Vec<_>>()[..]
            else {
                return None;
            };
            Some(Staged {
                status: status.to_string(),
                path: path.clone(),
                before: (old_mode.to_string(), old_id.to_string()),
                after: (new_mode.to_string(), new_id.to_string()),
            })
        })
        .collect()
}

/// Whether the index git commits (the temporary one of `commit -a` or `commit -- <paths>` when git handed one)
/// differs from `HEAD` under `issues/` only: the other changes of the work tree stay out of the commit.
fn records_issues_only(staged: &[Staged]) -> bool {
    !staged.is_empty() && staged.iter().all(|f| f.path.starts_with(ISSUES_DIR))
}

/// Whether the index git commits differs from `HEAD`, outside `issues/`, only by the rewrites `close-issue` makes for
/// the issues whose move to `issues/done/` it records: each such file is a regular file `close-issue` rewrites, its
/// mode kept and its content equal to its `HEAD` content rewritten, with, in a `roadmap` document, any of the completed
/// milestones set `done` (REV-20).
fn records_close_only(cwd: &Path, index: Option<&Path>, staged: &[Staged]) -> bool {
    let moved =
        |status: &str, path: String| staged.iter().any(|f| f.status == status && f.path == path);
    let closed: HashSet<String> = staged
        .iter()
        .filter(|f| f.status == "D")
        .filter_map(|f| f.path.strip_prefix(ISSUES_DIR)?.strip_suffix(".md"))
        .filter(|stem| !stem.contains('/') && moved("A", format!("{ISSUES_DIR}done/{stem}.md")))
        .map(str::to_string)
        .collect();
    if closed.is_empty() {
        return false;
    }
    let issues = [ISSUES_DIR.trim_end_matches('/').to_string()];
    let text = |id: &str| String::from_utf8(on_index(cwd, None, &["cat-file", "blob", id])?).ok();
    // `close-issue` sets no milestone under a configuration it cannot read (CLS-10)
    let roadmaps: Vec<String> = close_issue::roadmap_documents(cwd, &[])
        .unwrap_or_default()
        .into_iter()
        .map(|(_, path)| path.join("/"))
        .collect();
    staged
        .iter()
        .filter(|f| !f.path.starts_with(ISSUES_DIR))
        .all(|f| {
            let regular = ["100644", "100755"].contains(&f.before.0.as_str());
            if f.status != "M" || !regular || f.before.0 != f.after.0 {
                return false;
            }
            if !close_issue::rewrites(cwd, Path::new(&f.path)) {
                return false;
            }
            let (Some(before), Some(after)) = (text(&f.before.1), text(&f.after.1)) else {
                return false;
            };
            let parts: Vec<String> = f.path.split('/').map(str::to_string).collect();
            let rewritten = close_issue::rewritten(&parts, &before, &issues, &closed, false);
            if !roadmaps.contains(&f.path) {
                return rewritten == after;
            }
            // the completed milestones, recomputed with the issues the index holds (CLS-8)
            let in_index = |p: &[String]| {
                on_index(
                    cwd,
                    index,
                    &["cat-file", "-e", &format!(":{}", p.join("/"))],
                )
                .is_some()
            };
            // the close as `close-issue` leaves it, or with any of the milestone states put back (a failed write, a
            // choice): each line as rewritten or as the replay sets it
            let done = close_issue::milestones_done(&parts, &rewritten, &issues, in_index).0;
            each_line_of_either(&after, &rewritten, &done)
        })
}

/// Whether `text` has the lines of `a` and `b`, which differ only line by line, each line taken from one or the other.
fn each_line_of_either(text: &str, a: &str, b: &str) -> bool {
    let (text, a, b): (Vec<&str>, Vec<&str>, Vec<&str>) = (
        text.split_inclusive('\n').collect(),
        a.split_inclusive('\n').collect(),
        b.split_inclusive('\n').collect(),
    );
    text.len() == a.len()
        && a.len() == b.len()
        && text
            .iter()
            .zip(a.iter().zip(&b))
            .all(|(t, (a, b))| t == a || t == b)
}

/// The waiver of `cwd`; one gone before the read is absent, content that is not UTF-8 is content, not a read failure.
fn waiver(cwd: &Path) -> Waiver {
    let Some(path) = waiver_path(cwd) else {
        return Waiver::Absent;
    };
    match std::fs::read(&path) {
        Ok(bytes) => Waiver::Text(path, String::from_utf8_lossy(&bytes).trim().to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Waiver::Absent,
        Err(_) => Waiver::Unreadable(path),
    }
}

/// A waiver the hook could not use: its path and what failed (`read`, `stamped`).
type BrokenWaiver = (PathBuf, &'static str);

/// What stamps a waiver used at `head`.
fn stamp_of(head: &str) -> &str {
    if head.is_empty() {
        NO_HEAD
    } else {
        head
    }
}

/// Removes the waiver of `cwd` once `HEAD` moved from the commit it was stamped with.
fn drop_spent_waiver(cwd: &Path, head: &str) {
    if let Waiver::Text(path, used) = waiver(cwd) {
        if !used.is_empty() && used != stamp_of(head) {
            std::fs::remove_file(path).ok();
        }
    }
}

/// Whether the waiver of `cwd` lets the work at `head` through, or the waiver that waives nothing because it cannot be
/// used. It is spent by a commit, not by a command that may not commit (`--dry-run`, a refusal of another hook or of
/// git): it is stamped with `HEAD` when it lets one through and dropped once `HEAD` moved.
fn waived(cwd: &Path, head: &str) -> Result<bool, BrokenWaiver> {
    drop_spent_waiver(cwd, head);
    let stamp = stamp_of(head);
    let broken = |path: PathBuf, failed| (path.canonicalize().unwrap_or(path), failed);
    match waiver(cwd) {
        Waiver::Absent => Ok(false),
        // fail closed: a waiver that cannot be read or stamped could never be spent
        Waiver::Unreadable(path) => Err(broken(path, "read")),
        Waiver::Text(_, used) if used == stamp => Ok(true),
        Waiver::Text(_, used) if !used.is_empty() => Ok(false),
        Waiver::Text(path, _) => match std::fs::write(&path, stamp) {
            Ok(()) => Ok(true),
            Err(_) => Err(broken(path, "stamped")),
        },
    }
}

/// Why the commit must wait for a review, or `None` when the review covers it; `index` is the one git commits, when it
/// is not the index of the repository.
fn refusal(cwd: &Path, index: Option<&Path>) -> Option<Refusal> {
    let snap = snapshot(cwd);
    let path = marker_path(cwd)?;
    drop_spent_waiver(cwd, &snap.head);
    // with the issue files off, `issues/` is a directory like any other (FEA-36)
    let issue_files = !features::is_off(cwd, features::ISSUE_FILES);
    if snap.files.is_empty() || issue_files && snap.files.iter().all(|f| f.starts_with(ISSUES_DIR))
    {
        return None;
    }
    if issue_files {
        let staged = staged(cwd, index);
        if records_issues_only(&staged) || records_close_only(cwd, index, &staged) {
            return None;
        }
    }
    // a waiver the hook cannot use waives nothing: the review alone judges the commit
    let broken_waiver = match waived(cwd, &snap.head) {
        Ok(true) => return None,
        Ok(false) => None,
        Err(broken) => Some(broken),
    };
    // the review of a claimed issue is checked when it closes (REV-24, REV-25); a waiver is spent all the same, so none
    // is left for a later commit or for that close
    if issue_files && issue::holds_claim(cwd) {
        return None;
    }
    let refused = |why| {
        Some(Refusal {
            why,
            broken_waiver: broken_waiver.clone(),
        })
    };
    let Some(marker) = std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
    else {
        return refused("no code review has run in this project");
    };
    if marker["head"].as_str() != Some(snap.head.as_str()) {
        return refused("the last code review predates the last commit");
    }
    if marker["hash"].as_str() == Some(snap.hash.as_str()) {
        return None;
    }
    // a fix made after the review touches files the review already saw; a file it never saw is refused
    let reviewed: Vec<&str> = marker["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f.as_str())
        .collect();
    if snap.files.iter().all(|f| reviewed.contains(&f.as_str())) {
        return None;
    }
    refused("the diff holds files the last code review never saw")
}

/// Has the user fix a waiver the gate could not use.
fn fix_waiver((waiver, failed): &BrokenWaiver) -> String {
    format!(
        "The review waiver {} could not be {failed}, so it waives nothing: ask the user to fix that file.",
        waiver.display()
    )
}

/// Tells the agent the commit waits for a review, and to have the user fix a waiver the hook could not use, then exits 2.
fn refuse(refusal: Refusal) -> ! {
    eprintln!("Refused: {}.", refusal.why);
    eprintln!("Run /code-review low on the current diff, fix what it finds, then commit.");
    eprintln!("{SEPARATE_AGENT}");
    if let Some(broken) = refusal.broken_waiver {
        eprintln!("{}", fix_waiver(&broken));
    }
    std::process::exit(2);
}

/// Refuses what would skip the native `pre-commit` hook, the last-resort gate that only this hook can defend.
fn refuse_skipped_hook(what: &str) -> ! {
    eprintln!(
        "Refused: {what} skips the native pre-commit review hook that `cardinal sync` installs."
    );
    eprintln!("Commit without it, or ask the user to waive the review.");
    std::process::exit(2);
}

pub(super) fn main(args: &[String]) -> u8 {
    let mode = args.first().cloned().unwrap_or_default();
    if mode == "native" {
        // run by git as `pre-commit`: git resolved the repository (`GIT_DIR`, `GIT_WORK_TREE`, the current directory), and
        // there is no event on stdin to read
        let here = std::env::current_dir().unwrap_or_else(|_| ".".into());
        // `git commit -a` hands its hook a temporary index: the review judges the real one, as `check` does; a relative
        // `GIT_DIR` or `GIT_WORK_TREE` is only valid from this directory, the commands below run from the top of the tree
        let index = std::env::var_os("GIT_INDEX_FILE").map(|i| here.join(i));
        std::env::remove_var("GIT_INDEX_FILE");
        for name in ["GIT_DIR", "GIT_WORK_TREE"] {
            if let Some(value) = std::env::var_os(name).filter(|v| Path::new(v).is_relative()) {
                std::env::set_var(name, here.join(value));
            }
        }
        if let Some(refusal) = refusal(&toplevel(&here), index.as_deref()) {
            refuse(refusal);
        }
        return 0;
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).ok();
    let event: serde_json::Value = serde_json::from_str(&input).unwrap_or_default();
    match mode.as_str() {
        "record" => {
            match review_of(&event) {
                Review::None => return 0,
                Review::Unfinished => {
                    eprintln!("This review does not count for the commit gate: its findings are not returned yet.");
                    eprintln!("{SEPARATE_AGENT}");
                    return 2;
                }
                Review::Finished => {}
            }
            let project = std::env::var("CLAUDE_PROJECT_DIR").ok().map(PathBuf::from);
            let shell_dir = event["cwd"]
                .as_str()
                .map(PathBuf::from)
                .or(project)
                .unwrap_or_else(|| ".".into());
            let args = event["tool_input"]["args"].as_str().unwrap_or_default();
            if let Err(e) = record(&toplevel(&shell_dir), args) {
                eprintln!("Could not record the code review marker: {e}");
                return 1;
            }
        }
        "check" => {
            let Some(command) = event["tool_input"]["command"].as_str() else {
                return 0;
            };
            if sets_hooks_path(command) {
                refuse_skipped_hook("setting core.hooksPath");
            }
            if skips_hooks(command) {
                refuse_skipped_hook("--no-verify or -n");
            }
            if shell::stages_everything(&shell::commands(command)) {
                eprintln!("Refused: `git add` of every file stages personal and unrelated files with the deliverable.");
                eprintln!("Add the files of the deliverable by name.");
                std::process::exit(2);
            }
        }
        _ => {}
    }
    0
}
