//! Behavior test for the pull request of a `merge pending` issue in the queue of `cardinal-ui --print` (SUQ-8),
//! against a throwaway repository, a fake `cardinal` and a fake `gh` (STU-3): no test reaches the host.

mod common;

use common::{line, ok, project, ui_env, Project, ROADMAP};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// An issue of `next-issue --json` claimed in the state `state` on the branch of its stem.
fn issue(stem: &str, state: &str) -> String {
    format!(
        r#"{{"stem":"{stem}","priority":"high","milestone":"One","depends_on":[],"state":"ready","taken":{{"by":"claim","state":"{state}","worktree":"WS","branch":"{stem}","session_alive":false}}}}"#
    )
}

/// The queue of `a`, `b` and `c` `merge pending`, and `d` claimed by a session at work.
fn queue() -> String {
    let issues = [
        issue("a", "merge pending"),
        issue("b", "merge pending"),
        issue("c", "merge pending"),
        issue("d", "working"),
    ];
    format!(
        r#"{{"version":1,"next":null,"issues":[{}]}}"#,
        issues.join(",")
    )
}

/// A fake `gh` that logs each call to `gh-calls` next to it and runs `body`.
fn gh(p: &Project, body: &str) -> PathBuf {
    let path = p.root.path().join("gh");
    let log = p.root.path().join("gh-calls");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n{body}\n",
        log.display()
    );
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// The row of the issue `stem` in `out`, its frame and padding cut.
fn row<'a>(out: &'a str, stem: &str) -> &'a str {
    line(out, &format!("  {stem}  ")).trim_matches(|c: char| c == '│' || c.is_whitespace())
}

/// The calls the fake `gh` logged.
fn calls(p: &Project) -> String {
    std::fs::read_to_string(p.root.path().join("gh-calls")).unwrap_or_default()
}

/// `cardinal-ui --print` with the fake `gh` `gh`, `None` for the default of the tests (a missing program).
fn print(p: &Project, gh: Option<&Path>) -> (Option<i32>, String, String) {
    let queue = queue();
    let cardinal = p.cardinal(&ok(&queue), &ok(ROADMAP));
    let envs: &[(&str, Option<&Path>)] = match gh {
        Some(gh) => &[("CARDINAL_UI_GH", Some(gh))],
        None => &[],
    };
    ui_env(&p.repo, &cardinal, envs, &["--print"])
}

const ANSWERS: &str = "case \"$*\" in
  'pr list --head a --state all --json number,state,url,statusCheckRollup,mergeable,headRefOid,baseRefName --limit 1') echo '[{\"number\":12,\"state\":\"OPEN\",\"url\":\"https://host/o/r/pull/12\",\"statusCheckRollup\":[{\"__typename\":\"CheckRun\",\"status\":\"IN_PROGRESS\",\"conclusion\":\"\"}]}]' ;;
  'pr list --head b --state all --json number,state,url,statusCheckRollup,mergeable,headRefOid,baseRefName --limit 1') echo '[{\"number\":13,\"state\":\"MERGED\",\"url\":\"https://host/o/r/pull/13\",\"statusCheckRollup\":[{\"__typename\":\"CheckRun\",\"status\":\"COMPLETED\",\"conclusion\":\"FAILURE\"}]}]' ;;
  'pr list --head c --state all --json number,state,url,statusCheckRollup,mergeable,headRefOid,baseRefName --limit 1') echo '[]' ;;
  *) echo \"bad call: $*\" >&2; exit 9 ;;
esac";

// spec: SUQ-H5
// spec: SUQ-8
// spec: SUQ-3
// spec: STU-3
#[test]
fn a_pending_merge_shows_its_pull_request_and_its_state() {
    let p = project();
    let gh = gh(&p, ANSWERS);
    let (code, out, err) = print(&p, Some(&gh));
    assert_eq!(code, Some(0), "{err}");
    assert!(
        row(&out, "a").ends_with("merge pending (a)  pr #12 open  pipeline pending"),
        "{out}"
    );
    assert!(
        row(&out, "b").ends_with("merge pending (b)  pr #13 merged"),
        "{out}"
    );
    assert!(row(&out, "c").ends_with("merge pending (c)"), "{out}");
    assert!(!row(&out, "d").contains("pr #"), "{out}");
    let calls = calls(&p);
    assert_eq!(calls.lines().count(), 3, "{calls}");
    assert!(!calls.contains("--head d"), "{calls}");
}

