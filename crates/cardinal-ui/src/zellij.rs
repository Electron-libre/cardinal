//! The calls of `cardinal-ui` to `zellij` (SUZ): each addressed to the session the UI runs in by the name zellij
//! records for it now, so a session renamed since the pane opened still answers (SUZ-1, SUZ-3), and each bounded to
//! 5 seconds by `bounded` (SUZ-4), so no zellij that hangs blocks the UI (SUZ-2).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// How long a `zellij` call may run (SUZ-4).
const LIMIT: Duration = Duration::from_secs(5);

/// The output of `zellij args` in `dir`, as `source::run` gives it: stdout, stderr and exit code; the error line of
/// STU-6 when it cannot run, that of SUZ-4 when it does not answer within [`LIMIT`].
pub fn run(name: &str, args: &[&str], dir: &Path) -> Result<(String, String, i32), String> {
    let mut command = Command::new(crate::source::zellij());
    if let Some(name) = current_name() {
        command.env("ZELLIJ_SESSION_NAME", name);
    }
    command.args(args).current_dir(dir);
    crate::bounded::run(name, &mut command, LIMIT)?.ok_or_else(|| {
        format!(
            "{name}: no answer after {} s (zellij session renamed?)",
            LIMIT.as_secs()
        )
    })
}

/// The name zellij records now for the session of the server the UI descends from, read at each call so a rename
/// while the UI runs is followed; `None` when it cannot be found: the call keeps the environment's (SUZ-3).
fn current_name() -> Option<String> {
    static SOCKET: OnceLock<Option<PathBuf>> = OnceLock::new();
    // the last name read, for a read that meets the file while zellij rewrites it
    static LAST: Mutex<Option<String>> = Mutex::new(None);
    let socket = SOCKET.get_or_init(|| server_socket(std::os::unix::process::parent_id()));
    let mut last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(name) = recorded_name(socket.as_deref()?, &cardinal_state::cache::base()?) {
        *last = Some(name);
    }
    last.clone()
}

/// The socket of the nearest process among `pid` and its ancestors run as `zellij --server <socket>`, read from
/// `/proc`.
fn server_socket(mut pid: u32) -> Option<PathBuf> {
    while pid > 1 {
        let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
        let args: Vec<&[u8]> = cmdline.split(|b| *b == 0).collect();
        let server = args.windows(3).find(|w| {
            Path::new(OsStr::from_bytes(w[0])).file_name() == Some(OsStr::new("zellij"))
                && w[1] == b"--server"
                && !w[2].is_empty()
        });
        if let Some(w) = server {
            return Some(PathBuf::from(OsStr::from_bytes(w[2])));
        }
        pid = parent(pid)?;
    }
    None
}

/// The parent of `pid`: the field after the state in `/proc/<pid>/stat`, read after the `)` that ends the command.
fn parent(pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

/// The `name` of `<cache>/zellij/<socket directory>/session_info/<socket id>/session-metadata.kdl`.
fn recorded_name(socket: &Path, cache: &Path) -> Option<String> {
    let id = socket.file_name()?;
    let contract = socket.parent()?.file_name()?;
    let file = cache
        .join("zellij")
        .join(contract)
        .join("session_info")
        .join(id)
        .join("session-metadata.kdl");
    let text = std::fs::read_to_string(file).ok()?;
    // the top-level node only: the tabs and panes nested under it have their own `name`
    text.lines()
        .find_map(|l| kdl_string(l.strip_prefix("name ")?))
}

/// The value of the KDL string `"<text>"`, its `\\` and `\"` escapes read; `None` with any other escape, so the call
/// keeps the environment's name rather than address a name misread.
fn kdl_string(quoted: &str) -> Option<String> {
    let inner = quoted.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut value = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        value.push(match c {
            '\\' => chars.next().filter(|e| matches!(e, '\\' | '"'))?,
            c => c,
        });
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: SUZ-3 (internal: a rename while the binary runs would need a UI that keeps running under the test)
    #[test]
    fn the_name_is_read_again_at_each_call() {
        let cache = tempfile::tempdir().unwrap();
        let socket = Path::new("/run/zellij/contract_version_1/abc123");
        let info = cache
            .path()
            .join("zellij/contract_version_1/session_info/abc123");
        std::fs::create_dir_all(&info).unwrap();
        let file = info.join("session-metadata.kdl");
        assert_eq!(recorded_name(socket, cache.path()), None);
        std::fs::write(
            &file,
            "name \"b\"\ntabs {\n    tab {\n        name \"t\"\n    }\n}\n",
        )
        .unwrap();
        assert_eq!(recorded_name(socket, cache.path()).as_deref(), Some("b"));
        std::fs::write(&file, "name \"c \\\"q\\\"\"\n").unwrap();
        assert_eq!(
            recorded_name(socket, cache.path()).as_deref(),
            Some("c \"q\"")
        );
        std::fs::write(&file, "name \"d\\ne\"\n").unwrap();
        assert_eq!(recorded_name(socket, cache.path()), None);
    }
}
