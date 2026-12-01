//! What `cardinal-ui` reads of a project (STU-3): the documents of `cardinal run next-issue --json`,
//! `cardinal run roadmap --json` and `cardinal run release --json` (NXT-19, RMP-8, REL-15) and the worktrees git lists, each with the session of its lock
//! (WSL-9) and its wait mark (SWT-3), the pull requests of the `merge pending` branches (SUQ-8), the `merge_back` of `.claude/cardinal.toml` when
//! `next-issue` prints none (SUM-6) and, in a zellij
//! session, the names of its tabs (STU-10). A source that cannot
//! be read gives the line its panel shows instead (STU-6).

pub use cardinal_state::alive;
use cardinal_state::{Lock, Wait, LOCK_FILE, WAIT_FILE};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

/// The version of the documents of the tools this UI reads (NXT-19, RMP-8, REL-15).
const VERSION: u64 = 1;

/// A milestone of `roadmap --json` (RMP-8).
pub struct Milestone {
    pub name: String,
    pub state: Option<String>,
    /// The reason of its hold, `""` when it gives none, `None` when it is not on hold (RMP-8).
    pub on_hold: Option<String>,
    /// Its goal and its why, for its summary (SUQ-6).
    pub goal: Option<String>,
    pub why: Option<String>,
    /// The `roadmap` document that holds it, relative to the root of the project, to open it (SUD-4).
    pub document: Option<String>,
    pub open: usize,
    pub listed: usize,
    /// Whether `release --json` lists it (STU-1).
    pub awaits_release: bool,
    /// The version `release --json` proposes when it lists it, `None` when it proposes none.
    pub proposed: Option<String>,
}

/// The milestones of `roadmap --json`, and the error line of a `release --json` that could not be read (STU-6).
#[derive(Default)]
pub struct Milestones {
    pub list: Vec<Milestone>,
    pub release_error: Option<String>,
}

/// What takes an issue (NXT-19).
pub enum Taken {
    Claim {
        state: String,
        worktree: String,
        branch: String,
        alive: bool,
    },
    Branch {
        branch: String,
        worktree: Option<String>,
    },
}

/// An open issue of `next-issue --json` (NXT-19).
pub struct Issue {
    pub stem: String,
    /// Its `title` and its `goal`, for its summary (SUQ-6).
    pub title: Option<String>,
    pub goal: Option<String>,
    pub priority: Option<String>,
    pub state: String,
    pub milestone: Option<String>,
    /// The stems of its `depends_on`, in its order (SUQ-1).
    pub depends_on: Vec<String>,
    pub taken: Option<Taken>,
    /// Whether a tab of the current zellij session is named after its stem (STU-10).
    pub tab: bool,
    /// The newest pull request of the branch of its `merge pending` claim (SUQ-8).
    pub pull: Option<crate::pulls::Pull>,
}

/// The queue of `next-issue --json`, and the problems it reported on stderr (NXT-2, STU-6).
#[derive(Default)]
pub struct Queue {
    pub next: Option<String>,
    pub issues: Vec<Issue>,
    pub problems: Vec<String>,
    /// How the project merges an issue back (NXT-19, SUM-6).
    pub merge_back: MergeBack,
}

/// The `merge_back` of `next-issue --json` (NXT-19), else of `.claude/cardinal.toml` when the document has none:
/// how the project merges an issue back (SUM-6).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MergeBack {
    /// `"local"`: the UI fast-forwards the trunk to the branch (SUM-1).
    Local,
    /// `"pull-request"`: the trunk moves only by the pull of SUM-5.
    #[default]
    PullRequest,
    /// Another string, or `None` for `null`: the UI merges nothing.
    Unknown(Option<String>),
}

impl MergeBack {
    /// The `merge_back` of the document `doc`, else, when it has no such field (the tools of an older `cardinal`),
    /// that of the configuration of the project at `root` (SUM-6).
    fn of(doc: &Value, root: &Path) -> Self {
        match doc.get("merge_back") {
            None => Self::named(configured(root).as_deref()),
            Some(v) => Self::named(v.as_str()),
        }
    }

    /// The `merge_back` named `name`, `None` for `null`.
    fn named(name: Option<&str>) -> Self {
        match name {
            Some("local") => Self::Local,
            Some("pull-request") => Self::PullRequest,
            other => Self::Unknown(other.map(str::to_string)),
        }
    }
}