/// The answer of a fake `gh` for an open pull request `#<number>` whose `statusCheckRollup` is `checks`.
fn open_with(number: u32, checks: &str) -> String {
    format!(
        r#"[{{"number":{number},"state":"OPEN","url":"https://host/o/r/pull/{number}","statusCheckRollup":[{checks}]}}]"#
    )
}

// spec: SUQ-10
#[test]
fn an_open_pull_request_shows_the_one_state_of_its_pipeline() {
    let p = project();
    let run = |status: &str, conclusion: &str| {
        format!(r#"{{"__typename":"CheckRun","status":"{status}","conclusion":"{conclusion}"}}"#)
    };
    let context = |state: &str| format!(r#"{{"__typename":"StatusContext","state":"{state}"}}"#);
    let failed = [run("IN_PROGRESS", ""), run("COMPLETED", "FAILURE")].join(",");
    let pending = [run("IN_PROGRESS", ""), run("COMPLETED", "SUCCESS")].join(",");
    let passed = [run("COMPLETED", "SKIPPED"), context("SUCCESS")].join(",");
    let answers = format!(
        "case \"$*\" in\n*'--head a '*) echo '{}' ;;\n*'--head b '*) echo '{}' ;;\n*'--head c '*) echo '{}' ;;\nesac",
        open_with(12, &failed),
        open_with(13, &pending),
        open_with(14, &passed),
    );
    let gh = gh(&p, &answers);
    let (code, out, err) = print(&p, Some(&gh));
    assert_eq!(code, Some(0), "{err}");
    assert!(
        row(&out, "a").ends_with("pr #12 open  checks failed"),
        "{out}"
    );
    assert!(
        row(&out, "b").ends_with("pr #13 open  pipeline pending"),
        "{out}"
    );
    assert!(
        row(&out, "c").ends_with("pr #14 open  ready to merge"),
        "{out}"
    );
    // no check at all reads as passed
    let gh = answering(&p, &open_with(15, ""));
    let (_, out, _) = print(&p, Some(&gh));
    assert!(
        row(&out, "a").ends_with("pr #15 open  ready to merge"),
        "{out}"
    );
}

// spec: SUQ-12
#[test]
fn an_open_pull_request_in_conflict_with_its_base_reads_conflicting() {
    let p = project();
    let passed = r#"{"__typename":"CheckRun","status":"COMPLETED","conclusion":"SUCCESS"}"#;
    let with = |number: u32, state: &str, mergeable: &str| {
        format!(
            r#"[{{"number":{number},"state":"{state}","url":"u","statusCheckRollup":[{passed}],"mergeable":"{mergeable}","headRefOid":"abc","baseRefName":"main"}}]"#
        )
    };
    let answers = format!(
        "case \"$*\" in\n*'--head a '*) echo '{}' ;;\n*'--head b '*) echo '{}' ;;\n*'--head c '*) echo '{}' ;;\nesac",
        with(12, "OPEN", "CONFLICTING"),
        with(13, "OPEN", "UNKNOWN"),
        with(14, "MERGED", "CONFLICTING"),
    );
    let gh = gh(&p, &answers);
    let (code, out, err) = print(&p, Some(&gh));
    assert_eq!(code, Some(0), "{err}");
    assert!(
        row(&out, "a").ends_with("pr #12 open  conflicting"),
        "{out}"
    );
    assert!(
        row(&out, "b").ends_with("pr #13 open  ready to merge"),
        "{out}"
    );
    assert!(row(&out, "c").ends_with("pr #14 merged"), "{out}");
}

/// A fake `gh` that prints `answer` whatever it is asked.
fn answering(p: &Project, answer: &str) -> PathBuf {
    gh(p, &format!("echo '{answer}'"))
}

// spec: SUQ-8
#[test]
fn a_closed_pull_request_reads_closed() {
    let p = project();
    let gh = gh(&p, "echo '[{\"number\":7,\"state\":\"CLOSED\"}]'");
    let (_, out, _) = print(&p, Some(&gh));
    assert!(
        row(&out, "a").ends_with("merge pending (a)  pr #7 closed"),
        "{out}"
    );
}

// spec: SUQ-8
#[test]
fn a_gh_that_fails_or_is_missing_shows_nothing() {
    let p = project();
    let failing = gh(&p, "echo 'not logged in' >&2; exit 1");
    for gh in [Some(failing.as_path()), None] {
        let (code, out, err) = print(&p, gh);
        assert_eq!(code, Some(0), "{err}");
        assert!(!out.contains("pr #"), "{out}");
        assert!(
            !out.contains("gh:") && !out.contains("not logged in"),
            "{out}"
        );
        assert!(row(&out, "a").ends_with("merge pending (a)"), "{out}");
    }
}

// spec: SUQ-8
#[test]
fn a_gh_that_prints_no_list_shows_nothing() {
    let p = project();
    let gh = gh(&p, "echo 'oops'");
    let (_, out, _) = print(&p, Some(&gh));
    assert!(!out.contains("pr #"), "{out}");
}

// spec: SUQ-8
#[test]
fn a_gh_that_never_answers_reads_as_no_pull_request_after_10_seconds() {
    let p = project();
    let gh = gh(&p, "exec sleep 60");
    let start = Instant::now();
    let (code, out, err) = print(&p, Some(&gh));
    let took = start.elapsed();
    assert_eq!(code, Some(0), "{err}");
    assert!(!out.contains("pr #"), "{out}");
    assert!(took >= Duration::from_secs(10), "{took:?}");
    // the three branches share one limit, so the screen is not held 30 seconds
    assert!(took < Duration::from_secs(25), "{took:?}");
}

// spec: SUQ-8
#[test]
fn a_pending_merge_with_no_branch_asks_gh_nothing() {
    let p = project();
    let gh = gh(&p, "echo '[{\"number\":99,\"state\":\"OPEN\"}]'");
    let queue = format!(
        r#"{{"version":1,"next":null,"issues":[{}]}}"#,
        issue("a", "merge pending").replace(r#""branch":"a""#, r#""branch":"""#)
    );
    let cardinal = p.cardinal(&ok(&queue), &ok(ROADMAP));
    let (code, out, err) = ui_env(
        &p.repo,
        &cardinal,
        &[("CARDINAL_UI_GH", Some(gh.as_path()))],
        &["--print"],
    );
    assert_eq!(code, Some(0), "{err}");
    assert!(!out.contains("pr #"), "{out}");
    assert_eq!(calls(&p), "");
}

// spec: SUR-1, SUA-15
#[test]
fn in_zellij_a_pending_merge_whose_pull_request_is_open_offers_its_review() {
    let p = project();
    let gh = gh(&p, ANSWERS);
    let queue = queue();
    let cardinal = p.cardinal(&ok(&queue), &ok(ROADMAP));
    let zellij = p.zellij("[]", 0);
    let envs: &[(&str, Option<&Path>)] = &[
        ("CARDINAL_UI_GH", Some(gh.as_path())),
        ("ZELLIJ", Some(Path::new("0"))),
        ("CARDINAL_UI_ZELLIJ", Some(zellij.as_path())),
    ];
    // the screen starts on `a`, whose pull request `#12` is open
    let (code, out, err) = ui_env(&p.repo, &cardinal, envs, &["--print"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        out.contains(": commands  ↑↓ select  tab panel  q quit  i summary  w review"),
        "the merge of an open pull request is the host's, not `f`'s (SUM-6): {out}"
    );
    // outside zellij, no `w review`
    let (_, out, _) = print(&p, Some(&gh));
    assert!(out.contains("q quit  i summary"), "{out}");
    assert!(
        !out.contains("w review") && !out.contains("f merge"),
        "{out}"
    );
}
