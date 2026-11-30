//! A command run under a time limit: killed, with the processes it started, once it has not answered within that
//! limit, so a program that hangs (a `zellij` whose session was renamed, SUZ-4, a `gh` that waits for the host,
//! SUQ-8) never blocks the UI.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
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