/// The `merge_back` of the `[project]` table of `.claude/cardinal.toml` of the project at `root` as `next-issue`
/// writes it (NXT-19): `"pull-request"` when the file or the key is missing, `None` when the file cannot be read or
/// parsed or the key is not a string.
fn configured(root: &Path) -> Option<String> {
    let text = match std::fs::read_to_string(root.join(".claude/cardinal.toml")) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some("pull-request".into()),
        Err(_) => return None,
    };
    let config: toml::Table = text.parse().ok()?;
    match config.get("project") {
        None => Some("pull-request".into()),
        Some(toml::Value::Table(project)) => match project.get("merge_back") {
            None => Some("pull-request".into()),
            Some(v) => v.as_str().map(str::to_string),
        },
        Some(_) => None,
    }
}

/// The session that holds the lock of a worktree (STU-7).
pub struct Session {
    pub id: String,
    /// The process of the session, as the lock names it.
    pub pid: String,
    /// Whether the session has not ended: its lock is not stale (STU-7, WSL-1).
    pub alive: bool,
    /// Since when (seconds since the Unix epoch) and why it waits for the user, when it runs and the mark of the
    /// worktree names it (STU-13).
    pub waiting: Option<(i64, String)>,
}

/// A worktree of `git worktree list` (STU-7).
pub struct Worktree {
    pub path: String,
    /// Its branch, `None` when it is detached.
    pub branch: Option<String>,
    pub session: Option<Session>,
    /// Whether it is a linked worktree whose branch has its close on the trunk (STU-23).
    pub merged: bool,
    /// Locked by `git worktree lock`, which `worktree close` refuses (SUE-3).
    pub locked: bool,
}

/// Everything the screen shows; each panel holds its error line when it could not be read (STU-6).
pub struct State {
    pub milestones: Result<Milestones, String>,
    pub queue: Result<Queue, String>,
    pub worktrees: Result<Vec<Worktree>, String>,
    /// The lines of the last measure (STU-16), whether one runs and the error of the last one (STU-17, STU-19).
    pub measure: Vec<String>,
    pub measuring: bool,
    pub measure_error: Option<String>,
    /// The charts of the last measure (SUC-2).
    pub charts: [crate::charts::Chart; 4],
    /// The done issues of the last measure (SUC-7).
    pub issues: crate::timeline::Timeline,
    /// The usage limits of the Claude plan (STU-37).
    pub limits: String,
}

/// The `cardinal` to run: `CARDINAL_UI_CARDINAL`, else `cardinal` on the `PATH` (STU-5).
pub fn cardinal() -> PathBuf {
    std::env::var_os("CARDINAL_UI_CARDINAL")
        .map_or_else(|| PathBuf::from("cardinal"), PathBuf::from)
}

/// The `zellij` to run: `CARDINAL_UI_ZELLIJ`, else `zellij` on the `PATH` (SUA-10).
pub fn zellij() -> PathBuf {
    std::env::var_os("CARDINAL_UI_ZELLIJ").map_or_else(|| PathBuf::from("zellij"), PathBuf::from)
}

/// Whether the UI runs in a zellij session (SUA-1).
pub fn in_zellij() -> bool {
    std::env::var_os("ZELLIJ").is_some()
}

/// Why the action `action` starts nothing outside zellij (SUA-5, SUA-11, SUA-17, SUA-20, SUA-24).
pub fn needs_zellij(action: &str) -> String {
    format!("{action} needs zellij: run cardinal-ui in a zellij session")
}

/// The names of the tabs of the current zellij session; none outside zellij or when they cannot be listed (SUA-10).
fn tabs(dir: &Path) -> Vec<String> {
    if !in_zellij() {
        return Vec::new();
    }
    let args = ["action", "list-tabs", "--json"];
    let Ok((out, _, 0)) = crate::zellij::run("zellij action list-tabs --json", &args, dir) else {
        return Vec::new();
    };
    let list = serde_json::from_str::<Value>(out.trim()).unwrap_or_default();
    array(&list)
        .iter()
        .filter_map(|t| string(&t["name"]))
        .collect()
}

