//! What:
//!  Replays the captured machine retry,
//!  ask and stop commands and materializes generated unit files in disposable folders.
//! Why:
//!  The proof commands must keep their transport-retry rule,
//!  stop reporting and exact generated unit text without any real service manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await machineProbe(); writeUnitFiles(tmp); assert.equal(readFile(tmp), expected);
//! ```

use crate::records_helpers::DisposableFolder;
use crate::replay::{
    assert_run_records,
    test_parts,
};
use crate::support::{
    load_fixture,
    string_list,
};
use git_policy_cli_container_tests::service_manager_proof_constants::{
    EARLIER_RELEASE,
    INSTALL_MACHINE_UNITS,
};
use git_policy_cli_container_tests::service_manager_proof_desktop::{
    desktop_probe_service_unit,
    desktop_probe_target_unit,
};
use git_policy_cli_container_tests::service_manager_proof_machine_types::Machine;
use git_policy_cli_container_tests::service_manager_proof_options::reload_proof_options;
use git_policy_cli_container_tests::service_manager_proof_unit_text::earlier_service_text;
use serde_json::Value;
use std::fs;
use std::time::Duration;

/// Replay the captured machine command cases:
/// retry,
/// ask and stop.
pub fn replay_machine_commands() {
    let fixture: Value = load_fixture("machine-commands.json");
    let container: &str = "capture-container";
    let machine: Machine = Machine {
        container: container.to_owned(),
        units: 1.0,
    };
    for (name, expected) in fixture.as_object().expect("machine case map") {
        let folder: DisposableFolder = DisposableFolder::new("machine-command");
        let scenario: &str = match name.as_str() {
            "inside-transport-retry" => "transport-once",
            "asked-or-nothing-failing" => "success",
            "stop-machine-success" => "success",
            "stop-machine-failure" => "rm-fail",
            other => panic!("unknown machine case {other}"),
        };
        let (mut context, output, sleeper, calls) = test_parts(scenario, folder.path());
        match name.as_str() {
            "inside-transport-retry" => {
                let value: String = context.inside(&machine, "true").expect("inside retry");
                assert_eq!(value, "");
                assert_eq!(sleeper.values(), vec![Duration::from_millis(1_000)]);
            }
            "asked-or-nothing-failing" => {
                let value: String = context.asked_or_nothing(&machine, "refused-script");
                assert_eq!(value, "");
            }
            "stop-machine-success" | "stop-machine-failure" => {
                let identity = folder.path().join("machine-id-capture-container");
                fs::write(identity.as_path(), "identity\n").expect("identity file");
                context
                    .stop_machine(&machine, &identity)
                    .expect("stop machine");
                assert!(!identity.exists(), "{name} identity removed");
            }
            other => panic!("unknown machine case {other}"),
        }
        assert_run_records(
            &output,
            &calls,
            expected,
            container,
            folder.path(),
            name.as_str(),
        );
    }
}

/// Materialize the generated unit files in a disposable folder and compare their bytes.
pub fn generated_unit_files_match_fixture() {
    let fixture: Value = load_fixture("service-proof-runs.json");
    let folder: DisposableFolder = DisposableFolder::new("generated-unit-files");
    for (name, deadline, expected_deadline) in [
        ("service-success", "250ms", "250ms"),
        ("service-units-probe-options", "125ms", "125ms"),
    ] {
        let input: &Value = &fixture[name]["input"];
        let argv: Vec<String> = string_list(&input["argv"]);
        let options = reload_proof_options(argv.as_slice()).expect("proof options");
        assert_eq!(options.probe_deadline, deadline);
        let files: &Value = &fixture[name]["expected"]["files"];
        let target_service: String = desktop_probe_service_unit(expected_deadline);
        let target_unit: String = desktop_probe_target_unit();
        let earlier_unit: String = format!("{}\n", earlier_service_text());
        let record: String = format!("the record of the texts {EARLIER_RELEASE} left\n");
        let entries: [(&str, &str); 4] = [
            (
                "run/user/0/systemd/user/desktop-probe.service",
                target_service.as_str(),
            ),
            (
                "run/user/0/systemd/user/desktop-probe.target",
                target_unit.as_str(),
            ),
            (
                "run/user/0/systemd/user/monochromatic-git-policy-cli@.service",
                earlier_unit.as_str(),
            ),
            (
                "run/user/0/systemd/user/monochromatic-git-policy-cli-worktree-notes/units-the-manager-was-told",
                record.as_str(),
            ),
        ];
        let case_folder = folder.path().join(name);
        for (relative, content) in entries {
            let path = case_folder.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("unit folder");
            }
            fs::write(path.as_path(), content.as_bytes()).expect("unit file");
            let read_back = fs::read_to_string(path.as_path()).expect("unit read back");
            assert_eq!(read_back, content, "{name} materialized unit bytes");
            assert_eq!(
                content,
                files[relative].as_str().expect("fixture file content"),
                "{name} {relative}"
            );
        }
    }
    assert_eq!(INSTALL_MACHINE_UNITS, 200);
}
