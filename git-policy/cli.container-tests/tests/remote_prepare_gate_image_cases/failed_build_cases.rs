//! A failed image build of the rented gate says why,
//! and keeps everything it printed.

use crate::support::ScriptedRunner;
use crate::support::context_write_outcomes;
use crate::support::make_repository_root;
use crate::support::outcome;
use crate::support::temp_dir;
use git_policy_cli_container_tests::crates_read_from_the_manifests::wrapper_crates_of;
use git_policy_cli_container_tests::remote_prepare_gate_command::GateCommandOutcome;
use git_policy_cli_container_tests::remote_prepare_gate_images::{
    BuiltImage,
    PulledCachyos,
    build_the_test_image_with,
    ensure_test_base_with,
};
use git_policy_cli_container_tests::remote_prepare_gate_images_bounds::gate_bounds_for_this_run;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Lines a build prints on each stream before and after the line that matters,
/// enough that the first and last of them are far from it.
const LINES_AROUND: usize = 200;

/// The file a failed base image build keeps in the log folder.
const BASE_LOG: &str = "rented-gate-base-image-build.log";

/// The file a failed test image build keeps in the log folder.
const COMPILE_LOG: &str = "rented-gate-test-image-build.log";

/// A long stream of build lines with `middle` half way through.
fn long_stream(
    name: &str,
    middle: &str,
) -> String {
    let mut text: String = String::new();
    for index in 0..LINES_AROUND {
        text.push_str(format!("{name} before {index}\n").as_str());
    }
    text.push_str(middle);
    for index in 0..LINES_AROUND {
        text.push_str(format!("{name} after {index}\n").as_str());
    }
    return text;
}

/// Build the base image with a build that ends as `build` says,
/// and answer the refusal.
fn base_refusal(
    build: GateCommandOutcome,
    log_folder: &Path,
) -> String {
    let root: TempDir = temp_dir("failed-base-root-");
    make_repository_root(root.path());
    let mut runner = ScriptedRunner::new(vec![
        outcome(125, "", ""),
        outcome(0, "pacman\n/usr/local/bin/pacman\n", ""),
        build,
    ]);
    let refusal = ensure_test_base_with(
        &mut runner,
        &gate_bounds_for_this_run().limits,
        &PulledCachyos {
            cachyos_image: String::from("cachy"),
            cachyos_image_id: String::from("0123"),
        },
        root.path(),
        log_folder,
    )
    .expect_err("a failed base build refuses");
    return refusal.message().to_owned();
}

/// Build the test image with a build that ends as `build` says,
/// and answer the message and the printed stage lines.
fn compile_failure(
    build: GateCommandOutcome,
    log_folder: &Path,
) -> (String, Vec<String>) {
    let root: TempDir = temp_dir("failed-compile-root-");
    make_repository_root(root.path());
    let context: TempDir = temp_dir("failed-compile-context-");
    let crates: Vec<String> = wrapper_crates_of(&root.path().join("package"));
    let mut outcomes = context_write_outcomes(context.path(), crates.as_slice(), 0);
    let _replaced = outcomes.pop();
    outcomes.push(build);
    let mut runner = ScriptedRunner::new(outcomes);
    let mut lines: Vec<String> = Vec::new();
    let built: BuiltImage = build_the_test_image_with(
        &mut runner,
        root.path(),
        "base-id",
        context.path(),
        "localhost/test:tag",
        log_folder,
        |line: &str| lines.push(line.to_owned()),
    )
    .expect("a failed build is an answer");
    let BuiltImage::Failed {
        message,
    } = built
    else {
        panic!("the build failed, yet the answer is {built:?}");
    };
    return (message, lines);
}

/// What a compiler prints among a build's other lines.
const COMPILER_ERROR: &str = "error[E0308]: mismatched types\n  --> src/marker.rs:7:5\n";

/// A failed build that printed much on both streams,
/// with a compiler error in the middle of standard error.
fn long_failed_build() -> GateCommandOutcome {
    return outcome(
        101,
        long_stream("stdout", "").as_str(),
        long_stream("stderr", COMPILER_ERROR).as_str(),
    );
}

/// The message names the stage,
/// the status,
/// the error and the file,
/// leaves the far lines to the file,
/// and the file holds all of both streams.
fn assert_says_why_and_keeps_all(
    message: &str,
    stage: &str,
    log: &Path,
) {
    for part in [
        format!("in stage {stage}"),
        String::from("status 101"),
        String::from("\n  | error[E0308]: mismatched types"),
        String::from("--> src/marker.rs:7:5"),
        String::from("stderr before 199"),
        String::from("stderr after 0"),
        log.display().to_string(),
    ] {
        assert!(message.contains(part.as_str()), "no '{part}' in: {message}");
    }
    for part in ["stderr before 0\n", "stderr after 199", "stdout before 0"] {
        assert!(!message.contains(part), "'{part}' is in: {message}");
    }
    let kept: String = fs::read_to_string(log).expect("the whole output is kept");
    assert!(kept.contains(long_stream("stdout", "").as_str()));
    assert!(kept.contains(long_stream("stderr", COMPILER_ERROR).as_str()));
}

