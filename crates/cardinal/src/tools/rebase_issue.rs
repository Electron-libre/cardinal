//! `rebase-issue`: brings the branch of an issue closed on its branch (its claim `merge pending`, CLM-7) back onto the
//! trunk when another issue reached the trunk first, so the fast-forward of its merge can run. Git runs in the worktree
//! that has the branch checked out, never another one; a dirty worktree, one held by another running session (ADR 0022,
//! a `pid` another process took counting as ended) or a pushed branch is refused before anything is rewritten. A
//! conflict whose every hunk only adds lines on both sides (the trunk's lines, then the branch's) or changes each line
//! on one side at most (line by line) is settled; any other aborts the rebase. The replayed commits run no hook: they passed theirs when they were made.
//! With `--onto <ref>`, the branch is rebased onto `<ref>` instead (the base of a pull request on its host), a pushed
//! branch included, run in the worktree of that branch: the caller replaces it on the host (merge-pull-request), or,
//! with `--push`, the tool pushes it to its own upstream with a lease on the commit read before the rebase, so a push
//! made from elsewhere since is never overwritten; that push runs the hooks of the project.
//! Spec: `specs/rebase-issue.md`.
//! Usage: `cardinal run rebase-issue <stem> [--onto <ref> [--push]]`, from any worktree.

use std::path::{Path, PathBuf};

use super::{issue_claim, worktree};
use crate::git::{command, exec, Failure};

const USAGE: &str = "usage: cardinal run rebase-issue <stem> [--onto <ref> [--push]]";

/// Runs `git args` in `dir` with no hook nor editor, the conflicts in `zdiff3` style (the lines both sides added
/// alike stay out of the hunk): its stdout, or its failure (RBI-4).
fn run(dir: &Path, args: &[&str]) -> Result<Vec<u8>, Failure> {
    let mut cmd = command(dir);
    cmd.args([
        "-c",
        "core.hooksPath=/dev/null",
        "-c",
        "merge.conflictStyle=zdiff3",
    ])
    .args(args)
    .env("GIT_EDITOR", "true")
    .env("GIT_SEQUENCE_EDITOR", "true")
    // a push that needs credentials fails rather than waits for them
    .env("GIT_TERMINAL_PROMPT", "0")
    // a conflicted file named `[d].md` is that file, never a glob
    .env("GIT_LITERAL_PATHSPECS", "1");
    exec(cmd, None)
}

/// The stdout of `git args` in `dir`, its end trimmed, or its failure line.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = run(dir, args)?;
    Ok(String::from_utf8_lossy(&out).trim_end().to_string())
}

/// The trunk and the worktree that has `branch` checked out (RBI-1, RBI-4).
fn locate(dir: &Path, branch: &str) -> Result<(String, PathBuf), String> {
    let all = worktree::worktrees(dir)?;
    let (_, trunk) = cardinal_state::worktree::main(&all)?;
    let trunk = trunk.ok_or("main worktree not on a branch")?;
    if trunk == branch {
        return Err(format!("{branch} is the trunk"));
    }
    let worktree = worktree::worktree_of(&all, branch)
        .ok_or_else(|| format!("{branch} is checked out in no worktree"))?;
    Ok((trunk, worktree))
}

/// Why the worktree `wt` of `branch` must not be rewritten, if it must not (RBI-4); a pushed branch is refused only
/// when `pushed_ok` is false (RBI-6).
fn refusal(
    wt: &Path,
    branch: &str,
    trunk: &str,
    pushed_ok: bool,
) -> Result<Option<String>, String> {
    if !git(wt, &["status", "--porcelain"])?.is_empty() {
        return Ok(Some(format!(
            "worktree {} has uncommitted changes or untracked files",
            wt.display()
        )));
    }
    let gitdir = git(wt, &["rev-parse", "--absolute-git-dir"])?;
    let path = Path::new(&gitdir).join(cardinal_state::LOCK_FILE);
    if let Some(lock) = cardinal_state::Lock::read(&path) {
        let caller = std::env::var("CLAUDE_CODE_SESSION_ID").unwrap_or_default();
        if lock.session != caller && lock.runs(&path) {
            let session = lock.session;
            return Ok(Some(format!("session {session} works in {}", wt.display())));
        }
    }
    if pushed_ok {
        return Ok(None);
    }
    let head = format!("refs/heads/{branch}");
    let base = format!("^refs/heads/{trunk}");
    let own = git(wt, &["rev-list", "--count", &head, &base])?;
    let unpushed = git(
        wt,
        &["rev-list", "--count", &head, &base, "--not", "--remotes"],
    )?;
    if own != unpushed {
        return Ok(Some(format!("{branch} was pushed: rebase it by hand")));
    }
    Ok(None)
}

