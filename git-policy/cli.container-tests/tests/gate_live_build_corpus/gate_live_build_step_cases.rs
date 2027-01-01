//! Replays the captured dependency stand-in and vendoring rejection cases.

use std::fs;
use std::path::PathBuf;

use git_policy_cli_container_tests::gate_live_build_types::GATE_LIVE_BUILD_VENDOR_MANIFEST;
use git_policy_cli_container_tests::source_snapshot_layered::write_dependency_stubs_with_program;
use git_policy_cli_container_tests::source_snapshot_vendor::{
    VendorOptions,
    vendor_locked_dependencies_with_program,
};
use serde_json::Value;

use crate::gate_live_build_fixture_support::{
    error_outcome,
    install_stand_in,
    normalize_paths,
    ok_outcome,
    read_calls,
    read_fixture_json,
    scratch_case,
    write_responses,
};

fn write_fixture_manifest(directory: &std::path::Path) {
    fs::write(
        directory.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\n",
    )
    .expect("fixture manifest is written");
    fs::write(directory.join("Cargo.lock"), "version = 3\n").expect("fixture lock is written");
}

#[test]
fn step_fixture_cases_match() {
    let fixture: Value = read_fixture_json("steps.json");
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("step cases are an array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let scratch = scratch_case("steps-");
        let case_directory: PathBuf = scratch.path().to_path_buf();
        let root: PathBuf = case_directory.join("root");
        let context: PathBuf = case_directory.join("context");
        let crate_directory: PathBuf = root.join("package/git-policy/cli");
        fs::create_dir_all(crate_directory.join("src")).expect("root crate directory exists");
        write_fixture_manifest(crate_directory.as_path());
        let context_crate: PathBuf = context.join("package/git-policy/cli");
        fs::create_dir_all(context_crate.as_path()).expect("context crate directory exists");
        write_fixture_manifest(context_crate.as_path());
        write_responses(case_directory.as_path(), &input["responses"]);
        let empty_path: bool = input["emptyPath"].as_bool().unwrap_or(false);
        let cargo_path: PathBuf = if empty_path {
            case_directory.join("fake-bin/cargo")
        } else {
            install_stand_in(case_directory.as_path(), "cargo")
        };
        let is_metadata: bool = input["operation"].as_str() == Some("metadata");
        let actual: Value = if is_metadata {
            let crates: Vec<String> = vec![String::from("git-policy/cli")];
            match write_dependency_stubs_with_program(
                root.as_path(),
                crates.as_slice(),
                case_directory.as_path(),
                cargo_path.as_path(),
            ) {
                Ok(()) => ok_outcome(Value::Null),
                Err(error) => error_outcome(error.name(), error.to_string().as_str()),
            }
        } else {
            let options: VendorOptions = VendorOptions {
                manifest: String::from(GATE_LIVE_BUILD_VENDOR_MANIFEST),
                vendor_name: String::from("image-root/vendor"),
                config_name: String::from("image-root/.cargo"),
            };
            match vendor_locked_dependencies_with_program(
                context.as_path(),
                &options,
                case_directory.as_path(),
                cargo_path.as_path(),
            ) {
                Ok(()) => ok_outcome(Value::Null),
                Err(error) => error_outcome(error.name(), error.to_string().as_str()),
            }
        };
        assert_eq!(&actual, &case["outcome"], "{name}: step outcome");
        let replacements = vec![
            (
                case_directory.to_string_lossy().into_owned(),
                String::from("<WORK>"),
            ),
            (
                context.to_string_lossy().into_owned(),
                String::from("<CONTEXT>"),
            ),
            (root.to_string_lossy().into_owned(), String::from("<ROOT>")),
        ];
        let calls: Value = normalize_paths(
            &Value::Array(read_calls(case_directory.as_path())),
            &replacements,
        );
        assert_eq!(&calls, &case["calls"], "{name}: recorded step calls");
    }
}
