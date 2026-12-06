//! The merge of an issue closed on its branch (SUM-1, SUM-2): when a claim in the state `merge pending` takes it,
//! the trunk of the main worktree is fast-forwarded to the branch of that claim, then `cardinal check` runs there.
//! Nothing is merged from a detached, dirty or locked main worktree; a branch the trunk cannot fast-forward to is
//! first rebased by `cardinal run rebase-issue` and checked by `cardinal run project-check` in its worktree (SUM-3),
//! once the session of that worktree that only waits for the merge ended (SUM-4);
//! when the pull request of the branch was merged on the host, the trunk is instead fast-forwarded to the remote
//! branch it tracks (SUM-5), the only way it moves when the project merges back by pull request (SUM-6), whose pull
//! request ready to merge starts instead its merge by `skill:merge-pull-request` in a tab of its worktree (SUM-7); the UI's own git commands run with the main worktree as their directory, never a linked
//! one.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use cardinal_state::merge::Merge;

use crate::bounded;
use crate::end;
use crate::pulls::{self, Pipeline};
use crate::source::{self, free_main_worktree, git, MergeBack, Taken};

/// The branch of the claim `merge pending` of the issue `stem` of the queue of `root`.
pub fn pending_branch(root: &Path, stem: &str) -> Result<String, String> {
    pending(root, stem).map(|(branch, _)| branch)
}

/// The branch of the claim `merge pending` of the issue `stem` of the queue of `root`, and how the project merges it
/// back (SUM-6).
pub(crate) fn pending(root: &Path, stem: &str) -> Result<(String, MergeBack), String> {
    let queue = source::queue(root, &[])?;
    let branch = queue
        .issues
        .iter()
        .find(|i| i.stem == stem)
        .and_then(|i| match &i.taken {
            Some(Taken::Claim { state, branch, .. }) if state == "merge pending" => {
                Some(branch.clone())
            }
            _ => None,
        })
        .ok_or_else(|| format!("{stem}: not merge pending"))?;
    Ok((branch, queue.merge_back))
}

/// The worktree of the repository of `dir` that has `branch` checked out.
fn worktree_of(dir: &Path, branch: &str) -> Result<PathBuf, String> {
    let list = git(dir, &["worktree", "list", "--porcelain"])?;
    cardinal_state::worktree::worktree_of(&cardinal_state::worktree::parse(&list), branch)
        .ok_or_else(|| format!("{branch} is checked out in no worktree"))
}

/// Rebases `branch` onto `trunk` with `cardinal run rebase-issue`, run in the main worktree `main`, then runs the
/// project check in the worktree of the branch; else why the merge must not go on (SUM-3).
fn rebase(main: &Path, stem: &str, branch: &str, trunk: &str) -> Result<(), String> {
    let name = "cardinal run rebase-issue";
    let (_, err, code) = source::run(
        name,
        &source::cardinal(),
        &["run", "rebase-issue", stem],
        main,
    )?;
    if code != 0 {
        return Err(err.lines().find(|l| !l.trim().is_empty()).map_or_else(
            || source::failure(name, code, &err),
            |l| l.trim().to_string(),
        ));
    }
    let worktree = worktree_of(main, branch)?;
    let check = "project-check";
    let rebased = format!("rebased {branch} onto {trunk}");
    match source::run(
        check,
        &source::cardinal(),
        &["run", "project-check"],
        &worktree,
    ) {
        Ok((_, _, 0)) => Ok(()),
        Ok((_, err, code)) => Err(format!("{rebased}; {}", source::failure(check, code, &err))),
        Err(e) => Err(format!("{rebased}; {e}")),
    }
}

/// Merges the issue `stem` of the project at `root` into the trunk: what was merged, or why nothing was, or why the
/// check after the merge failed (SUM-1, SUM-2).
pub fn merge(root: &Path, stem: &str) -> Result<String, String> {
    merge_branch(root, stem).map(Merged::line)
}

/// What the merge of an issue did.
pub enum Merged {
    /// The trunk moved: the branch of the claim, and the line that says so (SUM-1, SUM-5); its end follows (SUE-1).
    Moved { branch: String, line: String },
    /// The merge of its pull request started in a tab of its worktree (SUM-7): nothing to end yet.
    Started(String),
}

impl Merged {
    /// The line that says what the merge did.
    pub fn line(self) -> String {
        match self {
            Self::Moved { line, .. } | Self::Started(line) => line,
        }
    }
}