/// The settled lines of one conflict hunk, if it can be settled: lines added on both sides over an empty base, the
/// trunk's (ours, in a rebase) then the branch's (RBI-2); or sides as long as the base, each line changed on one side
/// at most or alike on both, kept line by line from the side that changed it, when positions pair the lines (RBI-7).
fn settle_hunk(ours: &[&str], base: &[&str], theirs: &[&str]) -> Option<String> {
    if base.is_empty() {
        return (!ours.is_empty() && !theirs.is_empty()).then(|| ours.concat() + &theirs.concat());
    }
    if ours.len() != base.len() || theirs.len() != base.len() {
        return None;
    }
    // a line of the base held twice, or a changed line equal to another line of the base, may be a line moved rather
    // than changed in place: positions no longer pair the lines
    let repeats = base.iter().enumerate().any(|(i, b)| base[..i].contains(b));
    let shifted = |side: &[&str]| {
        side.iter()
            .zip(base)
            .any(|(s, b)| s != b && base.contains(s))
    };
    if repeats || shifted(ours) || shifted(theirs) {
        return None;
    }
    let mut out = String::new();
    for ((o, b), t) in ours.iter().zip(base).zip(theirs) {
        let line = if o == t || t == b {
            o
        } else if o == b {
            t
        } else {
            return None;
        };
        out.push_str(line);
    }
    Some(out)
}

/// The text of a file left in conflict with zdiff3 markers, settled when `settle_hunk` settles every hunk.
fn settle(text: &str) -> Option<String> {
    enum Part {
        Outside,
        Ours,
        Base,
        Theirs,
    }
    let mut part = Part::Outside;
    let mut out = String::new();
    let mut hunks = 0;
    let (mut ours, mut base, mut theirs) = (Vec::new(), Vec::new(), Vec::new());
    for line in text.split_inclusive('\n') {
        let marker = line.trim_end_matches(['\n', '\r']);
        match part {
            Part::Outside if marker.starts_with("<<<<<<<") => part = Part::Ours,
            Part::Outside => out.push_str(line),
            Part::Ours if marker.starts_with("|||||||") => part = Part::Base,
            Part::Ours if marker.starts_with("=======") => return None,
            Part::Ours => ours.push(line),
            Part::Base if marker.starts_with("=======") => part = Part::Theirs,
            Part::Base => base.push(line),
            Part::Theirs if marker.starts_with(">>>>>>>") => {
                out.push_str(&settle_hunk(&ours, &base, &theirs)?);
                (ours, base, theirs) = (Vec::new(), Vec::new(), Vec::new());
                hunks += 1;
                part = Part::Outside;
            }
            Part::Theirs => theirs.push(line),
        }
    }
    (matches!(part, Part::Outside) && hunks > 0).then_some(out)
}

/// Settles the conflicts of the commit the rebase stopped on: the files it settled, or those it could not.
fn settle_all(wt: &Path) -> Result<Result<Vec<String>, Vec<String>>, String> {
    let names = git(wt, &["diff", "--name-only", "--diff-filter=U", "-z"])?;
    let files: Vec<&str> = names.split('\0').filter(|f| !f.is_empty()).collect();
    let mut settled = Vec::new();
    let mut unsettled = Vec::new();
    for file in &files {
        let stages = git(wt, &["ls-files", "-u", "-z", "--", file])?;
        let count = stages.split('\0').filter(|s| !s.is_empty()).count();
        let text = std::fs::read(wt.join(file))
            .ok()
            .and_then(|b| String::from_utf8(b).ok());
        match text.filter(|_| count == 3).as_deref().and_then(settle) {
            Some(new) => settled.push((file.to_string(), new)),
            None => unsettled.push(file.to_string()),
        }
    }
    if files.is_empty() || !unsettled.is_empty() {
        return Ok(Err(unsettled));
    }
    for (file, new) in &settled {
        std::fs::write(wt.join(file), new).map_err(|e| format!("cannot write {file}: {e}"))?;
        git(wt, &["add", "--", file])?;
    }
    Ok(Ok(settled.into_iter().map(|(f, _)| f).collect()))
}

/// Where a rebased branch is pushed (RBI-8): the remote, the branch there (`refs/heads/..`), the remote-tracking name
/// and its commit read before the rebase, the lease of the push.
struct Upstream {
    remote: String,
    merge: String,
    name: String,
    head: String,
}

