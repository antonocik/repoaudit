use std::path::PathBuf;
use std::process::Command;

fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_repoaudit"))
}

fn fixture() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/repos.json")
        .to_string_lossy()
        .into_owned()
}

fn run(args: &[&str]) -> (String, String, i32) {
    let output = Command::new(binary()).args(args).output().expect("runs");
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
        output.status.code().unwrap_or(-1),
    )
}

#[test]
fn audits_a_saved_response() {
    let (stdout, _, code) = run(&["fixture-user", "--from-file", &fixture()]);
    assert_eq!(code, 0);
    assert!(
        stdout.contains("fixture-user  6 public repos"),
        "got: {stdout}"
    );
    assert!(
        stdout.contains("4 graded, 1 fork, 1 archived"),
        "got: {stdout}"
    );
    assert!(stdout.contains("/ 100"), "got: {stdout}");
    assert!(stdout.contains("needs work") || stdout.contains("solid"));
}

#[test]
fn reports_the_real_problems_in_the_fixture() {
    let (stdout, _, _) = run(&["fixture-user", "--from-file", &fixture()]);
    assert!(
        stdout.contains("linux"),
        "the placeholder should be named: {stdout}"
    );
    assert!(
        stdout.contains("named after a famous project"),
        "got: {stdout}"
    );
    assert!(stdout.contains("untouched for two years"), "got: {stdout}");
    assert!(
        !stdout.contains("react"),
        "forks are not graded, so react must not appear: {stdout}"
    );
}

#[test]
fn json_output_can_be_piped_into_other_tools() {
    let (stdout, _, code) = run(&["fixture-user", "--from-file", &fixture(), "--json"]);
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(stdout.trim()).expect("valid json");
    assert_eq!(value["user"], "fixture-user");
    assert_eq!(value["forks"], 1);
    assert!(value["score"].as_u64().expect("score") < 100);
    assert!(value["findings"].as_array().expect("findings").len() >= 3);
}

#[test]
fn badge_is_svg() {
    let (stdout, _, code) = run(&["fixture-user", "--from-file", &fixture(), "--badge"]);
    assert_eq!(code, 0);
    assert!(
        stdout.starts_with("<svg xmlns"),
        "got: {}",
        &stdout[..40.min(stdout.len())]
    );
    assert!(stdout.contains("/100"));
}

#[test]
fn fail_under_turns_the_audit_into_a_check() {
    let (_, stderr, code) = run(&[
        "fixture-user",
        "--from-file",
        &fixture(),
        "--fail-under",
        "95",
    ]);
    assert_eq!(code, 1);
    assert!(stderr.contains("below the required 95"), "got: {stderr}");

    let (_, _, code) = run(&[
        "fixture-user",
        "--from-file",
        &fixture(),
        "--fail-under",
        "10",
    ]);
    assert_eq!(code, 0);
}

#[test]
fn missing_file_is_reported() {
    let (_, stderr, code) = run(&["someone", "--from-file", "/nonexistent/repos.json"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("cannot read"), "got: {stderr}");
}

#[test]
fn no_user_is_a_usage_error() {
    let (_, stderr, code) = run(&["--json"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("no user given"), "got: {stderr}");
}

#[test]
fn help_documents_the_checks() {
    let (stdout, _, code) = run(&["--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("read-only"), "got: {stdout}");
    assert!(stdout.contains("--fail-under"));
}
