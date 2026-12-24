//! Sidecar controls for the live wrapper layer record.

use std::collections::BTreeMap;

use crate::gate_checks_pair::GateCheckRunLayers;
use crate::gate_checks_pass_one::TestSelectionArguments;
use crate::gate_checks_test_base_layers::TestBaseLocations;
use crate::gate_live_wrapper::{
    LIVE_PAIR_DIRECT_CALL_MESSAGE,
    LiveWrapper,
};
use crate::gate_live_wrapper_configuration::LiveWrapperConfiguration;

/// Build one live wrapper over a disposable working directory record.
fn wrapper_for(root: &std::path::Path) -> LiveWrapper {
    let package_directory: std::path::PathBuf = root.join("package/git-policy/cli");
    let repository_root: std::path::PathBuf = root.to_path_buf();
    let configuration = LiveWrapperConfiguration {
        locations: TestBaseLocations {
            package_directory,
            repository_root,
        },
        working_directory: root.join("package/git-policy/cli"),
        environment: BTreeMap::new(),
        podman_program: String::from("podman"),
        cargo_program: std::path::PathBuf::from("cargo"),
    };
    return LiveWrapper::with_configuration(configuration);
}

#[tokio::test]
async fn direct_check_layers_refuse_and_name_the_assembled_pair() {
    let scratch: tempfile::TempDir = tempfile::Builder::new()
        .prefix("live-wrapper-direct-")
        .tempdir()
        .expect("temp dir");
    let wrapper: LiveWrapper = wrapper_for(scratch.path());
    let suite = wrapper
        .test_run(10)
        .await
        .expect_err("direct suite refuses");
    assert_eq!(suite.text(), LIVE_PAIR_DIRECT_CALL_MESSAGE);
    let clippy = wrapper
        .clippy_run(10)
        .await
        .expect_err("direct clippy refuses");
    assert_eq!(clippy.text(), LIVE_PAIR_DIRECT_CALL_MESSAGE);
}

#[test]
fn selection_delegates_to_the_canonical_shared_helper() {
    let scratch: tempfile::TempDir = tempfile::Builder::new()
        .prefix("live-wrapper-select-")
        .tempdir()
        .expect("temp dir");
    let wrapper: LiveWrapper = wrapper_for(scratch.path());
    let command: Vec<String> = vec![
        String::from("cargo"),
        String::from("mutants"),
        String::from("--"),
    ];
    let selected: Vec<String> = wrapper
        .select_tests_arguments(command.as_slice(), "binary(=alpha)")
        .expect("selection succeeds");
    assert_eq!(
        selected,
        vec![
            "cargo",
            "mutants",
            "--cargo-test-arg=--filterset=binary(=alpha)",
            "--cargo-test-arg=--no-tests=pass",
            "--",
        ]
    );
}

#[test]
fn configuration_derives_locations_from_the_working_directory() {
    let scratch: tempfile::TempDir = tempfile::Builder::new()
        .prefix("live-wrapper-config-")
        .tempdir()
        .expect("temp dir");
    let package_directory: std::path::PathBuf = scratch.path().join("package/git-policy/cli");
    std::fs::create_dir_all(package_directory.as_path()).expect("package directory exists");
    let configuration = LiveWrapperConfiguration::from_working_directory(
        package_directory.clone(),
        BTreeMap::new(),
    )
    .expect("configuration derives");
    assert_eq!(configuration.locations.package_directory, package_directory);
    assert_eq!(
        configuration.locations.repository_root,
        scratch.path().to_path_buf()
    );
    assert_eq!(
        configuration.context_base(),
        package_directory.join("node_modules/.monochromatic")
    );
}
