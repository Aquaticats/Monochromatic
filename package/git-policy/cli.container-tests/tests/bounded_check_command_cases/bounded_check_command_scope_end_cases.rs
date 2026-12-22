//! Replays the captured capped scope stop cases with native stand-ins.

use crate::bounded_check_command_fixture_support::{
    fixture_environment,
    install_stand_in_role,
    prepare_base,
    read_fixture,
    scratch_dir,
};
use git_policy_cli_container_tests::bounded_check_command_scope_end::{
    EndCappedScopeInput,
    end_capped_scope,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[test]
fn captured_end_scope_cases_match() {
    let fixture: Value = read_fixture("scope-run-cases.json");
    for case in fixture["endCases"].as_array().expect("end cases") {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("scope-end-");
        prepare_base(scratch.path());
        let stand_in_directory: PathBuf = scratch.path().join("stand-in");
        let mode: &str = input["mode"].as_str().expect("mode");
        let path_value: String = format!(
            "{}:/usr/bin:/bin",
            stand_in_directory.join("path").to_string_lossy()
        );
        let mut environment: BTreeMap<String, String> =
            fixture_environment(scratch.path(), path_value.as_str());
        environment.insert(
            String::from("CHECK_STAND_IN_DIR"),
            stand_in_directory.to_string_lossy().into_owned(),
        );
        let program: Option<PathBuf> = if mode == "stand-in-success" {
            let _installed = install_stand_in_role(
                stand_in_directory.join("path").as_path(),
                "systemctl",
            );
            None
        } else if mode == "systemctl-missing" {
            Some(stand_in_directory.join("path").join(mode))
        } else {
            let installed = install_stand_in_role(
                stand_in_directory.join("path").as_path(),
                mode,
            );
            Some(installed)
        };
        let program_text: Option<String> = program
            .as_ref()
            .map(|path| return path.to_string_lossy().into_owned());
        let stop = end_capped_scope(EndCappedScopeInput {
            name: input["name"].as_str().expect("name"),
            program: program_text.as_deref(),
            environment: Some(&environment),
        });
        assert_eq!(stop.ended, expected["ended"].as_bool().expect("ended"), "{name}");
        assert_eq!(
            stop.detail,
            expected["detail"].as_str().expect("detail"),
            "{name}"
        );
    }
}
