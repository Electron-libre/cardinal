//! The sessions of the UI as background sessions of Claude Code (SUB, ADR 0039): started with `claude --bg`, found in
//! `claude agents --json --all` by their name and their directory, each call bounded in time (SUB-10).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;

use super::{failed, Sessions};
use crate::bounded;
use crate::source::{self, array, string, Memo, Session};

/// How long `claude agents` may run (SUB-10).
const LIMIT: Duration = Duration::from_secs(5);

/// How long `claude --bg` may run (SUB-10).
const START_LIMIT: Duration = Duration::from_secs(30);

/// The background sessions of Claude Code.
pub struct Background;

/// A background session `claude agents` lists (SUB-9).
#[derive(Clone)]
pub struct Agent {
    /// The id `attach` and `stop` take.
    pub id: String,
    /// The id of its session, the one the lock of its worktree names.
    pub session: String,
    name: String,
    cwd: PathBuf,
    /// Whether its process runs: it is asleep otherwise.
    pub running: bool,
    /// When it started, to pick the newest (SUB-11).
    started: u64,
}

/// The `claude` to run: `CARDINAL_UI_CLAUDE`, else `claude` on the `PATH` (SUB-8).
fn claude() -> PathBuf {
    std::env::var_os("CARDINAL_UI_CLAUDE").map_or_else(|| PathBuf::from("claude"), PathBuf::from)
}

/// `path` with its symlinks resolved, as it is when it cannot be (SUB-9).
pub fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// The line of a call `name` that has not answered within `limit` (SUB-10).
fn no_answer(name: &str, limit: Duration) -> String {
    format!("{name}: no answer after {} s", limit.as_secs())
}

/// The stdout of `claude args` run in `dir`, its line when it fails or has not answered within [`LIMIT`] (SUB-10).
fn call(dir: &Path, args: &[&str]) -> Result<String, String> {
    let name = format!("claude {}", args.join(" "));
    let mut command = Command::new(claude());
    command.args(args).current_dir(dir);
    let (out, err, code) =
        bounded::run(&name, &mut command, LIMIT)?.ok_or_else(|| no_answer(&name, LIMIT))?;
    if code != 0 {
        return Err(source::failure(&name, code, &err));
    }
    Ok(out)
}

/// Stops the background session `id` (SUB-14).
fn stop(dir: &Path, id: &str) -> Result<(), String> {
    call(dir, &["stop", id]).map(drop)
}

/// The background sessions `claude agents` lists, called from `dir`; its line when they cannot be read (SUB-9).
pub fn agents(dir: &Path) -> Result<Vec<Agent>, String> {
    let out = call(dir, &["agents", "--json", "--all"])?;
    let list = serde_json::from_str::<Value>(out.trim())
        .ok()
        .filter(Value::is_array)
        .ok_or_else(|| "claude agents --json --all: not JSON".to_string())?;
    Ok(array(&list)
        .iter()
        .filter(|a| a["kind"] == "background")
        .filter_map(|a| {
            Some(Agent {
                id: string(&a["id"])?,
                session: string(&a["sessionId"])?,
                // one Claude Code has not named is still found by its session
                name: string(&a["name"]).unwrap_or_default(),
                cwd: real(Path::new(a["cwd"].as_str()?)),
                started: a["startedAt"].as_u64().unwrap_or_default(),
                running: a["pid"].is_number(),
            })
        })
        .collect())
}

/// How long the reads of the screen keep a list (SUB-9).
const KEPT: i64 = 10;

/// The list of [`agents`], run again only once `ended`, the sessions that ended, changed or [`KEPT`] seconds passed;
/// `None` when it cannot be read (SUB-9).
pub fn recent(dir: &Path, ended: &str) -> Option<Vec<Agent>> {
    static LAST: Mutex<Memo<Option<Vec<Agent>>>> = Mutex::new(Memo::new());
    let slot = chrono::Utc::now().timestamp() / KEPT;
    LAST.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(format!("{slot} {} {ended}", dir.display()), || {
            agents(dir).ok()
        })
}

/// The session of `list` asleep in the directory `cwd` for the issue `name`: the one `locked` names, else the newest
/// of its name (SUB-12).
pub fn asleep<'a>(
    list: &'a [Agent],
    name: &str,
    cwd: &Path,
    locked: Option<&str>,
) -> Option<&'a Agent> {
    let cwd = real(cwd);
    let of_the_lock = |a: &Agent| Some(a.session.as_str()) == locked;
    list.iter()
        .filter(|a| !a.running && a.cwd == cwd && (a.name == name || of_the_lock(a)))
        .max_by_key(|a| (of_the_lock(a), a.started))
}

/// Whether a session of `list` named `name` runs in the directory `cwd` (SUB-13).
pub fn runs(list: &[Agent], name: &str, cwd: &Path) -> bool {
    let cwd = real(cwd);
    list.iter()
        .any(|a| a.running && a.name == name && a.cwd == cwd)
}