/// The output of `program args` in `dir`: stdout, stderr and exit code; the error line of STU-6 when it cannot run.
pub fn run(
    name: &str,
    program: &Path,
    args: &[&str],
    dir: &Path,
) -> Result<(String, String, i32), String> {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{name}: cannot run {}: {e}", program.display()))?;
    Ok((
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    ))
}

/// The error line of a failed run: the exit code and the first line of stderr (STU-6).
pub use cardinal_state::failure;

/// Runs `git args` in `dir`, named `git <args>`: its stdout, stderr and exit code; the error line of STU-6 when it
/// cannot run. Every git command of the UI goes through it.
pub fn git_run(dir: &Path, args: &[&str]) -> Result<(String, String, i32), String> {
    run(&git_name(args), Path::new("git"), args, dir)
}

/// The name of `git args` in an error line.
fn git_name(args: &[&str]) -> String {
    format!("git {}", args.join(" "))
}

/// Runs `git args` in `dir`: its stdout, or the error line of STU-6.
pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let (out, err, code) = git_run(dir, args)?;
    if code != 0 {
        return Err(failure(&git_name(args), code, &err));
    }
    Ok(out)
}

/// The main worktree of the repository of `dir` and its branch, `None` when detached.
pub fn main_worktree(dir: &Path) -> Result<(PathBuf, Option<String>), String> {
    let list = git(dir, &["worktree", "list", "--porcelain"])?;
    cardinal_state::worktree::main(&cardinal_state::worktree::parse(&list))
}

/// The main worktree of the repository of `dir` and its trunk, once it is on a branch, clean and held by no running
/// session; else why not (SUM-2, SUA-11).
pub fn free_main_worktree(dir: &Path) -> Result<(PathBuf, String), String> {
    let (main, trunk) = main_worktree(dir)?;
    let trunk = trunk.ok_or("main worktree not on a branch")?;
    if !git(&main, &["status", "--porcelain"])?.trim().is_empty() {
        return Err("main worktree has uncommitted changes or untracked files".to_string());
    }
    if let Some(s) = session(&main).filter(|s| s.alive) {
        return Err(format!("session {} works in the main worktree", s.id));
    }
    Ok((main, trunk))
}

/// Whether `ancestor` is an ancestor of `descendant` in the repository of `dir` (`git merge-base --is-ancestor`);
/// the error line of STU-6 when git cannot run or cannot answer.
pub fn is_ancestor(dir: &Path, ancestor: &str, descendant: &str) -> Result<bool, String> {
    let args = ["merge-base", "--is-ancestor", ancestor, descendant];
    match git_run(dir, &args)? {
        (_, _, 0) => Ok(true),
        (_, _, 1) => Ok(false),
        (_, err, code) => Err(failure(&git_name(&args), code, &err)),
    }
}

/// Whether the revision `head` is merged into the revision `trunk` in the repository of `dir`, by the rule of
/// `worktree close` (PAR-6): an ancestor, a rebase or a squash (SUE-3).
pub fn merge_state(dir: &Path, head: &str, trunk: &str) -> cardinal_state::merge::Merge {
    let answer = |args: &[&str]| {
        git_run(dir, args).map_or((None, String::new()), |(out, _, code)| (Some(code), out))
    };
    cardinal_state::merge::merge_state(answer, head, trunk)
}

/// The document `cardinal run <tool> --json` prints in `dir`, checked (STU-6), and its stderr; exit code 1 is
/// accepted when `problems` is set (the problems of the issue files of `next-issue`).
pub fn document(
    tool: &str,
    options: &[&str],
    dir: &Path,
    problems: bool,
) -> Result<(Value, String), String> {
    let args: Vec<&str> = ["run", tool]
        .iter()
        .chain(options)
        .chain(&["--json"])
        .copied()
        .collect();
    let (out, err, code) = run(tool, &cardinal(), &args, dir)?;
    if code != 0 && !(problems && code == 1) {
        return Err(failure(tool, code, &err));
    }
    match parse(tool, &out) {
        Ok(doc) => Ok((doc, err)),
        // a failure with exit code 1 prints no document: its stderr says why
        Err(e) if code != 0 && e.ends_with(": not JSON") => Err(failure(tool, code, &err)),
        Err(e) => Err(e),
    }
}

