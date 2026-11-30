//! The scratch directory of a session (spec `specs/session-scratch.md`): `start` exports as `TMPDIR` the scratchpad
//! Claude Code names in the hook input (`scratchpad_dir`), else a directory `<tmp>/claude-scratch-<session_id>/` it
//! creates, to the `Bash` commands of the session through the env file of Claude Code (`CLAUDE_ENV_FILE`), so
//! `mktemp`, `tempfile` and `tmpdir()` write in it; `end` removes it. `start` also sweeps the directories, and the
//! scratchpads it marked, of the sessions killed before their `SessionEnd`. A file `cardinal-keep` in a directory
//! keeps it. The hooks never block a session: any failure leaves things as they are, prints nothing, exits 0.
//!
//! Usage: hooks `cardinal run session-scratch start` (`SessionStart`), `end` (`SessionEnd`).

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use cardinal_state::alive;

/// The name of a scratch directory before its session id.
const PREFIX: &str = "claude-scratch-";

/// The file that keeps a scratch directory after its session (SCR-5).
const KEEP: &str = "cardinal-keep";

/// The file of a scratch directory that records the process of its session (SCR-7).
const OWNER: &str = ".cardinal-session";

/// How long a directory of a dead session stays unchanged before the sweep removes it (SCR-3).
const STALE: Duration = Duration::from_hours(24);

pub(super) fn main(args: &[String]) -> u8 {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).ok();
    let Ok(event) = serde_json::from_str::<serde_json::Value>(&input) else {
        return 0;
    };
    let Some(session) = session_id(&event) else {
        return 0;
    };
    let pad = event["scratchpad_dir"].as_str().map(PathBuf::from);
    let root = temp_root();
    // an empty `TMPDIR` gives a relative path: the directory of the hook, not a temporary one (SCR-6)
    let own = root
        .is_absolute()
        .then(|| root.join(format!("{PREFIX}{session}")));
    match (args.first().map(String::as_str), pad) {
        (Some("start"), Some(pad)) => start_pad(&pad, own.is_some().then_some(root.as_path())),
        (Some("start"), None) => {
            if let Some(own) = own {
                start(&root, &own);
            }
        }
        (Some("end"), pad) => {
            if let Some(own) = own {
                end(&own);
            }
            if let Some(pad) = pad.filter(|p| private(p) && p.join(OWNER).is_file()) {
                end(&pad);
            }
        }
        _ => {}
    }
    0
}

/// The `session_id` of the hook event, when it is safe as a file name (SCR-4).
fn session_id(event: &serde_json::Value) -> Option<String> {
    let id = event["session_id"].as_str()?;
    let safe = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    safe.then(|| id.to_string())
}

/// The temporary directory of the hook's environment, or its parent when it is itself a scratch directory (SCR-6).
fn temp_root() -> PathBuf {
    let tmp = std::env::temp_dir();
    let nested = tmp
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with(PREFIX));
    match tmp.parent() {
        Some(parent) if nested => parent.to_path_buf(),
        _ => tmp,
    }
}

/// Whether `dir` is an absolute directory (not a link) readable by its owner only (SCR-4, SCR-11).
fn private(dir: &Path) -> bool {
    dir.is_absolute()
        && fs::symlink_metadata(dir)
            .is_ok_and(|m| m.is_dir() && m.permissions().mode() & 0o777 == 0o700)
}

/// The env file and the process of the session, both required to export a directory (SCR-4).
fn session_env() -> Option<(std::ffi::OsString, String)> {
    let env_file = std::env::var_os("CLAUDE_ENV_FILE")?;
    // with no process recorded, the sweep could not tell the session alive (SCR-4)
    let pid = std::env::var("CLAUDE_PID").ok().filter(|p| !p.is_empty())?;
    Some((env_file, pid))
}

/// Records the process in `dir` (SCR-7) and exports `dir` as `TMPDIR`; false when `dir` is not the user's private
/// directory or the record cannot be written, nothing exported then.
fn export(dir: &Path, env_file: &std::ffi::OsStr, pid: &str) -> bool {
    // a link, or a directory others may read or that is not the user's (the record cannot be written), is not exported
    if !private(dir) || fs::write(dir.join(OWNER), format!("{pid}\n")).is_err() {
        return false;
    }
    let quoted = dir.to_string_lossy().replace('\'', r"'\''");
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(env_file)
        .and_then(|mut f| writeln!(f, "export TMPDIR='{quoted}'"))
        .is_ok()
}

fn start(root: &Path, dir: &Path) {
    let Some((env_file, pid)) = session_env() else {
        return;
    };
    fs::DirBuilder::new().mode(0o700).create(dir).ok();
    if export(dir, &env_file, &pid) {
        sweep(root, dir);
    }
}

/// Exports the scratchpad Claude Code named (SCR-11), then sweeps the marked scratchpads of dead sessions and, when
/// the hook has an absolute temporary directory, the scratch directories of SCR-1 (SCR-3).
fn start_pad(pad: &Path, root: Option<&Path>) {
    let Some((env_file, pid)) = session_env() else {
        return;
    };
    if !export(pad, &env_file, &pid) {
        return;
    }
    if let Some(pads) = pad.ancestors().nth(3) {
        sweep_pads(pads, pad);
    }
    if let Some(root) = root {
        sweep(root, pad);
    }
}

fn end(dir: &Path) {
    if dir.is_dir() && !dir.join(KEEP).exists() {
        fs::remove_dir_all(dir).ok();
    }
}

/// Removes each `<root>/<project>/<id>/scratchpad` but `own` that Cardinal marked (`.cardinal-session`) and whose
/// session is dead and unchanged for a day, unless it is kept; its parent stays, Claude Code's (SCR-3).
fn sweep_pads(root: &Path, own: &Path) {
    let Ok(projects) = fs::read_dir(root) else {
        return;
    };
    for project in projects.flatten() {
        let Ok(sessions) = fs::read_dir(project.path()) else {
            continue;
        };
        for session in sessions.flatten() {
            let pad = session.path().join("scratchpad");
            let marked = pad != own
                && fs::symlink_metadata(&pad).is_ok_and(|m| m.is_dir())
                && pad.join(OWNER).is_file();
            if marked {
                remove_if_stale(&pad);
            }
        }
    }
}

/// Removes `dir` when it is not kept, its recorded process no longer runs and nothing in it changed for a day (SCR-3).
fn remove_if_stale(dir: &Path) {
    let Some(cutoff) = SystemTime::now().checked_sub(STALE) else {
        return;
    };
    if dir.join(KEEP).exists() {
        return;
    }
    let pid = fs::read_to_string(dir.join(OWNER)).unwrap_or_default();
    if alive(pid.trim()) || changed_since(dir, cutoff) {
        return;
    }
    fs::remove_dir_all(dir).ok();
}

/// Removes each scratch directory of `root` but `own` whose session is dead and that nothing changed in for a day,
/// unless it is kept (SCR-3).
fn sweep(root: &Path, own: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let scratch = entry.file_name().to_string_lossy().starts_with(PREFIX)
            && entry.file_type().is_ok_and(|t| t.is_dir())
            && dir != own;
        if scratch {
            remove_if_stale(&dir);
        }
    }
}

/// Whether `path`, or anything under it, changed after `cutoff`; true when one cannot be read, so it is kept.
fn changed_since(path: &Path, cutoff: SystemTime) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return true;
    };
    if meta.modified().map_or(true, |m| m > cutoff) {
        return true;
    }
    if !meta.is_dir() {
        return false;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return true;
    };
    entries
        .into_iter()
        .any(|e| e.map_or(true, |e| changed_since(&e.path(), cutoff)))
}