/// The merge of `merge`, with the branch of the claim when the trunk moved (SUE-1).
pub fn merge_branch(root: &Path, stem: &str) -> Result<Merged, String> {
    let (branch, merge_back) = pending(root, stem)?;
    match &merge_back {
        MergeBack::Unknown(Some(value)) => {
            return Err(format!(
                r#"merge_back "{value}" of .claude/cardinal.toml is neither "local" nor "pull-request""#
            ))
        }
        MergeBack::Unknown(None) => {
            return Err(
                "merge_back of .claude/cardinal.toml is not a string, or the file cannot be read"
                    .to_string(),
            )
        }
        MergeBack::Local | MergeBack::PullRequest => {}
    }
    let pull = pulls::pull(root, &branch);
    if let Some(pull) = pull.as_ref().filter(|p| p.state == "merged") {
        return pull_trunk(root, stem, &branch, pull.number)
            .map(|line| Merged::Moved { branch, line });
    }
    if merge_back == MergeBack::PullRequest {
        if pull.as_ref().is_some_and(pulls::Pull::merges_in_a_session) {
            return crate::review::start_merge(root, stem).map(Merged::Started);
        }
        return Err(not_merged(stem, &branch, pull.as_ref()));
    }
    // the full name: a tag of the same name would win over the branch
    let head = format!("refs/heads/{branch}");
    if !source::holds_close(root, &branch, stem)? {
        return Err(format!(
            "{branch} does not hold the close of {stem}: commit it first"
        ));
    }
    let (main, trunk) = free_main_worktree(root)?;
    let fast_forward = source::is_ancestor(&main, "HEAD", &head)?;
    // what the end of the waiting session did before the rebase, named in any failure that follows (SUM-4)
    let mut ended = Vec::new();
    let rebased = if fast_forward {
        false
    } else {
        ended = end::end_waiting(root, stem, &branch)?;
        rebase(&main, stem, &branch, &trunk)
            // the rebase and its check take minutes: the main worktree is checked again before the merge
            .and_then(|()| free_main_worktree(root))
            .map_err(|e| crate::sessions::failed(&ended, e))?;
        true
    };
    git(&main, &["merge", "--ff-only", "--quiet", &head])
        .map_err(|e| crate::sessions::failed(&ended, e))?;
    let merged = if rebased {
        format!("rebased and merged {stem} ({branch}) into {trunk}")
    } else {
        format!("merged {stem} ({branch}) into {trunk}")
    };
    check(&main, merged)
        .map(|line| Merged::Moved { branch, line })
        .map_err(|e| crate::sessions::failed(&ended, e))
}

/// Why the issue `stem` of a project that merges back by pull request is not merged while the newest pull request of
/// its branch `branch`, `pull`, is neither `merged` nor ready to merge (SUM-6).
fn not_merged(stem: &str, branch: &str, pull: Option<&pulls::Pull>) -> String {
    match pull {
        Some(p) if p.state == "open" && p.pipeline == Pipeline::Failed => format!(
            "{stem}: pull request #{} open, checks failed: fix them first (/review-pull-request in its worktree, w{})",
            p.number,
            if crate::sessions::background() { "" } else { " in zellij" }
        ),
        Some(p) if p.state == "open" => format!(
            "{stem}: pull request #{} open, pipeline pending: wait for its checks",
            p.number
        ),
        Some(p) => format!(
            "{stem}: pull request #{} {}: open a new one (u)",
            p.number, p.state
        ),
        None => format!("{stem}: no pull request read for {branch}: open it first (u)"),
    }
}

/// Runs `cardinal check` in the main worktree `main` once `done` moved the trunk: `done`, or `done` with the line of
/// the check that failed (SUM-2).
fn check(main: &Path, done: String) -> Result<String, String> {
    let check = "cardinal check";
    match source::run(check, &source::cardinal(), &["check"], main) {
        Ok((_, _, 0)) => Ok(done),
        Ok((_, err, code)) => Err(format!("{done}; {}", source::failure(check, code, &err))),
        Err(e) => Err(format!("{done}; {e}")),
    }
}

