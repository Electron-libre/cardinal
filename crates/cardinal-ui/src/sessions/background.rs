//! The sessions of the UI as background sessions of Claude Code (SUB, ADR 0039): started with `claude --bg`, found in
//! `claude agents --json --all` by their name and their directory, each call bounded in time (SUB-10).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use super::{failed, Sessions};
use crate::bounded;
use crate::source::{self, array, string, Session};

/// How long `claude agents` may run (SUB-10).
const LIMIT: Duration = Duration::from_secs(5);

/// How long `claude --bg` may run (SUB-10).
const START_LIMIT: Duration = Duration::from_secs(30);

/// The background sessions of Claude Code.
pub struct Background;

/// A background session `claude agents` lists (SUB-9).
struct Agent {
    /// The id `attach` and `stop` take.
    id: String,
    /// The id of its session, the one the lock of its worktree names.
    session: String,
    name: String,
    cwd: PathBuf,
    /// Whether its process runs: it is asleep otherwise.
    running: bool,
}

/// The `claude` to run: `CARDINAL_UI_CLAUDE`, else `claude` on the `PATH` (SUB-8).
fn claude() -> PathBuf {
    std::env::var_os("CARDINAL_UI_CLAUDE").map_or_else(|| PathBuf::from("claude"), PathBuf::from)
}

/// `path` with its symlinks resolved, as it is when it cannot be (SUB-9).
fn real(path: &Path) -> PathBuf {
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
fn agents(dir: &Path) -> Result<Vec<Agent>, String> {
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
                name: string(&a["name"])?,
                cwd: real(Path::new(a["cwd"].as_str()?)),
                running: a["pid"].is_number(),
            })
        })
        .collect())
}

impl Sessions for Background {
    fn available(&self, _: &str) -> Result<(), String> {
        Ok(())
    }

    fn running(&self, dir: &Path, cwd: &Path, name: &str, _: &str) -> Result<bool, String> {
        let cwd = real(cwd);
        Ok(agents(dir)?
            .iter()
            .any(|a| a.running && a.name == name && a.cwd == cwd))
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
