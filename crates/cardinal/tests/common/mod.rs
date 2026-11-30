//! Helpers of the integration tests, offline.
//!
//! `Home` runs the `harness` binary on temp dirs in a temp home: the cache, the user settings, the git configuration
//! and the `PATH` (a failing `curl` and `cargo`, a `cardinal` that knows every subcommand, and a few programs of the
//! system) live there, so the prefetch of the tools binary (BIN-13), the retention warning (SYN-28),
//! the hooks `check` judges (BIN-15) and git never reach outside it.
//!
//! `tool_command` runs `cardinal tool <name>`, and `git`, `git_at`, `git_with` and `git_command` run git on a fixture
//! repository, with a test identity and no signing. Both drop the variables a git hook exports (`GIT_DIR`, the
//! configuration given by `-c` or `GIT_CONFIG_*`, the author and committer), so a test run from a git hook never
//! touches the real repository nor stamps its fixtures with the hook's identity; they keep the caller's home and its
//! global and system git configuration files. `tool_command_without_user_files` also hides the user-level files of
//! Claude Code.
//!
//! `LoggingCargo` is a passing `cargo` that logs its directory and arguments, for the hooks that fall back to cargo.
//!
//! The fakes are shell scripts: these tests run on Unix.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tempfile::{tempdir, TempDir};

/// The configuration and the lock of a project.
pub const CONFIG: &str = ".claude/cardinal.toml";
pub const LOCK: &str = ".claude/cardinal.lock";
/// The file of a source that declares its format, and the format the fixtures declare: the one this `cardinal` reads,
/// with the names above.
pub const SOURCE_FORMAT: &str = "cardinal-format";
pub const FORMAT: &str = "11\n";

/// A new empty source of the format `FORMAT`.
pub fn source() -> TempDir {
    let source = tempdir().unwrap();
    put(source.path(), SOURCE_FORMAT, FORMAT);
    source
}

/// The programs of the system the binary and the fakes run.
const SYSTEM: [&str; 6] = ["git", "cat", "cp", "mkdir", "chmod", "pwd"];

/// The root of this repository, the source the tests of the shared content read.
pub fn repo_root() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

pub fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

pub fn get(dir: &Path, rel: &str) -> Option<String> {
    fs::read_to_string(dir.join(rel)).ok()
}

/// What one run of the binary gave.
#[derive(Debug)]
pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// The lines of stdout, in order.
    pub fn lines(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }

    /// The first word of the outcome printed for `path` (`added`, `conflict`…), if any.
    pub fn outcome(&self, path: &str) -> Option<&str> {
        let suffix = format!(": {path}");
        self.stdout
            .lines()
            .find_map(|line| line.strip_suffix(&suffix))
            .map(|outcome| outcome.split(' ').next().unwrap())
    }
}

/// The home the binary runs in: its cache, its user settings (a year of retention) and its `PATH`.
pub struct Home {
    dir: TempDir,
}

impl Home {
    pub fn new() -> Self {
        let dir = tempdir().unwrap();
        put(
            dir.path(),
            "config/settings.json",
            r#"{"cleanupPeriodDays": 365}"#,
        );
        // the binary sees only these programs of the system, and the fakes of `bin`: a program a test removes from
        // `bin` is missing, whatever the caller has installed
        let sys = dir.path().join("sys");
        fs::create_dir_all(&sys).unwrap();
        let caller = std::env::var_os("PATH").unwrap_or_default();
        for program in SYSTEM {
            let found = std::env::split_paths(&caller)
                .map(|d| d.join(program))
                .find(|p| p.is_file())
                .unwrap_or_else(|| panic!("{program} is not on the PATH"));
            #[cfg(unix)]
            std::os::unix::fs::symlink(found, sys.join(program)).unwrap();
        }
        let home = Self { dir };
        // no network: `curl` fails as on a missing asset, and the prefetch of a git source would build the tools
        // binary with `cargo install`: it fails at once here; the `cardinal` on the path knows every subcommand, so
        // `check` refuses no hook whatever is installed (BIN-15)
        home.program("curl", "exit 22\n");
        home.program("cargo", "exit 1\n");
        home.program("cardinal", "exit 0\n");
        home
    }

    /// The temp home itself.
    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// The cache of the binary (`XDG_CACHE_HOME`).
    pub fn cache(&self) -> PathBuf {
        self.dir.path().join("cache")
    }

    /// Put an `sh` script running `body` as `program`, first on the `PATH` of the binary.
    pub fn program(&self, program: &str, body: &str) {
        script(&self.dir.path().join("bin").join(program), body);
    }

