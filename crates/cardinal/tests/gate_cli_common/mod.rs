//! The helpers of the tests of the native review gate (`gate_cli`, `gate_cli_check`, `gate_cli_removal`): the fakes
//! its `pre-commit` runs, the hook of the user it chains, and `check`.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common::{gated, get, output, script, Home, Run};
use tempfile::{tempdir, TempDir};

pub const GATE: &str = "native review gate";
pub const MOVED: &str = "pre-commit -> pre-commit.user";
pub const SKIPPED: &str = "review gate skipped";

/// `gated`, synced.
pub fn synced(home: &Home) -> (TempDir, TempDir) {
    let (source, root) = gated(home);
    home.ok(root.path(), &["sync"]);
    (source, root)
}

pub fn pre_commit(root: &TempDir) -> PathBuf {
    root.path().join(".git/hooks/pre-commit")
}

/// A directory holding only a fake `program` that records its arguments in `calls`, then runs `body`.
pub fn fake(program: &str, body: &str) -> TempDir {
    let bin = tempdir().unwrap();
    script(
        &bin.path().join(program),
        &format!("echo \"$@\" >> '{}/calls'\n{body}", bin.path().display()),
    );
    bin
}

/// A `cardinal` that knows `run` and whose `run` exits with `code`.
pub fn fake_cardinal(code: i32) -> TempDir {
    fake_launcher("cardinal", code)
}

/// A launcher `name` that knows `run` and whose `run` exits with `code`.
pub fn fake_launcher(name: &str, code: i32) -> TempDir {
    fake(name, &format!("[ \"$1\" = help ] && exit 0\nexit {code}\n"))
}

/// What the fake of `bin` was called with, one line per call; empty when it never ran.
pub fn calls(bin: &TempDir) -> String {
    get(bin.path(), "calls").unwrap_or_default()
}

/// Run the installed hook in `root`, as git does, with `path` as the whole `PATH` of its shell.
pub fn run_hook(home: &Home, root: &TempDir, path: &Path, args: &[&str]) -> Run {
    let mut cmd = Command::new("/bin/sh");
    cmd.arg(".git/hooks/pre-commit")
        .args(args)
        .current_dir(root.path())
        .env("PATH", path);
    home.isolated(&mut cmd);
    output(cmd, "")
}

/// A `pre-commit` of the user that records its arguments in `ran` and exits with `code`.
pub fn user_hook(root: &TempDir, code: i32) {
    script(
        &pre_commit(root),
        &format!("echo \"user $@\" >> ran\nexit {code}\n"),
    );
}

/// The review hook script of the revisions before the tools moved into `harness`.
pub const LEGACY_HOOK: &str = ".claude/hooks/require_code_review.rs";

/// `cardinal check` on `root`, with the `CI` environment variable set when `ci`.
pub fn check(home: &Home, root: &TempDir, ci: bool) -> Run {
    let env: &[(&str, &str)] = if ci { &[("CI", "true")] } else { &[] };
    home.harness_env(root.path(), &["check"], env)
}

/// Assert `check` exits 0 with no problem when `problems` is empty, else exits 1 printing exactly `problems`.
pub fn assert_problems(run: &Run, problems: &[&str]) {
    let code = i32::from(!problems.is_empty());
    assert_eq!(run.code, Some(code), "{run:?}");
    assert_eq!(run.lines(), problems, "{run:?}");
}
