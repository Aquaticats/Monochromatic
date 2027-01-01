//! What:
//!     The plain and failing create cases both programs run over matching stand-in worlds.
//! Why:
//!     Each case shows the same Podman calls,
//!     streams,
//!     status,
//!     container state and records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman-create.test.ts: compare both programs on each case.
//! ```

/// Import the filesystem call that reads the stand-in state.
/// What:
///     `std::fs` reads the state file the stand-in wrote.
///     Its sibling `std::path` names it.
/// Why:
///     The plain create case checks the container is running in that file.
use std::fs;
/// Import the output type of a finished program.
/// What:
///     `Output` holds what a finished child wrote and its exit status.
///     Its sibling `Child` is a still-running process.
/// Why:
///     Each case compares both programs' answers.
use std::process::Output;

/// Import the sandbox,
/// log and comparison helpers.
/// What:
///     `Sandbox` holds one case's folders,
///     `calls_of` and `records_snapshot` read its state,
///     and the rest run and compare both programs.
///     Their siblings are the signal helpers in `signals`.
/// Why:
///     Every case runs the Rust and TypeScript programs over matching stand-in worlds.
use crate::support::{
    Sandbox,
    calls_of,
    check_both,
    compare_runs,
    container_count,
    make_sandbox,
    records_snapshot,
};

/// A plain create with default sizes and the plain image is answered today's way.
#[test]
fn creates_a_plain_container_with_default_sizes() {
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-create-plain-", "ok");
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-create-plain-ts-", "ok");
    let output: Output = compare_runs(
        "plain create",
        &["create", "pc-test"],
        &rust_sandbox,
        &ts_sandbox,
        "ok",
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    let calls: Vec<Vec<String>> = calls_of(rust_sandbox.state.as_path());
    assert_eq!(calls.len(), 3, "plain create asks Podman three times");
    assert_eq!(
        calls[0],
        vec![
            "ps".to_owned(),
            "--all".to_owned(),
            "--filter".to_owned(),
            "label=mvm=true".to_owned(),
            "--format".to_owned(),
            "json".to_owned(),
        ]
    );
    assert_eq!(
        &calls[1][..10],
        &[
            "create".to_owned(),
            "--name".to_owned(),
            "mvm-pc-test".to_owned(),
            "--label".to_owned(),
            "mvm=true".to_owned(),
            "--label".to_owned(),
            "mvm-name=pc-test".to_owned(),
            "--cpus".to_owned(),
            "4".to_owned(),
            "--memory".to_owned(),
        ][..10]
    );
    assert_eq!(calls[1][10], "8192m");
    assert_eq!(
        &calls[1][calls[1].len() - 3..],
        &[
            "docker.io/library/ubuntu:26.04".to_owned(),
            "sleep".to_owned(),
            "infinity".to_owned(),
        ]
    );
    assert_eq!(calls[2], vec!["start".to_owned(), "mvm-pc-test".to_owned()]);
    assert_eq!(container_count(rust_sandbox.state.as_path()), 1);
    assert!(
        records_snapshot(rust_sandbox.records.as_path()).is_empty(),
        "a plain create writes no provider record"
    );
    assert!(
        fs::read_to_string(rust_sandbox.state.join("state.json").as_path())
            .unwrap_or_default()
            .contains("\"State\":\"running\""),
        "the container must be running"
    );
}

/// Each plain option and the plain image name are answered as today.
#[test]
fn keeps_each_plain_option_and_image_name() {
    check_both(
        "vcpus only",
        &["create", "pc-test", "--vcpus", "2"],
        "ok",
        "",
        &[],
    );
    check_both(
        "memory only",
        &["create", "pc-test", "--memory", "3"],
        "ok",
        "",
        &[],
    );
    check_both(
        "both sizes",
        &["create", "pc-test", "--vcpus", "2", "--memory", "3"],
        "ok",
        "",
        &[],
    );
    check_both(
        "plain image name",
        &["create", "pc-test", "--image", "ubuntu-plain"],
        "ok",
        "",
        &[],
    );
    check_both(
        "ubuntu image name",
        &["create", "pc-test", "--image", "ubuntu"],
        "ok",
        "",
        &[],
    );
}

/// A name already listed is refused before anything is created.
#[test]
fn refuses_a_taken_name() {
    let output: Output = check_both(
        "name taken",
        &["create", "pc-test"],
        "ok",
        r#"{"containers":[{"Names":["mvm-pc-test"],"Labels":{"mvm":"true"},"State":"running"}]}"#,
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "mvm: a container named mvm-pc-test already exists on this workstation\n"
    );
}

/// A create Podman refuses with no room reports today's words and leaves no container.
#[test]
fn reports_no_room_from_podman() {
    let output: Output = check_both("no room", &["create", "pc-test"], "create-fail", "", &[]);
    assert_eq!(output.status.code(), Some(1));
    // A computer without a disk weight for containers says so first, in both programs.
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice()).ends_with(
            "mvm: podman create mvm-pc-test exited 125: Error: no space left on device\n"
        )
    );
}

/// Podman ps failing before create keeps today's sentence and asks nothing else.
#[test]
fn reports_a_failed_ps_before_create() {
    let output: Output = check_both("ps failed", &["create", "pc-test"], "ps-fail", "", &[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "mvm: podman ps failed before creating mvm-pc-test: Error: ps broken\n"
    );
}

/// A start that fails removes the container it just created and reports today's words.
#[test]
fn removes_the_container_when_start_fails() {
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-create-start-fail-", "start-fail");
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-create-start-fail-ts-", "start-fail");
    let output: Output = compare_runs(
        "start failure",
        &["create", "pc-test"],
        &rust_sandbox,
        &ts_sandbox,
        "start-fail",
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        calls_of(rust_sandbox.state.as_path()).last(),
        Some(&vec![
            "rm".to_owned(),
            "--force".to_owned(),
            "mvm-pc-test".to_owned(),
        ]),
        "a failed start must remove the container with today's words"
    );
    assert_eq!(container_count(rust_sandbox.state.as_path()), 0);
    assert!(records_snapshot(rust_sandbox.records.as_path()).is_empty());
}

/// An answer cut in the middle keeps today's status and excerpt.
#[test]
fn keeps_an_answer_cut_in_the_middle() {
    let output: Output = check_both("cut answer", &["create", "pc-test"], "create-kill", "", &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice())
            .contains("podman create mvm-pc-test exited without a status: partial answer"),
        "a cut answer names the missing status and its words: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// A broken name is refused before Podman starts with today's sentence.
#[test]
fn refuses_an_invalid_name_before_podman() {
    let output: Output = check_both("invalid name", &["create", "Bad_Name"], "ok", "", &[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "mvm: invalid VM name \"Bad_Name\": Google Compute Engine names must begin with a lowercase letter after the mvm- prefix\n"
    );
}