    /// The `PATH` of the binary: the fakes of `bin`, then the programs of `SYSTEM`.
    pub fn path_var(&self) -> std::ffi::OsString {
        std::env::join_paths([self.dir.path().join("bin"), self.dir.path().join("sys")]).unwrap()
    }

    /// The binary, with this home: its cache, its user settings, its `PATH`, outside CI and any session.
    pub fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cardinal"));
        cmd.env("PATH", self.path_var())
            .env("XDG_CACHE_HOME", self.cache())
            .env("CLAUDE_CONFIG_DIR", self.dir.path().join("config"))
            .env_remove("CI")
            .env_remove("CLAUDE_PROJECT_DIR");
        self.isolated(&mut cmd);
        cmd
    }

    /// `harness <args> --root <root>`.
    pub fn harness(&self, root: &Path, args: &[&str]) -> Run {
        self.harness_env(root, args, &[])
    }

    /// `harness <args> --root <root>` with the environment variables `env` set.
    pub fn harness_env(&self, root: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
        let mut cmd = self.command();
        cmd.args(args)
            .arg("--root")
            .arg(root)
            .envs(env.iter().copied());
        output(cmd, "")
    }

    /// `git <args>` in `dir` with a test identity, which must succeed; its trimmed stdout. Unlike the free `git`, it
    /// runs in this home, with no git configuration of the caller.
    pub fn git(&self, dir: &Path, args: &[&str]) -> String {
        let mut cmd = Command::new("git");
        cmd.args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(dir);
        let out = self.isolated(&mut cmd).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// `cmd` with this home and no git configuration nor repository of the caller: a test run from a git hook or
    /// with a global `core.hooksPath` or `tag.gpgSign` neither touches the real repository nor fails.
    pub fn isolated<'a>(&self, cmd: &'a mut Command) -> &'a mut Command {
        cmd.env("HOME", self.dir.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.dir.path().join("gitconfig"));
        without_caller_repository(cmd)
    }

    /// `harness <args>`, which must exit 0.
    pub fn ok(&self, root: &Path, args: &[&str]) -> Run {
        let run = self.harness(root, args);
        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        run
    }
}

/// The variables a caller's git hook or wrapper sets, which would point git at the caller's repository or give the
/// fixture commits the caller's identity and dates.
const CALLER_GIT_VARS: [&str; 15] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_COMMON_DIR",
    "GIT_CONFIG",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_PARAMETERS",
    "GIT_PREFIX",
    "GIT_AUTHOR_NAME",
    "GIT_AUTHOR_EMAIL",
    "GIT_AUTHOR_DATE",
    "GIT_COMMITTER_NAME",
    "GIT_COMMITTER_EMAIL",
    "GIT_COMMITTER_DATE",
];

/// `cmd` without the variables of `CALLER_GIT_VARS`.
fn without_caller_repository(cmd: &mut Command) -> &mut Command {
    for var in CALLER_GIT_VARS {
        cmd.env_remove(var);
    }
    cmd
}

/// `git <args>` in `dir` with a test identity and no commit or tag signing, the variables of `CALLER_GIT_VARS`
/// removed; not run.
pub fn git_command(dir: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    cmd.args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .current_dir(dir);
    without_caller_repository(&mut cmd);
    cmd
}

