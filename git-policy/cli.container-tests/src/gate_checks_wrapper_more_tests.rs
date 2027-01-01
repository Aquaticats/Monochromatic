//! Sidecar controls for the remaining wrapper dispatch branches.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use super::test_layers::{
    RecordingLayers,
    parse,
};
use crate::gate_checks_fixture_support::{
    read_fixture,
    scratch_case,
};
use crate::gate_checks_wrapper::{
    CheckWrapperError,
    UNBOUND_LAYER_MESSAGE,
    UnboundLayers,
    dispatch_check_wrapper,
};

#[tokio::test]
async fn dispatch_pass_one_materializes_the_crate_and_prints_the_filterset() {
    let scratch = scratch_case("wrapper-pass-one");
    let crate_dir: PathBuf = scratch.path().join("crate");
    std::fs::create_dir_all(crate_dir.join("src")).expect("crate src exists");
    std::fs::create_dir_all(crate_dir.join("tests")).expect("crate tests exist");
    std::fs::write(
        crate_dir.join("Cargo.toml"),
        read_fixture("inputs/pass-one-crate/Cargo.toml.fixture"),
    )
    .expect("manifest written");
    for (target, source) in [
        ("src/lib.rs", "inputs/pass-one-crate/src/lib.rs.fixture"),
        ("src/alpha.rs", "inputs/pass-one-crate/src/alpha.rs.fixture"),
        ("src/beta.rs", "inputs/pass-one-crate/src/beta.rs.fixture"),
        ("src/delta.rs", "inputs/pass-one-crate/src/delta.rs.fixture"),
        (
            "tests/fast_alpha.rs",
            "inputs/pass-one-crate/tests/fast_alpha.rs.fixture",
        ),
        (
            "tests/native_binary.rs",
            "inputs/pass-one-crate/tests/native_binary.rs.fixture",
        ),
    ] {
        std::fs::write(crate_dir.join(target), read_fixture(source)).expect("crate source written");
    }
    let layers = RecordingLayers::new(scratch.path().to_path_buf());
    let crate_text: String = crate_dir.to_string_lossy().into_owned();
    let cli = parse(&[
        "check_wrapper",
        "pass-one",
        "--crate-directory",
        crate_text.as_str(),
        "--scope",
        "src/alpha.rs",
        "--",
        "cargo",
        "mutants",
        "--",
    ]);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let out_cell = RefCell::new(Vec::<String>::new());
    let mut out = |line: &str| {
        out_cell.borrow_mut().push(line.to_string());
    };
    let mut err = |_line: &str| {};
    let status = dispatch_check_wrapper(&cli, &layers, &environment, &mut out, &mut err)
        .await
        .expect("pass-one dispatch succeeds");
    assert_eq!(status, 0);
    assert_eq!(
        layers.selections.borrow().as_slice(),
        ["(kind(lib) & test(/^(?:alpha)::/)) | binary(=fast_alpha)"]
    );
    assert_eq!(
        out_cell.into_inner(),
        vec!["(kind(lib) & test(/^(?:alpha)::/)) | binary(=fast_alpha)".to_string()]
    );
}

#[tokio::test]
async fn dispatch_download_control_calls_the_test_base_layer() {
    let scratch = scratch_case("wrapper-download");
    let layers = RecordingLayers::new(scratch.path().to_path_buf());
    let cli = parse(&[
        "check_wrapper",
        "download-control",
        "--",
        "--base-image",
        "localhost/base:fixture",
    ]);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let out_cell = RefCell::new(Vec::<String>::new());
    let mut out = |line: &str| {
        out_cell.borrow_mut().push(line.to_string());
    };
    let mut err = |_line: &str| {};
    let status = dispatch_check_wrapper(&cli, &layers, &environment, &mut out, &mut err)
        .await
        .expect("download dispatch succeeds");
    assert_eq!(status, 0);
    assert_eq!(layers.base_commands.borrow().len(), 2);
    assert_eq!(out_cell.into_inner(), vec!["control ok".to_string()]);
}

#[tokio::test]
async fn unbound_layers_refuse_instead_of_accepting() {
    let layers = UnboundLayers;
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut out = |_line: &str| {};
    let mut err = |_line: &str| {};
    let pair_cli = parse(&["check_wrapper", "pair"]);
    let pair_error: CheckWrapperError =
        dispatch_check_wrapper(&pair_cli, &layers, &environment, &mut out, &mut err)
            .await
            .expect_err("unbound pair refuses");
    assert!(pair_error.message().contains(UNBOUND_LAYER_MESSAGE));
    let download_cli = parse(&[
        "check_wrapper",
        "download-control",
        "--",
        "--base-image",
        "localhost/base:fixture",
    ]);
    let download_error: CheckWrapperError =
        dispatch_check_wrapper(&download_cli, &layers, &environment, &mut out, &mut err)
            .await
            .expect_err("unbound download control refuses");
    assert!(download_error.message().contains(UNBOUND_LAYER_MESSAGE));
}

#[tokio::test]
async fn unbound_start_checks_refuses_and_keeps_the_start_record() {
    let scratch = scratch_case("wrapper-unbound-start");
    let root: String = scratch.path().to_string_lossy().into_owned();
    let layers = UnboundLayers;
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
    ]);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut out = |_line: &str| {};
    let mut err = |_line: &str| {};
    let error = dispatch_check_wrapper(&cli, &layers, &environment, &mut out, &mut err)
        .await
        .expect_err("unbound start refuses");
    assert!(error.message().contains(UNBOUND_LAYER_MESSAGE));
    assert!(
        PathBuf::from(format!("{root}/logs/gpc-gate-a-ts-checks/started.json")).is_file(),
        "start record exists"
    );
}
