//! A command run under a time limit: killed, with the processes it started, once it has not answered within that
//! limit, so a program that hangs (a `zellij` whose session was renamed, SUZ-4, a `gh` that waits for the host,
//! SUQ-8) never blocks the UI.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The output of `command`, named `name` in an error line: stdout, stderr and exit code, `None` when it has not
/// answered within `limit`; the error line of STU-6 when it cannot run.
pub fn run(
    name: &str,
    command: &mut Command,
    limit: Duration,
) -> Result<Option<(String, String, i32)>, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // a group of its own, so the kill reaches the processes it started
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{name}: cannot run {program}: {e}"))?;
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let deadline = Instant::now() + limit;
    let pid = child.id();
    let answered = loop {
        match ended(pid) {
            Some(true) => break true,
            Some(false) => {}
            // no `/proc`: reaped here, its group no longer safe to kill
            None => match child.try_wait() {
                Ok(Some(status)) => return Ok(Some(output(status, out, err))),
                Ok(None) => {}
                Err(e) => {
                    let _ = child.kill();
                    return Err(format!("{name}: cannot wait for {program}: {e}"));
                }
            },
        }
        if Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    // before the reap, while the exited child still holds the number of its group: a process the call left behind
    // would hold its pipes open, and the reads below with them
    kill_group(pid);
    match child.wait() {
        Ok(status) if answered => Ok(Some(output(status, out, err))),
        Ok(_) => Ok(None),
        Err(e) => Err(format!("{name}: cannot wait for {program}: {e}")),
    }
}

/// The output of `command` as [`run`] gives it, the processes it leaves behind going on: only the command itself is
/// killed at `limit`, and an output one of them still holds is read as far as it goes (SUB-10).
pub fn run_leaving(
    name: &str,
    command: &mut Command,
    limit: Duration,
) -> Result<Option<(String, String, i32)>, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // out of the group of the screen, whose signals would reach what it leaves behind
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{name}: cannot run {program}: {e}"))?;
    let out = collect(child.stdout.take());
    let err = collect(child.stderr.take());
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let code = status.code().unwrap_or(-1);
                return Ok(Some((out.text(), err.text(), code)));
            }
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(None);
            }
            Err(e) => {
                let _ = child.kill();
                return Err(format!("{name}: cannot wait for {program}: {e}"));
            }
        }
    }
}

/// How long the end of an output is waited for once its command exited, when a process it left behind may hold it.
const REST: Duration = Duration::from_millis(200);

/// A pipe read by a thread of its own into a buffer that can be taken before the pipe ends.
struct Collected {
    bytes: Arc<Mutex<Vec<u8>>>,
    thread: std::thread::JoinHandle<()>,
}

impl Collected {
    /// The text read so far, its end waited for at most [`REST`].
    fn text(&self) -> String {
        let deadline = Instant::now() + REST;
        while !self.thread.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        let bytes = self
            .bytes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Reads `pipe` in a thread of its own, its bytes kept as they come.
fn collect(pipe: Option<impl Read + Send + 'static>) -> Collected {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&bytes);
    let thread = std::thread::spawn(move || {
        let Some(mut pipe) = pipe else { return };
        let mut chunk = [0; 4096];
        while let Ok(n @ 1..) = pipe.read(&mut chunk) {
            kept.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .extend_from_slice(&chunk[..n]);
        }
    });
    Collected { bytes, thread }
}

/// The stdout, stderr and exit code of a call that exited with `status`.
fn output(
    status: std::process::ExitStatus,
    out: std::thread::JoinHandle<String>,
    err: std::thread::JoinHandle<String>,
) -> (String, String, i32) {
    (
        out.join().unwrap_or_default(),
        err.join().unwrap_or_default(),
        status.code().unwrap_or(-1),
    )
}

/// Whether the child `pid` exited, not reaped yet (a zombie), read from `/proc`; `None` without it.
fn ended(pid: u32) -> Option<bool> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    Some(stat.rsplit_once(')')?.1.trim_start().starts_with('Z'))
}

/// Sends `SIGKILL` to the process group `group`, the one of a call; a group already empty is no failure.
fn kill_group(group: u32) {
    let _ = Command::new("kill")
        .args(["-s", "KILL", "--", &format!("-{group}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Reads `pipe` to its end in a thread of its own, so a child that fills it never blocks.
fn drain(pipe: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}
