//! Sidecar controls for parsing and dispatching the wrapper commands.

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::test_layers::{
    RecordingLayers,
    parse,
};
use crate::gate_checks_fixture_support::scratch_case;
use crate::gate_checks_wrapper::dispatch_check_wrapper;
use crate::gate_checks_wrapper_cli::CheckWrapperCommand;

#[test]
fn clap_parses_every_subcommand() {
    let pair = parse(&["check_wrapper", "pair"]);
    assert!(matches!(
        pair.command,
        CheckWrapperCommand::Pair {
            deadline_milliseconds: 3_600_000,
            stop_grace_milliseconds: 180_000,
            ..
        }
    ));
    let start = parse(&[
        "check_wrapper",
        "start-checks",
        "--gate-unit",
        "gpc-gate-a",
        "--gate-log",
        "/l/gpc-gate-a.log",
        "--commit",
        "0123456789",
        "--worktree-path",
        "/w",
        "--unit-cpu-quota",
        "800%",
    ]);
    assert!(matches!(
        start.command,
        CheckWrapperCommand::StartChecks { .. }
    ));
    let pass_one = parse(&[
        "check_wrapper",
        "pass-one",
        "--crate-directory",
        "/crate",
        "--scope",
        "src/alpha.rs",
        "--",
        "cargo",
        "mutants",
        "--",
    ]);
    assert!(matches!(
        pass_one.command,
        CheckWrapperCommand::PassOne { .. }
    ));
    let ensure = parse(&["check_wrapper", "ensure-test-base", "--memory", "3g"]);
    assert!(matches!(
        ensure.command,
        CheckWrapperCommand::EnsureTestBase { .. }
    ));
    let download = parse(&[
        "check_wrapper",
        "download-control",
        "--",
        "--base-image",
        "localhost/base:fixture",
    ]);
    assert!(matches!(
        download.command,
        CheckWrapperCommand::DownloadControl { .. }
    ));
}

#[tokio::test]
async fn dispatch_pair_calls_the_check_layers_and_prints_the_pass_line() {
    let scratch = scratch_case("wrapper-pair");
    let layers = RecordingLayers::new(scratch.path().to_path_buf());
    let cli = parse(&[
        "check_wrapper",
        "pair",
        "--deadline-milliseconds",
        "1234",
        "--stop-grace-milliseconds",
        "56",
    ]);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let out_cell = RefCell::new(Vec::<String>::new());
    let err_cell = RefCell::new(Vec::<String>::new());
    let mut out = |line: &str| {
        out_cell.borrow_mut().push(line.to_string());
    };
    let mut err = |line: &str| {
        err_cell.borrow_mut().push(line.to_string());
    };
    let status = dispatch_check_wrapper(&cli, &layers, &environment, &mut out, &mut err)
        .await
        .expect("pair dispatch succeeds");
    assert_eq!(status, 0);
    assert_eq!(*layers.run_deadlines.borrow(), vec![1234, 1234]);
    assert_eq!(
        out_cell.into_inner(),
        vec!["Clippy passed beside the test run.".to_string()]
    );
    assert!(err_cell.into_inner().is_empty());
}

#[tokio::test]
async fn dispatch_start_checks_calls_the_command_layer() {
    let scratch = scratch_case("wrapper-start");
    let layers = RecordingLayers::new(scratch.path().to_path_buf());
    let root: String = scratch.path().to_string_lossy().into_owned();
    let gate_log: String = format!("{root}/logs/gpc-gate-a.log");
    let worktree: String = format!("{root}/w");
    let cli = parse(&[
        "check_wrapper",
        "start-checks",
        "--gate-unit",
        "gpc-gate-a",
        "--gate-log",
        gate_log.as_str(),
        "--commit",
        "0123456789",
        "--worktree-path",
        worktree.as_str(),
    ]);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut out = |_line: &str| {};
    let mut err = |_line: &str| {};
    let status = dispatch_check_wrapper(&cli, &layers, &environment, &mut out, &mut err)
        .await
        .expect("start dispatch succeeds");
    assert_eq!(status, 0);
    let recorded = layers.command_args.borrow();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0][0], "--user");
    assert_eq!(recorded[0][1], "--unit=gpc-gate-a-ts-checks");
}

#[tokio::test]
async fn dispatch_start_checks_reports_a_layer_refusal() {
    let scratch = scratch_case("wrapper-start-refusal");
    let layers = RecordingLayers::new(scratch.path().to_path_buf());
    let root: String = scratch.path().to_string_lossy().into_owned();
    let cli = parse(&[
        "check_wrapper",
        "start-checks",
        "--gate-unit",
        "gpc-gate-a",
        "--gate-log",
        format!("{root}/logs/gpc-gate-a.log").as_str(),
        "--commit",
        "0123456789",
        "--worktree-path",
        format!("{root}/w").as_str(),
        "--unit-cpu-quota",
        "",
    ]);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut out = |_line: &str| {};
    let mut err = |_line: &str| {};
    let error = dispatch_check_wrapper(&cli, &layers, &environment, &mut out, &mut err)
        .await
        .expect_err("empty cpu quota refuses");
    assert_eq!(error.name(), "NativeGateError");
    assert!(error.message().contains("--unit-cpu-quota is empty"));
    assert!(layers.command_args.borrow().is_empty());
}
