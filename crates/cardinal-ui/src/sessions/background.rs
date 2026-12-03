//! The sessions of the UI as background sessions of Claude Code (SUB, ADR 0039): started with `claude --bg`, found in
//! `claude agents --json --all` by their name and their directory, each call bounded in time (SUB-10).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use super::Sessions;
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

/// The background sessions `claude agents` lists, called from `dir`; its line when they cannot be read (SUB-9).
fn agents(dir: &Path) -> Result<Vec<Agent>, String> {
    let name = "claude agents --json --all";
    let mut command = Command::new(claude());
    command.args(["agents", "--json", "--all"]).current_dir(dir);
    let (out, err, code) =
        bounded::run(name, &mut command, LIMIT)?.ok_or_else(|| no_answer(name, LIMIT))?;
    if code != 0 {
        return Err(source::failure(name, code, &err));
    }
    let list = serde_json::from_str::<Value>(out.trim())
        .ok()
        .filter(Value::is_array)
        .ok_or_else(|| format!("{name}: not JSON"))?;
    Ok(array(&list)
        .iter()
        .filter(|a| a["kind"] == "background")
        .filter_map(|a| {
            Some(Agent {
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

    fn end(&self, _: &Path, _: &str, _: Option<&Session>) -> Result<(Vec<String>, bool), String> {
        Ok((Vec::new(), false))
    }

    fn tabs(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }
}
