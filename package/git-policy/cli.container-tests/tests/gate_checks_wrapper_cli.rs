//! Controls for the standalone wrapper executable with unbound layers.

use std::process::Command;

use git_policy_cli_container_tests::gate_checks_wrapper::UNBOUND_LAYER_MESSAGE;

#[test]
fn unbound_binary_refuses_pair_and_download_control() {
    let pair_output = Command::new(env!("CARGO_BIN_EXE_check_wrapper"))
        .arg("pair")
        .output()
        .expect("check_wrapper starts");
    assert!(!pair_output.status.success());
    assert_eq!(pair_output.status.code(), Some(1));
    let pair_stderr: String = String::from_utf8_lossy(&pair_output.stderr).into_owned();
    assert!(
        pair_stderr.contains(UNBOUND_LAYER_MESSAGE),
        "pair stderr {pair_stderr:?} names the missing layer"
    );
    let download_output = Command::new(env!("CARGO_BIN_EXE_check_wrapper"))
        .args([
            "download-control",
            "--",
            "--base-image",
            "localhost/base:fixture",
        ])
        .output()
        .expect("check_wrapper starts");
    assert!(!download_output.status.success());
    assert_eq!(download_output.status.code(), Some(1));
    let download_stderr: String = String::from_utf8_lossy(&download_output.stderr).into_owned();
    assert!(
        download_stderr.contains(UNBOUND_LAYER_MESSAGE),
        "download stderr {download_stderr:?} names the missing layer"
    );
}

#[test]
fn malformed_pair_option_is_refused_by_clap() {
    let output = Command::new(env!("CARGO_BIN_EXE_check_wrapper"))
        .args(["pair", "--deadline-milliseconds", "not-a-number"])
        .output()
        .expect("check_wrapper starts");
    assert_eq!(output.status.code(), Some(2));
}