/// The JSON object `tool` printed as `out`, of version 1; else the error line of STU-6.
pub fn parse(tool: &str, out: &str) -> Result<Value, String> {
    let doc = serde_json::from_str::<Value>(out.trim())
        .ok()
        .filter(Value::is_object)
        .ok_or_else(|| format!("{tool}: not JSON"))?;
    match doc["version"].as_u64() {
        Some(VERSION) => Ok(doc),
        Some(v) => Err(format!("{tool}: version {v} unsupported")),
        None => Err(format!("{tool}: version {} unsupported", doc["version"])),
    }
}

pub fn string(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

pub fn array(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

/// The document of `release --json` (REL-15), run again only once the commit of `HEAD`, a tag or the document
/// `roadmap` printed changed since its last run (STU-3): it reads the commits since the last tag, too costly to run
/// at each read of the screen.
fn release(dir: &Path, roadmap: &Value) -> Result<Value, String> {
    static LAST: std::sync::Mutex<Memo<Result<Value, String>>> = std::sync::Mutex::new(Memo::new());
    let read = || document("release", &[], dir, false).map(|(doc, _)| doc);
    let out = |args: &[&str]| git(dir, args).ok();
    let key = out(&["rev-parse", "HEAD"]).zip(out(&["for-each-ref", "refs/tags"]));
    match key {
        Some((head, tags)) => {
            let key = format!("{}\n{head}{tags}{roadmap}", dir.display());
            LAST.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .get(key, read)
        }
        // no commit nor tags to key it on: run it each time
        None => read(),
    }
}

/// The milestones of `roadmap --json` (RMP-8), each marked when `release --json` (REL-15), run only when one of
/// them is `done`, lists it by its name and its document (STU-1, STU-3); a `release` that cannot be read leaves them
/// unmarked with its error line (STU-6).
fn milestones(dir: &Path) -> Result<Milestones, String> {
    let (doc, _) = document("roadmap", &["--open"], dir, false)?;
    let listed = array(&doc["milestones"]);
    let release = if listed.iter().any(|m| m["state"] == "done") {
        Some(release(dir, &doc))
    } else {
        None
    };
    let (release, release_error) = match release {
        Some(Ok(doc)) => (Some(doc), None),
        Some(Err(e)) => (None, Some(e)),
        None => (None, None),
    };
    let awaits = |m: &Value| {
        release.as_ref().is_some_and(|doc| {
            array(&doc["milestones"])
                .iter()
                .any(|r| r["name"] == m["name"] && r["document"] == m["document"])
        })
    };
    let proposed = release.as_ref().and_then(|doc| string(&doc["proposed"]));
    let list = listed
        .iter()
        .map(|m| {
            let issues = array(&m["issues"]);
            Milestone {
                name: string(&m["name"]).unwrap_or_default(),
                state: string(&m["state"]),
                on_hold: string(&m["on_hold"]),
                goal: string(&m["goal"]),
                why: string(&m["why"]),
                document: string(&m["document"]),
                open: issues.iter().filter(|i| i["open"] == true).count(),
                listed: issues.len(),
                awaits_release: awaits(m),
                proposed: if awaits(m) { proposed.clone() } else { None },
            }
        })
        .collect();
    Ok(Milestones {
        list,
        release_error,
    })
}

fn taken(v: &Value) -> Option<Taken> {
    match v["by"].as_str()? {
        "claim" => Some(Taken::Claim {
            state: string(&v["state"]).unwrap_or_default(),
            worktree: string(&v["worktree"]).unwrap_or_default(),
            branch: string(&v["branch"]).unwrap_or_default(),
            // unknown counts as alive: an ended session is resumed (SUA-1), so it must be stated
            alive: v["session_alive"] != false,
        }),
        _ => Some(Taken::Branch {
            branch: string(&v["branch"]).unwrap_or_default(),
            worktree: string(&v["worktree"]),
        }),
    }
}

/// The queue of `next-issue --json` (NXT-19).
pub fn queue(dir: &Path, tabs: &[String]) -> Result<Queue, String> {
    let (doc, err) = document("next-issue", &[], dir, true)?;
    Ok(Queue {
        next: string(&doc["next"]),
        issues: array(&doc["issues"])
            .iter()
            .map(|i| Issue {
                tab: i["stem"]
                    .as_str()
                    .is_some_and(|s| tabs.iter().any(|t| t == s)),
                stem: string(&i["stem"]).unwrap_or_default(),
                title: string(&i["title"]),
                goal: string(&i["goal"]),
                priority: string(&i["priority"]),
                state: string(&i["state"]).unwrap_or_default(),
                milestone: string(&i["milestone"]),
                depends_on: array(&i["depends_on"]).iter().filter_map(string).collect(),
                taken: taken(&i["taken"]),
                pull: None,
            })
            .collect(),
        problems: err
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_string)
            .collect(),
        merge_back: MergeBack::of(&doc, dir),
    })
}

/// The path of the file `name` of the git directory of the worktree `path`.
pub fn git_path(path: &Path, name: &str) -> Option<PathBuf> {
    let args = ["rev-parse", "--path-format=absolute", "--git-path", name];
    git(path, &args).ok().map(|out| PathBuf::from(out.trim()))
}

/// The path of the file `name` of the git directory of the worktree `path` of the repository of `repo`, also when
/// the directory `path` is gone: then the one of the directories of `<common dir>/worktrees` whose `gitdir` names
/// `<path>/.git` (SUE-3).
pub fn worktree_git_path(repo: &Path, path: &Path, name: &str) -> Option<PathBuf> {
    if path.try_exists().unwrap_or(true) {
        return git_path(path, name);
    }
    let args = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
    let out = git(repo, &args).ok()?;
    let dot_git = path.join(".git");
    std::fs::read_dir(Path::new(out.trim()).join("worktrees"))
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|admin| {
            std::fs::read_to_string(admin.join("gitdir"))
                .is_ok_and(|gitdir| Path::new(gitdir.trim()) == dot_git)
        })
        .map(|admin| admin.join(name))
}

