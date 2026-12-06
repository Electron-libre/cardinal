//! The pull requests of the branches of the `merge pending` claims (SUQ-8): the newest one of each branch, read with
//! `gh pr list --head <branch>` (STU-3), each call bounded to 10 seconds, the calls run together; read again only
//! once the set of branches changed or a minute passed, as the host limits its calls. A `gh` that cannot answer
//! gives no pull request and no error line. The checks of a pull request are folded into the one state of its
//! pipeline (SUQ-10); an open one in conflict with its base reads `conflicting` (SUQ-12).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use crate::source::{Queue, Taken};

/// How long a `gh` call may run (SUQ-8).
const LIMIT: Duration = Duration::from_secs(10);

/// How long, in seconds, the pull requests read stay shown before they are read again (STU-3).
const PERIOD: i64 = 60;

/// The newest pull request of a branch: its number, its state, `open`, `merged` or `closed` (SUQ-8), its address,
/// the state of its pipeline (SUQ-10), whether the host reads it in conflict with its base, its head commit and the
/// name of its base branch (SUQ-12).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pull {
    pub number: u64,
    pub state: &'static str,
    pub url: String,
    pub pipeline: Pipeline,
    pub conflicting: bool,
    pub head: String,
    pub base: String,
}

impl Pull {
    /// Whether it reads `open` and in conflict with its base (SUQ-12).
    pub fn open_in_conflict(&self) -> bool {
        self.state == "open" && self.conflicting
    }

    /// Whether `f` starts its merge by `skill:merge-pull-request` (SUM-7): open, and ready to merge or in conflict with
    /// its base, whatever its pipeline, as the skill settles the conflict.
    pub fn merges_in_a_session(&self) -> bool {
        self.open_in_conflict() || (self.state == "open" && self.pipeline == Pipeline::Passed)
    }
}

/// The one state the checks of a pull request fold into (SUQ-10).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pipeline {
    /// A check queued or running.
    Pending,
    /// Every check passed, or none.
    #[default]
    Passed,
    /// A check failed, was cancelled or timed out.
    Failed,
}

impl Pipeline {
    /// Its words in the queue (SUQ-8).
    pub fn words(self) -> &'static str {
        match self {
            Self::Pending => "pipeline pending",
            Self::Passed => "ready to merge",
            Self::Failed => "checks failed",
        }
    }

    /// The state the checks `rollup` (the `statusCheckRollup` of `gh`) fold into: failed over pending over passed.
    fn of(rollup: &[serde_json::Value]) -> Self {
        let failed = |c: &serde_json::Value| {
            matches!(
                c["conclusion"].as_str(),
                Some("FAILURE" | "CANCELLED" | "TIMED_OUT" | "ACTION_REQUIRED" | "STARTUP_FAILURE")
            ) || matches!(c["state"].as_str(), Some("FAILURE" | "ERROR"))
        };
        // a check run has a `status`, a status context a `state`
        let pending = |c: &serde_json::Value| match c["status"].as_str() {
            Some(status) => status != "COMPLETED",
            None => matches!(c["state"].as_str(), Some("PENDING" | "EXPECTED")),
        };
        if rollup.iter().any(failed) {
            Self::Failed
        } else if rollup.iter().any(pending) {
            Self::Pending
        } else {
            Self::Passed
        }
    }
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
        "number,state,url,statusCheckRollup,mergeable,headRefOid,baseRefName",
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

/// The first pull request of the list `gh pr list --json number,state,url,statusCheckRollup,mergeable,headRefOid,baseRefName`
/// printed as `out`.
fn parse(out: &str) -> Option<Pull> {
    let list: serde_json::Value = serde_json::from_str(out.trim()).ok()?;
    let first = list.as_array()?.first()?;
    let state = match first["state"].as_str()? {
        "OPEN" => "open",
        "MERGED" => "merged",
        "CLOSED" => "closed",
        _ => return None,
    };
    let rollup = first["statusCheckRollup"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    Some(Pull {
        number: first["number"].as_u64()?,
        state,
        url: first["url"].as_str().unwrap_or_default().to_string(),
        pipeline: Pipeline::of(rollup),
        // `UNKNOWN` while the host computes it, read again at the next read (SUQ-12)
        conflicting: first["mergeable"].as_str() == Some("CONFLICTING"),
        head: first["headRefOid"].as_str().unwrap_or_default().to_string(),
        base: first["baseRefName"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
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

    // spec: SUQ-8, SUQ-12 (internal: every form of the list, without a fake `gh` per form)
    #[test]
    fn a_list_is_read_into_its_first_pull_request() {
        assert_eq!(
            parse(r#"[{"number":3,"state":"MERGED","url":"u"},{"number":2,"state":"OPEN"}]"#),
            Some(Pull {
                number: 3,
                state: "merged",
                url: "u".to_string(),
                ..Pull::default()
            })
        );
        let open = parse(
            r#"[{"number":4,"state":"OPEN","mergeable":"CONFLICTING","headRefOid":"abc","baseRefName":"main"}]"#,
        )
        .unwrap();
        assert!(open.open_in_conflict());
        assert_eq!((open.head.as_str(), open.base.as_str()), ("abc", "main"));
        let unknown = parse(r#"[{"number":4,"state":"OPEN","mergeable":"UNKNOWN"}]"#).unwrap();
        assert!(!unknown.open_in_conflict());
        assert_eq!(parse("[]"), None);
        assert_eq!(parse(r#"[{"number":3,"state":"DRAFT"}]"#), None);
        assert_eq!(parse(r#"{"number":3}"#), None);
    }

    // spec: SUQ-10 (internal: every check form, without a fake `gh` per form)
    #[test]
    fn the_checks_fold_into_one_state_failed_over_pending_over_passed() {
        let of =
            |json: &str| Pipeline::of(serde_json::from_str::<Vec<_>>(json).unwrap().as_slice());
        let run = |status: &str, conclusion: &str| {
            format!(r#"{{"status":"{status}","conclusion":"{conclusion}"}}"#)
        };
        let ctx = |state: &str| format!(r#"{{"state":"{state}"}}"#);
        assert_eq!(of("[]"), Pipeline::Passed);
        for c in ["SUCCESS", "NEUTRAL", "SKIPPED"] {
            assert_eq!(
                of(&format!("[{}]", run("COMPLETED", c))),
                Pipeline::Passed,
                "{c}"
            );
        }
        for c in [
            "FAILURE",
            "CANCELLED",
            "TIMED_OUT",
            "ACTION_REQUIRED",
            "STARTUP_FAILURE",
        ] {
            let both = format!("[{},{}]", run("QUEUED", ""), run("COMPLETED", c));
            assert_eq!(of(&both), Pipeline::Failed, "{c}");
        }
        for s in ["QUEUED", "IN_PROGRESS", "WAITING", "PENDING"] {
            assert_eq!(of(&format!("[{}]", run(s, ""))), Pipeline::Pending, "{s}");
        }
        assert_eq!(of(&format!("[{}]", ctx("SUCCESS"))), Pipeline::Passed);
        for s in ["PENDING", "EXPECTED"] {
            assert_eq!(of(&format!("[{}]", ctx(s))), Pipeline::Pending, "{s}");
        }
        for s in ["FAILURE", "ERROR"] {
            assert_eq!(of(&format!("[{}]", ctx(s))), Pipeline::Failed, "{s}");
        }
    }
}