/// `git <args>` of `git_command` with the environment `env`, which must succeed; its stdout, lossily decoded, without
/// the trailing whitespace (a leading space of `status --short` is kept).
pub fn git_with(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> String {
    let out = git_command(dir, args)
        .envs(env.iter().copied())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} failed in {}: {}{}",
        dir.display(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

/// `git <args>` in `dir`, which must succeed; its stdout without the trailing whitespace.
pub fn git(dir: &Path, args: &[&str]) -> String {
    git_with(dir, args, &[])
}

/// `git <args>` in `dir` authored and committed at `date`, which must succeed; its stdout without the trailing
/// whitespace.
pub fn git_at(dir: &Path, date: &str, args: &[&str]) -> String {
    git_with(
        dir,
        args,
        &[("GIT_AUTHOR_DATE", date), ("GIT_COMMITTER_DATE", date)],
    )
}

/// `cardinal tool <name>` for the script path the checks were written against (`next_issue.rs` is `next-issue`),
/// without the caller's repository variables.
pub fn tool_command(script: impl AsRef<Path>) -> Command {
    let stem = script
        .as_ref()
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .replace('_', "-");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cardinal"));
    cmd.arg("tool").arg(stem);
    without_caller_repository(&mut cmd);
    cmd
}

/// `tool_command` with no user-level file of the machine running the tests (`CLAUDE_CONFIG_DIR` points nowhere).
pub fn tool_command_without_user_files(script: impl AsRef<Path>) -> Command {
    let mut cmd = tool_command(script);
    cmd.env("CLAUDE_CONFIG_DIR", "/nonexistent-claude-config");
    cmd
}

/// Run `cmd` with `stdin`.
pub fn output(mut cmd: Command, stdin: &str) -> Run {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a tool that does not read its input closes the pipe first
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let out = child.wait_with_output().unwrap();
    Run {
        code: out.status.code(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

/// Write an executable `sh` script running `body`. A child process writes it, so that no write descriptor of this
/// process, which another test thread's fork could inherit, keeps it busy when it is executed (`ETXTBSY`).
pub fn script(path: &Path, body: &str) {
    let draft = path.with_extension("draft");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&draft, format!("#!/bin/sh\n{body}")).unwrap();
    let copied = Command::new("cp").arg(&draft).arg(path).status().unwrap();
    assert!(copied.success());
    fs::remove_file(draft).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// What a path of a tree holds.
#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    Dir,
    File(Vec<u8>, bool),
    Link(PathBuf),
}

/// Every directory, file (bytes and executable bit) and symlink under `dir`: two equal snapshots are an identical tree.
pub fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Node> {
    let mut nodes = BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(next) = todo.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            let rel = path.strip_prefix(dir).unwrap().to_path_buf();
            let kind = fs::symlink_metadata(&path).unwrap().file_type();
            let node = if kind.is_symlink() {
                Node::Link(fs::read_link(&path).unwrap())
            } else if kind.is_dir() {
                todo.push(path);
                Node::Dir
            } else {
                Node::File(fs::read(&path).unwrap(), executable(&path))
            };
            nodes.insert(rel, node);
        }
    }
    nodes
}

#[cfg(unix)]
pub fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o111 != 0
}

#[cfg(unix)]
pub fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(not(unix))]
pub fn executable(_path: &Path) -> bool {
    false
}

/// A source of `FORMAT` with `files/a.txt`, `files/sub/b.txt` and `seed/s.txt`, and a project initialised on it.
pub fn project(home: &Home) -> (TempDir, TempDir) {
    let source = source();
    put(source.path(), "files/a.txt", "a1");
    put(source.path(), "files/sub/b.txt", "b1");
    put(source.path(), "seed/s.txt", "seed1");
    let root = tempdir().unwrap();
    home.ok(root.path(), &["init", source.path().to_str().unwrap()]);
    (source, root)
}

/// The managed hook of the review gate.
pub const RECORD: &str = "cardinal run review-gate record";

/// The `hooks` table running `RECORD` after `Skill`.
pub fn record_hook() -> serde_json::Value {
    serde_json::json!({"PostToolUse": [{"matcher": "Skill", "hooks": [{"type": "command", "command": RECORD}]}]})
}

/// The project of `project`, made a git repository, whose source manages `RECORD` and seeds empty settings for it:
/// `sync` installs the review gate in it.
pub fn gated(home: &Home) -> (TempDir, TempDir) {
    let (source, root) = project(home);
    let fragment = serde_json::json!({"hooks": record_hook()});
    put(
        source.path(),
        "entries/.claude/settings.json",
        &fragment.to_string(),
    );
    put(source.path(), "seed/.claude/settings.json", "{}");
    home.git(root.path(), &["init", "--quiet", "-b", "main"]);
    (source, root)
}

/// A fake `cargo` in a directory of its own: each run appends its directory and arguments to its log and passes.
pub struct LoggingCargo {
    dir: TempDir,
}

impl LoggingCargo {
    pub fn new() -> Self {
        let dir = tempdir().unwrap();
        let cargo = dir.path().join("cargo");
        fs::write(
            &cargo,
            format!(
                "#!/bin/sh\necho \"$PWD $*\" >> '{}'\n",
                dir.path().join("cargo.log").display()
            ),
        )
        .unwrap();
        let ok = Command::new("chmod")
            .arg("+x")
            .arg(&cargo)
            .status()
            .unwrap()
            .success();
        assert!(ok);
        LoggingCargo { dir }
    }

    /// The `PATH` that runs this `cargo` first.
    pub fn path_var(&self) -> String {
        format!(
            "{}:{}",
            self.dir.path().display(),
            std::env::var("PATH").unwrap_or_default()
        )
    }

    /// The runs, one `<directory> <arguments>` line each.
    pub fn log(&self) -> String {
        fs::read_to_string(self.dir.path().join("cargo.log")).unwrap_or_default()
    }
}