/// The session of the lock of the worktree `path`, read from the file `cardinal-session` of its git directory
/// (WSL-9), with the wait mark `cardinal-waiting` that names it while it runs (SWT-3); `None` when there is none
/// (STU-7, STU-13).
pub fn session(path: &Path) -> Option<Session> {
    session_of(path, path)
}

/// The session of SUE-3: that of `session` for the worktree `path` of the repository of `repo`, read also when the
/// directory `path` is gone.
fn session_of(repo: &Path, path: &Path) -> Option<Session> {
    let file = |name| std::fs::read_to_string(worktree_git_path(repo, path, name)?).ok();
    let lock = worktree_git_path(repo, path, LOCK_FILE)?;
    let holder = Lock::read(&lock)?;
    let alive = holder.runs(&lock);
    let Lock { session: id, pid } = holder;
    let waiting = file(WAIT_FILE)
        .and_then(|mark| Wait::parse(&mark))
        .filter(|w| alive && w.session == id)
        .and_then(|w| Some((i64::try_from(w.since).ok()?, w.reason)));
    Some(Session {
        id,
        pid,
        alive,
        waiting,
    })
}

/// Whether the branch `trunk` holds the close of the issue `stem`, `issues/done/<stem>.md` (SUM-2, STU-23,
/// SUE-3); the error line of STU-6 when git cannot run.
pub fn holds_close(dir: &Path, trunk: &str, stem: &str) -> Result<bool, String> {
    let close = format!("refs/heads/{trunk}:issues/done/{stem}.md");
    let args = ["cat-file", "-e", &close];
    Ok(git_run(dir, &args)?.2 == 0)
}

/// The worktrees of the repository of `dir`, in the order of `git worktree list --porcelain` (STU-7).
pub fn worktrees(dir: &Path) -> Result<Vec<Worktree>, String> {
    let out = git(dir, &["worktree", "list", "--porcelain"])?;
    let all = cardinal_state::worktree::parse(&out);
    let trunk = cardinal_state::worktree::main_record(&all)
        .ok()
        .and_then(|m| m.branch.clone());
    let mut list: Vec<Worktree> = all
        .into_iter()
        .map(|w| Worktree {
            path: w.path.to_string_lossy().into_owned(),
            branch: w.branch,
            session: None,
            merged: false,
            locked: w.locked,
        })
        .collect();
    for w in &mut list {
        w.session = session_of(dir, Path::new(&w.path));
    }
    if let Some(trunk) = trunk {
        for w in list.iter_mut().skip(1) {
            w.merged = w
                .branch
                .as_deref()
                .is_some_and(|b| holds_close(dir, &trunk, b) == Ok(true));
        }
    }
    Ok(list)
}

