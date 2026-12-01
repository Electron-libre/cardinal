//! Behavior test for `cardinal tool check-specs`: a citation whose test is turned off is a problem (TRC-25 to TRC-27).

mod common;

use common::tool_command;

const SPEC: &str = "---\nid: SYN\nstatus: draft\nadrs: []\n---\n\n# Sync\n\n## Intent\n\nCopy.\n\n## Requirements\n\n- **SYN-1** (deterministic) A sync must copy.\n- **SYN-2** (deterministic) A sync must report.\n\n## Scenarios\n\n- (SYN-1) Given a, when b, then c.\n\n## Non-goals\n\n- None.\n";

/// Runs the checker on a root holding the spec and the test files `files` (path, body); its exit status and stdout.
fn check(config: &str, files: &[(&str, &str)]) -> (bool, String) {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("specs")).unwrap();
    std::fs::create_dir_all(tmp.path().join(".claude")).unwrap();
    std::fs::write(tmp.path().join("specs/sync.md"), SPEC).unwrap();
    std::fs::write(tmp.path().join(".claude/cardinal.toml"), config).unwrap();
    for (path, body) in files {
        let path = tmp.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    let out = tool_command(std::path::Path::new("/tools/check_specs.rs"))
        .arg(tmp.path())
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Asserts the checker fails naming `file:line` as a skipped test of `ids`.
fn assert_skipped(config: &str, file: &str, body: &str, line: usize, ids: &str) {
    let (ok, stdout) = check(config, &[(file, body)]);
    assert!(!ok, "{body}: passed\n{stdout}");
    assert!(
        stdout.contains(&format!("{file}:{line}:"))
            && stdout.contains("skipped")
            && stdout.contains(ids),
        "{body}:\n{stdout}"
    );
}

/// Asserts the checker passes.
fn assert_passes(config: &str, file: &str, body: &str) {
    let (ok, stdout) = check(config, &[(file, body)]);
    assert!(ok, "{body}:\n{stdout}");
}

// spec: TRC-25
#[test]
fn an_ignored_rust_test_is_reported() {
    for attribute in ["#[ignore]", "#[ignore = \"slow\"]", "#[ignore=\"slow\"]"] {
        let body =
            format!("fn a() {{}}\n// spec: SYN-1, SYN-2\n#[test]\n{attribute}\nfn t() {{}}\n");
        assert_skipped("", "tests/t.rs", &body, 2, "SYN-1, SYN-2");
    }
    assert_passes(
        "",
        "tests/t.rs",
        "// spec: SYN-1, SYN-2\n#[test]\n#[should_panic]\n#[ignored_by_nothing]\nfn t() {}\n",
    );
    assert_passes(
        "",
        "tests/t.rs",
        "#[test]\n#[ignore]\nfn slow() {}\n\n// spec: SYN-1, SYN-2\n#[test]\nfn t() {}\n",
    );
}

const OTHERS: &str = "[project]\nspec_files = [\"test_*.py\", \"*.test.ts\", \"*Test.java\"]\n";

// spec: TRC-26
#[test]
fn a_skip_decorator_is_reported() {
    for decorator in [
        "@pytest.mark.skip",
        "@pytest.mark.skip(reason=\"slow\")",
        "@pytest.mark.xfail(strict=True)",
        "@unittest.skip(\"slow\")",
        "@unittest.expectedFailure",
    ] {
        let body =
            format!("# spec: SYN-1\n@pytest.mark.slow\n{decorator}\ndef test_x():\n    pass\n");
        assert_skipped(OTHERS, "tests/test_a.py", &body, 1, "SYN-1");
    }
    for decorator in ["@Disabled", "@Ignore(\"flaky\")"] {
        let body = format!("// spec: SYN-2\n@Test\n{decorator}\nvoid copies() {{}}\n");
        assert_skipped(OTHERS, "src/test/ATest.java", &body, 1, "SYN-2");
    }
    for decorator in [
        "@pytest.mark.skipif(sys.platform == \"win32\", reason=\"posix\")",
        "@pytest.mark.slow",
    ] {
        let body = format!("# spec: SYN-1\n{decorator}\ndef test_x():\n    pass\n");
        assert_passes(OTHERS, "tests/test_a.py", &body);
    }
}

// spec: TRC-27
#[test]
fn a_skip_call_is_reported() {
    for call in [
        "it.skip(\"copies\", () => {});",
        "test.skip(\"copies\", () => {});",
        "describe.skip(\"sync\", () => {});",
        "xit(\"copies\", () => {});",
        "xtest(\"copies\", () => {});",
        "xdescribe(\"sync\", () => {});",
    ] {
        let body = format!("// spec: SYN-1, SYN-2\n{call}\n");
        assert_skipped(OTHERS, "tests/a.test.ts", &body, 1, "SYN-1, SYN-2");
    }
    for call in [
        "it(\"copies\", () => {});",
        "itemize(\"x\");",
        "test.skipped(\"x\");",
    ] {
        assert_passes(
            OTHERS,
            "tests/a.test.ts",
            &format!("// spec: SYN-1\n{call}\n"),
        );
    }
}

// spec: TRC-25, TRC-26
#[test]
fn a_skip_marker_among_other_markers_is_reported() {
    assert_skipped(
        "",
        "tests/t.rs",
        "// spec: SYN-1\n#[test] #[ignore]\nfn t() {}\n",
        1,
        "SYN-1",
    );
    for decorators in [
        "@pytest.mark.parametrize(\n    \"x\", [1, 2],\n)\n@pytest.mark.skip",
        "@pytest.mark.skip  # flaky",
        "@pytest.mark.slow @pytest.mark.skip",
    ] {
        let body = format!("# spec: SYN-1\n{decorators}\ndef test_x(x):\n    pass\n");
        assert_skipped(OTHERS, "tests/test_a.py", &body, 1, "SYN-1");
    }
    assert_skipped(
        OTHERS,
        "src/test/ATest.java",
        "// spec: SYN-2\n@Test @Disabled\nvoid copies() {}\n",
        1,
        "SYN-2",
    );
    assert_passes(
        OTHERS,
        "tests/test_a.py",
        "# spec: SYN-1\n@pytest.mark.parametrize(\n    \"x\", [1, 2],\n)\ndef test_x(x):\n    pass\n",
    );
    assert_passes(
        "",
        "tests/t.rs",
        "// spec: SYN-1\n#[test]\n// not #[ignore]: runs in CI\nfn t() {}\n",
    );
    assert_passes(
        OTHERS,
        "tests/test_a.py",
        "# spec: SYN-1\n# was @pytest.mark.skip, fixed now\n@pytest.mark.slow  # see (issue\n@pytest.mark.parametrize(\"x\", [\"a(b\"])\ndef test_x(x):\n    pass\n",
    );
}