/// The upstream of `branch`, checked out in `wt`, or why it must not be pushed (RBI-9).
fn upstream(wt: &Path, branch: &str) -> Result<Upstream, String> {
    // the branch is the one checked out in `wt` (RBI-6): its upstream, never a tag of the same name
    let tracking = "@{upstream}";
    let none = || format!("{branch} has no upstream of its own: push it first");
    let name = git(wt, &["rev-parse", "--abbrev-ref", tracking]).map_err(|_| none())?;
    let remote = git(wt, &["config", &format!("branch.{branch}.remote")]).map_err(|_| none())?;
    let merge = git(wt, &["config", &format!("branch.{branch}.merge")]).map_err(|_| none())?;
    // a branch that tracks another one (the trunk it was cut from) or a local branch is not its pull request branch
    if remote == "." || merge != format!("refs/heads/{branch}") {
        return Err(none());
    }
    let head = git(wt, &["rev-parse", tracking])?;
    // the branch holds its upstream, or held it before a former run rebased it (its reflog), as `--force-if-includes`
    let reflog = git(
        wt,
        &["log", "-g", "--format=%H", &format!("refs/heads/{branch}")],
    )?;
    for commit in std::iter::once("HEAD").chain(reflog.lines()) {
        match run(wt, &["merge-base", "--is-ancestor", &head, commit]) {
            Ok(_) => {
                return Ok(Upstream {
                    remote,
                    merge,
                    name,
                    head,
                })
            }
            Err(failure) if failure.code == Some(1) => {}
            Err(failure) => return Err(failure.into()),
        }
    }
    Err(format!(
        "{name} holds commits {branch} lacks: bring them in first"
    ))
}

/// Rebases the branch of the `merge pending` claim of `stem` onto the trunk, or onto `onto` when given (RBI-6), then
/// pushes it when `push` (RBI-8): the lines to print on stdout, or why it did not.
fn rebase(dir: &Path, stem: &str, onto: Option<&str>, push: bool) -> Result<Vec<String>, String> {
    let branch = issue_claim::read(dir, stem)
        .filter(|(_, c)| c.state == "merge pending")
        .map(|(_, c)| c.branch)
        .ok_or_else(|| format!("{stem}: not merge pending"))?;
    let (trunk, wt) = locate(dir, &branch)?;
    let pushed_ok = onto.is_some();
    // the caller replaces the pushed branch of its own worktree: a claim on another branch is not the one (RBI-6)
    if pushed_ok
        && git(dir, &["symbolic-ref", "--quiet", "--short", "HEAD"]).ok() != Some(branch.clone())
    {
        return Err(format!("{branch} is not checked out here"));
    }
    let (onto, name) = match onto {
        Some(r) => (r.to_string(), r.to_string()),
        None => (format!("refs/heads/{trunk}"), trunk.clone()),
    };
    let ancestor = ["merge-base", "--is-ancestor", &onto, "HEAD"];
    let holds = match run(&wt, &ancestor) {
        Ok(_) => true,
        Err(failure) if failure.code == Some(1) => false,
        Err(failure) => return Err(failure.into()),
    };
    let already = format!("{branch} already holds {name}");
    if holds && !push {
        return Ok(vec![already]);
    }
    if let Some(why) = refusal(&wt, &branch, &trunk, pushed_ok)? {
        return Err(why);
    }
    let upstream = if push {
        Some(upstream(&wt, &branch)?)
    } else {
        None
    };
    let mut lines = Vec::new();
    if holds {
        lines.push(already);
    } else {
        replay(&wt, &branch, &onto, &name, &mut lines)?;
    }
    // a branch the host already holds is not pushed; one a former run rebased but could not push is
    let head = git(&wt, &["rev-parse", "HEAD"])?;
    if let Some(up) = upstream.filter(|up| up.head != head) {
        let lease = format!("--force-with-lease={}:{}", up.merge, up.head);
        let target = format!("HEAD:{}", up.merge);
        // the hooks of the project run on the push (a `pre-push` gate), as on any push of the agent
        let mut cmd = command(&wt);
        cmd.args(["push", "--quiet", &lease, &up.remote, &target])
            .env("GIT_TERMINAL_PROMPT", "0");
        exec(cmd, None).map_err(|failure| {
            format!(
                "{branch}: rebased here, push refused: {}",
                String::from(failure)
            )
        })?;
        lines.push(format!("pushed {branch} to {}", up.name));
    }
    Ok(lines)
}