/// Fast-forwards the trunk of the main worktree to the remote branch it tracks, once fetched, for the issue `stem`
/// whose pull request `#number` was merged on the host, then runs `cardinal check`; else why not (SUM-5).
fn pull_trunk(root: &Path, stem: &str, branch: &str, number: u64) -> Result<String, String> {
    let (main, trunk) = free_main_worktree(root)?;
    let Upstream {
        full, name, remote, ..
    } = &upstream(&main, &trunk)?;
    let (full, name) = (full.as_str(), name.as_str());
    fetch(&main, remote)?;
    let close = format!("{full}:issues/done/{stem}.md");
    if source::git_run(&main, &["cat-file", "-e", &close])?.2 != 0 {
        return Err(format!("{name} does not hold the close of {stem}"));
    }
    // a pull request merged before the branch got more commits: those would never reach the trunk
    match source::merge_state(&main, &format!("refs/heads/{branch}"), full) {
        Merge::Merged => {}
        Merge::NotMerged => {
            return Err(format!(
                "{branch} has commits {name} lacks: push them and merge them on the host first"
            ))
        }
        Merge::Unknown => {
            return Err(format!(
                "git cannot tell whether {branch} is merged into {name}"
            ))
        }
    }
    if !source::is_ancestor(&main, "HEAD", full)? {
        return Err(format!(
            "{trunk} has commits {name} lacks: push or drop them first"
        ));
    }
    git(&main, &["merge", "--ff-only", "--quiet", full])?;
    check(
        &main,
        format!("pulled {stem} (pr #{number}) into {trunk} from {name}"),
    )
}

/// The remote branch the trunk tracks (SUM-5, SUO-2).
pub struct Upstream {
    /// Its full name, `refs/remotes/origin/main`.
    pub full: String,
    /// Its short name, `origin/main`.
    pub name: String,
    /// Its remote, `origin`.
    pub remote: String,
    /// Its name on its remote, `main`.
    pub base: String,
}

/// The remote branch the branch `trunk` of the worktree `main` tracks; else why not (SUM-5, SUO-2).
pub fn upstream(main: &Path, trunk: &str) -> Result<Upstream, String> {
    // `for-each-ref` reads the branch itself, never a tag of the same name
    let head = format!("refs/heads/{trunk}");
    let line = git(
        main,
        &[
            "for-each-ref",
            "--format=%(upstream) %(upstream:short) %(upstream:remotename) %(upstream:remoteref)",
            &head,
        ],
    )?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [full, name, remote, base] = fields[..] else {
        return Err(format!(
            "{trunk} tracks no remote branch: set its upstream first"
        ));
    };
    Ok(Upstream {
        full: full.to_string(),
        name: name.to_string(),
        remote: remote.to_string(),
        base: base.strip_prefix("refs/heads/").unwrap_or(base).to_string(),
    })
}

/// Keeps `command`, and the git it runs, from asking for a password or a passphrase on the terminal the UI draws
/// on (SUM-5, SUM-9).
pub fn no_prompt(command: &mut Command) {
    command.env("GIT_TERMINAL_PROMPT", "0");
    if std::env::var_os("GIT_SSH_COMMAND").is_none() {
        command.env(
            "GIT_SSH_COMMAND",
            "ssh -o BatchMode=yes -o ConnectTimeout=10",
        );
    }
}

/// How long the fetch of SUM-5 and the push of SUO-3 may run before they are killed.
const REMOTE_LIMIT: Duration = Duration::from_secs(60);

/// Fetches `remote` in the main worktree `main` (SUM-5).
fn fetch(main: &Path, remote: &str) -> Result<(), String> {
    remote_git(main, &["fetch", "--quiet", remote])
}

/// Runs `git args`, which reaches a remote, in the main worktree `main`, never asking for a password or a passphrase
/// on the terminal the UI draws on, killed after [`REMOTE_LIMIT`] (SUM-5, SUO-3).
pub fn remote_git(main: &Path, args: &[&str]) -> Result<(), String> {
    let name = format!("git {}", args.join(" "));
    let mut command = Command::new("git");
    command.args(args).current_dir(main);
    no_prompt(&mut command);
    match bounded::run(&name, &mut command, REMOTE_LIMIT)? {
        Some((_, _, 0)) => Ok(()),
        // a push names the remote on a line `To <url>` before saying why it failed
        Some((_, err, code)) => {
            let why: String = err
                .lines()
                .filter(|l| !l.starts_with("To "))
                .collect::<Vec<_>>()
                .join("\n");
            Err(source::failure(&name, code, &why))
        }
        None => Err(format!(
            "{name}: no answer after {} s",
            REMOTE_LIMIT.as_secs()
        )),
    }
}