/// The root of the work tree of `dir`, `dir` itself outside a git repository (STU-5).
pub fn root(dir: &Path) -> PathBuf {
    let args = ["rev-parse", "--show-toplevel"];
    match git(dir, &args) {
        Ok(out) if !out.trim().is_empty() => PathBuf::from(out.trim()),
        _ => dir.to_path_buf(),
    }
}

/// Reads the project of `dir`, the root of its work tree (STU-5), and its last measure, `measuring` and the error
/// `measure_error` of the last one, and its charts.
pub fn read(dir: &Path, measuring: bool, measure_error: Option<String>) -> State {
    // resolved once: it runs git (STU-18)
    let cache = crate::measures::directory(dir);
    State {
        milestones: milestones(dir),
        queue: queue(dir, &tabs(dir)).map(|mut q| {
            crate::pulls::read(dir, &mut q, chrono::Utc::now().timestamp());
            q
        }),
        worktrees: worktrees(dir),
        measure: crate::measures::lines(cache.as_deref()),
        measuring,
        measure_error,
        charts: crate::charts::charts(cache.as_deref()),
        issues: crate::timeline::read(cache.as_deref()),
        limits: crate::limits::read(chrono::Utc::now().timestamp()),
    }
}

/// The last result of a costly read and the key it was read under, so a read under the same key returns it again
/// instead of running again (STU-3).
pub struct Memo<T> {
    last: Option<(String, T)>,
}

impl<T: Clone> Memo<T> {
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// The result of `read` under `key`: the last one when `key` is the key it was read under.
    pub fn get(&mut self, key: String, read: impl FnOnce() -> T) -> T {
        if let Some((last, value)) = &self.last {
            if *last == key {
                return value.clone();
            }
        }
        let value = read();
        self.last = Some((key, value.clone()));
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: SUM-6 (internal: the cases of the file a fake `cardinal` cannot vary cheaply through the binary)
    #[test]
    fn the_merge_back_of_the_config_follows_the_rules_of_next_issue() {
        let root = tempfile::tempdir().unwrap();
        let of = |text: Option<&str>| {
            let dir = root.path().join(".claude");
            let _ = std::fs::remove_dir_all(&dir);
            if let Some(text) = text {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join("cardinal.toml"), text).unwrap();
            }
            MergeBack::of(&serde_json::json!({}), root.path())
        };
        assert_eq!(of(None), MergeBack::PullRequest);
        assert_eq!(of(Some("[project]\n")), MergeBack::PullRequest);
        assert_eq!(of(Some("[cardinal]\n")), MergeBack::PullRequest);
        assert_eq!(of(Some("[project\n")), MergeBack::Unknown(None));
        assert_eq!(of(Some("project = 1\n")), MergeBack::Unknown(None));
        assert_eq!(
            of(Some("[project]\nmerge_back = \"squash\"\n")),
            MergeBack::Unknown(Some("squash".into()))
        );
        let doc = serde_json::json!({"merge_back": "pull-request"});
        std::fs::create_dir_all(root.path().join(".claude")).unwrap();
        std::fs::write(
            root.path().join(".claude/cardinal.toml"),
            "[project]\nmerge_back = \"local\"\n",
        )
        .unwrap();
        assert_eq!(MergeBack::of(&doc, root.path()), MergeBack::PullRequest);
    }

    // spec: STU-3 (internal: only the reads of the terminal screen repeat, `--print` reads once)
    #[test]
    fn a_read_under_the_same_key_is_not_run_again() {
        let mut memo = Memo::new();
        let mut runs = 0;
        let mut read = |memo: &mut Memo<u32>, key: &str| {
            memo.get(key.to_string(), || {
                runs += 1;
                runs
            })
        };
        assert_eq!(read(&mut memo, "a"), 1);
        assert_eq!(read(&mut memo, "a"), 1);
        assert_eq!(read(&mut memo, "b"), 2);
        assert_eq!(read(&mut memo, "a"), 3);
    }
}