/// Replays `branch`, checked out in `wt`, onto `onto` (written `name`), settling what RBI-2 and RBI-7 settle: its
/// lines added to `lines`, or why it aborted (RBI-3).
fn replay(
    wt: &Path,
    branch: &str,
    onto: &str,
    name: &str,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    let mut git_step: Vec<&str> = vec!["rebase", "--quiet", onto];
    loop {
        let Err(failure) = run(wt, &git_step) else {
            lines.push(format!("rebased {branch} onto {name}"));
            return Ok(());
        };
        let in_progress = ["rebase-merge", "rebase-apply"]
            .iter()
            .any(|d| git(wt, &["rev-parse", "--git-path", d]).is_ok_and(|p| wt.join(p).exists()));
        if !in_progress {
            return Err(failure.into());
        }
        match settle_all(wt) {
            Ok(Ok(files)) => lines.extend(files.into_iter().map(|f| format!("settled {f}"))),
            other => {
                git(wt, &["rebase", "--abort"])?;
                let files = match other {
                    Ok(Err(files)) if !files.is_empty() => files,
                    Ok(_) => return Err(failure.into()),
                    Err(e) => return Err(e),
                };
                return Err(format!(
                    "{branch}: conflict in {}: rebase aborted, settle it in {}",
                    files.join(", "),
                    wt.display()
                ));
            }
        }
        git_step = vec!["rebase", "--continue"];
    }
}

pub(super) fn main(args: &[String]) -> u8 {
    let ref_ok = |r: &str| !r.is_empty() && !r.starts_with('-');
    let (stem, onto, push) = match args {
        [stem] => (stem, None, false),
        [stem, flag, onto] if flag == "--onto" && ref_ok(onto) => {
            (stem, Some(onto.as_str()), false)
        }
        [stem, flag, onto, p] if flag == "--onto" && ref_ok(onto) && p == "--push" => {
            (stem, Some(onto.as_str()), true)
        }
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    match rebase(Path::new("."), stem, onto, push) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            0
        }
        Err(why) => {
            eprintln!("{why}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::settle;

    // spec: RBI-2 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn keeps_both_sides_of_an_addition_over_an_empty_base() {
        let text = "a\n<<<<<<< HEAD\nx\n||||||| base\n=======\ny\n>>>>>>> c\nb\n";
        assert_eq!(settle(text).as_deref(), Some("a\nx\ny\nb\n"));
    }

    // spec: RBI-7 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn keeps_the_side_that_changed_each_line() {
        let text = "<<<<<<< HEAD\nA\nb\nc\n||||||| base\na\nb\nc\n=======\na\nB\nC\n>>>>>>> c\n";
        assert_eq!(settle(text).as_deref(), Some("A\nB\nC\n"));
    }

    // spec: RBI-7 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn keeps_a_line_both_sides_changed_alike() {
        let text = "<<<<<<< HEAD\nA\nX\nc\n||||||| base\na\nx\nc\n=======\na\nX\nC\n>>>>>>> c\n";
        assert_eq!(settle(text).as_deref(), Some("A\nX\nC\n"));
    }

    // spec: RBI-7 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn settles_both_kinds_of_hunk_in_one_file() {
        let text = "<<<<<<< HEAD\nx\n||||||| base\n=======\ny\n>>>>>>> c\nm\n\
                    <<<<<<< HEAD\nA\nb\n||||||| base\na\nb\n=======\na\nB\n>>>>>>> c\n";
        assert_eq!(settle(text).as_deref(), Some("x\ny\nm\nA\nB\n"));
    }

    // spec: RBI-7 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn refuses_a_hunk_whose_base_repeats_a_line() {
        // the trunk may have inserted `n` and removed the `k` the branch changed
        let text = "<<<<<<< HEAD\nn\nk\n||||||| base\nk\nk\n=======\nk\nK\n>>>>>>> c\n";
        assert_eq!(settle(text), None);
    }

    // spec: RBI-7 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn refuses_a_changed_line_that_is_another_line_of_the_base() {
        // the trunk may have removed `a` and added a `b`: lines shifted, not changed in place
        let text = "<<<<<<< HEAD\nb\nb\n||||||| base\na\nb\n=======\na\nB\n>>>>>>> c\n";
        assert_eq!(settle(text), None);
    }

    // spec: RBI-7 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn refuses_a_hunk_of_unequal_lengths() {
        let text = "<<<<<<< HEAD\nA\nb\nn\n||||||| base\na\nb\n=======\na\nB\n>>>>>>> c\n";
        assert_eq!(settle(text), None);
    }

    // spec: RBI-3 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn refuses_a_hunk_that_changes_a_line_of_the_base() {
        let text = "<<<<<<< HEAD\nx\n||||||| base\nold\n=======\ny\n>>>>>>> c\n";
        assert_eq!(settle(text), None);
    }

    // spec: RBI-3 (internal: the shape of a conflict hunk is cheaper to state on the text than through a rebase)
    #[test]
    fn refuses_a_hunk_without_its_base() {
        assert_eq!(settle("<<<<<<< HEAD\nx\n=======\ny\n>>>>>>> c\n"), None);
    }
}