/// Whether the session `id` of `list` is asleep in the directory `cwd` (SUB-4).
pub fn sleeps(list: &[Agent], id: &str, cwd: &Path) -> bool {
    let cwd = real(cwd);
    list.iter()
        .any(|a| !a.running && a.session == id && a.cwd == cwd)
}

/// The session of `list` to attach to in the directory `cwd`: the one `locked` names, else the newest running, else
/// the newest asleep (SUB-11).
fn attached<'a>(list: &'a [Agent], cwd: &Path, locked: Option<&str>) -> Option<&'a Agent> {
    let cwd = real(cwd);
    list.iter()
        .filter(|a| a.cwd == cwd)
        .max_by_key(|a| (Some(a.session.as_str()) == locked, a.running, a.started))
}

/// The command that attaches to the session of [`attached`] in the worktree `path`; why there is none (SUB-11).
pub fn attach(path: &Path, locked: Option<&str>) -> Result<Vec<String>, String> {
    // not from the worktree itself, whose directory may be gone
    let list = agents(Path::new("."))?;
    let agent = attached(&list, path, locked)
        .ok_or_else(|| format!("no background session in {}", path.display()))?;
    Ok(attach_to(&agent.id))
}

/// The command that attaches to the session `id`.
pub fn attach_to(id: &str) -> Vec<String> {
    let program = claude().to_string_lossy().into_owned();
    vec![program, "attach".to_string(), id.to_string()]
}

impl Sessions for Background {
    fn available(&self, _: &str) -> Result<(), String> {
        Ok(())
    }

    fn running(&self, dir: &Path, cwd: &Path, name: &str, _: &str) -> Result<bool, String> {
        Ok(runs(&agents(dir)?, name, cwd))
    }

    fn busy(&self, name: &str, _: &str) -> String {
        format!("a session {name} is already running")
    }

    fn open(&self, dir: &Path, cwd: &str, name: &str, message: &str) -> Result<(), String> {
        let call = "claude --bg";
        let mut command = Command::new(claude());
        command.args(["--bg", "--name", name]).current_dir(cwd);
        let main = source::main_worktree(dir).map(|(main, _)| real(&main));
        // Claude Code would otherwise move the session of the main worktree to a worktree of its own (SUB-8)
        if main.is_ok_and(|main| main == real(Path::new(cwd))) {
            command.args(["--settings", r#"{"worktree":{"bgIsolation":"none"}}"#]);
        }
        command.arg(message);
        let (_, err, code) = bounded::run_leaving(call, &mut command, START_LIMIT)?
            .ok_or_else(|| no_answer(call, START_LIMIT))?;
        if code != 0 {
            return Err(source::failure(call, code, &err));
        }
        Ok(())
    }

    fn end(
        &self,
        dir: &Path,
        cwd: &Path,
        stem: &str,
        session: Option<&Session>,
    ) -> Result<(Vec<String>, bool), String> {
        let Ok(list) = agents(dir) else {
            return Ok((Vec::new(), false));
        };
        let cwd = real(cwd);
        let names = [
            stem.to_string(),
            format!("review-{stem}"),
            format!("merge-{stem}"),
        ];
        let locked = |a: &Agent| session.is_some_and(|s| s.id == a.session);
        let mut stopped = Vec::new();
        let mut signalled = false;
        for a in list
            .iter()
            .filter(|a| a.running && a.cwd == cwd)
            .filter(|a| names.contains(&a.name) || locked(a))
        {
            stop(dir, &a.id).map_err(|e| failed(&stopped, e))?;
            stopped.push(format!("stopped session {}", a.name));
            signalled |= locked(a);
        }
        Ok((stopped, signalled))
    }

    fn tabs(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: SUB-11 (internal: `Enter` is a key of a screen that needs a real terminal)
    #[test]
    fn the_session_of_the_lock_then_the_newest_running_then_the_newest_asleep_is_attached() {
        let agent = |id: &str, cwd: &str, running, started| Agent {
            id: id.to_string(),
            session: format!("session-{id}"),
            name: "a".to_string(),
            cwd: PathBuf::from(cwd),
            running,
            started,
        };
        let mut list = vec![
            agent("elsewhere", "/other", true, 9),
            agent("old", "/nowhere", false, 1),
            agent("new", "/nowhere", false, 2),
        ];
        let id = |list: &[Agent], locked| {
            attached(list, Path::new("/nowhere"), locked).map(|a| a.id.clone())
        };
        assert_eq!(id(&list, None).as_deref(), Some("new"));
        assert_eq!(id(&list, Some("session-old")).as_deref(), Some("old"));
        list.push(agent("runs", "/nowhere", true, 0));
        assert_eq!(id(&list, None).as_deref(), Some("runs"));
        assert_eq!(id(&list, Some("session-old")).as_deref(), Some("old"));
        assert_eq!(id(&list[..1], None), None);
    }
}
