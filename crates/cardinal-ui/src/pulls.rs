//! The pull requests of the branches of the `merge pending` claims (SUQ-8): the newest one of each branch, read with
//! `gh pr list --head <branch>` (STU-3), each call bounded to 10 seconds, the calls run together; read again only
//! once the set of branches changed or a minute passed, as the host limits its calls. A `gh` that cannot answer
//! gives no pull request and no error line.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use crate::source::{Queue, Taken};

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
pub(crate) fn gh() -> PathBuf {
    std::env::var_os("CARDINAL_UI_GH").map_or_else(|| PathBuf::from("gh"), PathBuf::from)
}

/// Sets the pull request of each issue of `queue` a `merge pending` claim takes, read in `dir` at `now` (seconds
/// since the Unix epoch).
pub fn read(dir: &Path, queue: &mut Queue, now: i64) {
    let mut branches: Vec<&str> = queue.issues.iter().filter_map(pending_branch).collect();
    branches.sort_unstable();
    branches.dedup();
    if branches.is_empty() {
        return;
    }
    let key = key(dir, &branches);
    let mut last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !last.as_ref().is_some_and(|l| l.fresh(&key, now)) {
        // the time of the start, so a call that hangs past a minute is not run again at the next read
        *last = Some(Last {
            key,
            at: now,
            pulls: newest(dir, &branches),
        });
    }
    let pulls = last.as_ref().map_or(&[][..], |l| l.pulls.as_slice());
    for issue in &mut queue.issues {
        let pull = pending_branch(issue)
            .and_then(|b| pulls.iter().find(|(branch, _)| branch == b))
            .and_then(|(_, pull)| pull.clone());
        issue.pull = pull;
    }
}

/// The last read of the pull requests, shared by the reads of the screen.
static LAST: Mutex<Option<Last>> = Mutex::new(None);

/// Forgets the last read, so the next one asks `gh` again: after the opening of a pull request (STU-3, SUO-1).
pub fn forget() {
    *LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// The branch of the `merge pending` claim that takes `issue`, if any.
fn pending_branch(issue: &crate::source::Issue) -> Option<&str> {
    match &issue.taken {
        // an empty `--head` filters nothing: it would show the newest pull request of the repository
        Some(Taken::Claim { state, branch, .. })
            if state == "merge pending" && !branch.is_empty() =>
        {
            Some(branch)
        }
        _ => None,
    }
}

/// The last read of the pull requests: the key of its branches, when it started and what it read.
struct Last {
    key: String,
    at: i64,
    pulls: Pulls,
}

impl Last {
    /// Whether it still holds at `now` for the branches of `key`: the same branches, less than [`PERIOD`] since it
    /// started (STU-3).
    fn fresh(&self, key: &str, now: i64) -> bool {
        self.key == key && (self.at..self.at + PERIOD).contains(&now)
    }
}

/// The key of a read of the pull requests of `branches` in `dir`.
fn key(dir: &Path, branches: &[&str]) -> String {
    format!("{}\n{}", dir.display(), branches.join("\n"))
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
pub fn pull(dir: &Path, branch: &str) -> Option<Pull> {
    list(dir, branch).ok().flatten()
}

/// The newest pull request whose head is `branch`, `None` when it has none; why not when `gh` cannot run, exits
/// non-zero, does not answer within [`LIMIT`] or prints no list it reads (SUQ-8, SUO-2).
pub fn list(dir: &Path, branch: &str) -> Result<Option<Pull>, String> {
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
    let name = "gh pr list";
    let out = match crate::bounded::run(name, &mut command, LIMIT)? {
        Some((out, _, 0)) => out,
        Some((_, err, code)) => return Err(crate::source::failure(name, code, &err)),
        None => return Err(format!("{name}: no answer after {} s", LIMIT.as_secs())),
    };
    let unread = || format!("{name}: no list read");
    let list: serde_json::Value = serde_json::from_str(out.trim()).map_err(|_| unread())?;
    if list.as_array().is_some_and(Vec::is_empty) {
        return Ok(None);
    }
    parse(&out).map(Some).ok_or_else(unread)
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
        let last = Last {
            key: key(dir, &["a", "b"]),
            at: 159,
            pulls: Vec::new(),
        };
        assert!(last.fresh(&key(dir, &["a", "b"]), 159));
        assert!(last.fresh(&key(dir, &["a", "b"]), 218));
        assert!(!last.fresh(&key(dir, &["a", "b"]), 219));
        assert!(!last.fresh(&key(dir, &["a"]), 160));
        // a clock set back reads again
        assert!(!last.fresh(&key(dir, &["a", "b"]), 100));
    }

    // spec: STU-3 (internal: the minute the cache would hold a test of the binary)
    #[test]
    fn an_opened_pull_request_forgets_the_last_read() {
        *LAST.lock().unwrap() = Some(Last {
            key: key(Path::new("/p"), &["a"]),
            at: 0,
            pulls: Vec::new(),
        });
        forget();
        assert!(LAST.lock().unwrap().is_none());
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