#[test]
fn a_failed_base_image_build_says_why_and_keeps_all_it_printed() {
    let logs: TempDir = temp_dir("failed-base-logs-");
    let message: String = base_refusal(long_failed_build(), logs.path());
    assert_says_why_and_keeps_all(
        message.as_str(),
        "base image",
        logs.path().join(BASE_LOG).as_path(),
    );
}

#[test]
fn a_failed_test_image_build_says_why_and_keeps_all_it_printed() {
    let logs: TempDir = temp_dir("failed-compile-logs-");
    let (message, lines) = compile_failure(long_failed_build(), logs.path());
    assert_says_why_and_keeps_all(
        message.as_str(),
        "compile",
        logs.path().join(COMPILE_LOG).as_path(),
    );
    assert_eq!(lines.len(), 1);
    assert!(lines[0].ends_with(" s, status 101"), "{lines:?}");
}

#[test]
fn an_error_printed_only_on_standard_output_is_the_one_quoted() {
    let logs: TempDir = temp_dir("failed-stdout-logs-");
    let message: String = base_refusal(
        outcome(
            1,
            long_stream("stdout", "src/main.c:3:1: fatal error: missing.h\n").as_str(),
            long_stream("stderr", "").as_str(),
        ),
        logs.path(),
    );
    assert!(message.contains("fatal error: missing.h"), "{message}");
    assert!(message.contains("on standard output"), "{message}");
}

#[test]
fn a_build_that_prints_no_error_line_has_its_last_lines_quoted() {
    let logs: TempDir = temp_dir("failed-silent-logs-");
    let message: String = base_refusal(
        outcome(137, "", long_stream("stderr", "").as_str()),
        logs.path(),
    );
    assert!(message.contains("stderr after 199"), "{message}");
    assert!(!message.contains("stderr after 0\n"), "{message}");
}

#[test]
fn a_build_that_prints_nothing_says_so() {
    let logs: TempDir = temp_dir("failed-empty-logs-");
    let message: String = base_refusal(outcome(1, "", ""), logs.path());
    assert!(message.contains("It printed nothing."), "{message}");
}

#[test]
fn an_output_that_cannot_be_kept_stands_in_the_message_whole() {
    let logs: TempDir = temp_dir("failed-unwritable-logs-");
    let not_a_folder = logs.path().join("a-file");
    fs::write(not_a_folder.as_path(), "").expect("file");
    let message: String = base_refusal(long_failed_build(), not_a_folder.as_path());
    assert!(message.contains("could not be kept in"), "{message}");
    assert!(
        message.contains(long_stream("stdout", "").as_str()),
        "{message}"
    );
    assert!(
        message.contains(long_stream("stderr", COMPILER_ERROR).as_str()),
        "{message}"
    );
}

#[test]
fn a_build_stopped_at_its_bound_says_so_and_keeps_no_file() {
    let logs: TempDir = temp_dir("failed-bound-logs-");
    let mut stopped: GateCommandOutcome = outcome(-1, "", "");
    stopped.timed_out = true;
    let message: String = base_refusal(stopped, logs.path());
    assert!(message.contains("was still running after"), "{message}");
    assert!(message.contains("in stage base image"), "{message}");
    assert!(!logs.path().join(BASE_LOG).exists());
}

#[test]
fn a_build_that_succeeds_keeps_no_file_and_prints_its_stage_line_alone() {
    let logs: TempDir = temp_dir("built-logs-");
    let root: TempDir = temp_dir("built-root-");
    make_repository_root(root.path());
    let context: TempDir = temp_dir("built-context-");
    let crates: Vec<String> = wrapper_crates_of(&root.path().join("package"));
    let mut outcomes = context_write_outcomes(context.path(), crates.as_slice(), 0);
    let _replaced = outcomes.pop();
    outcomes.push(long_failed_build());
    outcomes.last_mut().expect("build").status = 0;
    outcomes.push(outcome(0, "sha256:image-id\n", ""));
    let mut runner = ScriptedRunner::new(outcomes);
    let mut lines: Vec<String> = Vec::new();
    build_the_test_image_with(
        &mut runner,
        root.path(),
        "base-id",
        context.path(),
        "localhost/test:tag",
        logs.path(),
        |line: &str| lines.push(line.to_owned()),
    )
    .expect("image builds");
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("stage compile: "));
    assert_eq!(fs::read_dir(logs.path()).expect("logs").count(), 0);
}
