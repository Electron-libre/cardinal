//! The pull requests of the branches of the `merge pending` claims (SUQ-8): the newest one of each branch, read with
//! `gh pr list --head <branch>` (STU-3), each call bounded to 10 seconds, the calls run together; read again only
//! once the set of branches changed or a minute passed, as the host limits its calls. A `gh` that cannot answer
//! gives no pull request and no error line.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use crate::source::{Memo, Queue, Taken};

/// How long a `gh` call may run (SUQ-8).
const LIMIT: Duration = Duration::from_secs(10);

/// How long, in seconds, the pull requests read stay shown before they are read again (STU-3).
const PERIOD: i64 = 60;

/// The newest pull request of a branch: its number and its state, `open`, `merged` or `closed` (SUQ-8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pull {
    pub number: u64,
    pub state: &'static str,
}

/// Each branch read, with its newest pull request.
type Pulls = Vec<(String, Option<Pull>)>;

/// The `gh` to run: `CARDINAL_UI_GH`, else `gh` on the `PATH` (SUQ-8).
fn gh() -> PathBuf {
    std::env::var_os("CARDINAL_UI_GH").map_or_else(|| PathBuf::from("gh"), PathBuf::from)
}

/// Sets the pull request of each issue of `queue` a `merge pending` claim takes, read in `dir` at `now` (seconds
/// since the Unix epoch).
pub fn read(dir: &Path, queue: &mut Queue, now: i64) {
    static LAST: Mutex<Memo<Pulls>> = Mutex::new(Memo::new());
    let mut branches: Vec<&str> = queue.issues.iter().filter_map(pending_branch).collect();
    branches.sort_unstable();
    branches.dedup();
    if branches.is_empty() {
        return;
    }
    let pulls = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(key(dir, &branches, now), || newest(dir, &branches));
    for issue in &mut queue.issues {
        let pull = pending_branch(issue)
            .and_then(|b| pulls.iter().find(|(branch, _)| branch == b))
            .and_then(|(_, pull)| pull.clone());
        issue.pull = pull;
    }
}

/// The branch of the `merge pending` claim that takes `issue`, if any.
fn pending_branch(issue: &crate::source::Issue) -> Option<&str> {
    match &issue.taken {
        Some(Taken::Claim { state, branch, .. }) if state == "merge pending" => Some(branch),
        _ => None,
    }
}

/// The key of a read of the pull requests of `branches` in `dir` at `now`: it changes with the branches and each
/// [`PERIOD`] (STU-3).
fn key(dir: &Path, branches: &[&str], now: i64) -> String {
    format!(
        "{}\n{}\n{}",
        dir.display(),
        branches.join("\n"),
        now.div_euclid(PERIOD)
    )
}

/// The newest pull request of each branch of `branches`, the calls run together so a host that hangs holds the read
/// [`LIMIT`] once.
fn newest(dir: &Path, branches: &[&str]) -> Pulls {
    std::thread::scope(|scope| {
        let calls: Vec<_> = branches
            .iter()
            .map(|b| (b, scope.spawn(move || pull(dir, b))))
            .collect();
        calls
            .into_iter()
            .map(|(b, call)| ((*b).to_string(), call.join().ok().flatten()))
            .collect()
    })
}

/// The newest pull request whose head is `branch`; `None` when it has none or `gh` cannot tell (SUQ-8).
fn pull(dir: &Path, branch: &str) -> Option<Pull> {
    let args = [
        "pr",
        "list",
        "--head",
        branch,
        "--state",
        "all",
        "--json",
        "number,state",
        "--limit",
        "1",
    ];
    let mut command = Command::new(gh());
    command.args(args).current_dir(dir);
    let (out, _, code) = crate::bounded::run("gh pr list", &mut command, LIMIT).ok()??;
    if code != 0 {
        return None;
    }
    parse(&out)
}

/// The first pull request of the list `gh pr list --json number,state` printed as `out`.
fn parse(out: &str) -> Option<Pull> {
    let list: serde_json::Value = serde_json::from_str(out.trim()).ok()?;
    let first = list.as_array()?.first()?;
    let state = match first["state"].as_str()? {
        "OPEN" => "open",
        "MERGED" => "merged",
        "CLOSED" => "closed",
        _ => return None,
    };
    Some(Pull {
        number: first["number"].as_u64()?,
        state,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: STU-3 (internal: the minute between two reads would hold a test of the binary a minute)
    #[test]
    fn the_pull_requests_are_read_again_once_the_branches_or_the_minute_change() {
        let dir = Path::new("/p");
        let at = |now| key(dir, &["a", "b"], now);
        assert_eq!(at(120), at(179));
        assert_ne!(at(179), at(180));
        assert_ne!(at(120), key(dir, &["a"], 120));
    }

    // spec: SUQ-8 (internal: every form of the list, without a fake `gh` per form)
    #[test]
    fn a_list_is_read_into_its_first_pull_request() {
        let pull = |number, state| Some(Pull { number, state });
        assert_eq!(
            parse(r#"[{"number":3,"state":"MERGED"},{"number":2,"state":"OPEN"}]"#),
            pull(3, "merged")
        );
        assert_eq!(parse("[]"), None);
        assert_eq!(parse(r#"[{"number":3,"state":"DRAFT"}]"#), None);
        assert_eq!(parse(r#"{"number":3}"#), None);
    }
}
