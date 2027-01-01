//! What:
//!  Replay the captured backend log reader cases and backend selection.
//! Why:
//!  Mounted and guest-asking backends must choose their three readers by the backend's folder rule.

use super::fixture_support::{
    fixture,
    fresh_case,
    materialize,
};
use super::runner_support::RecordingRunner;
use super::scenario_support::Scenario;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_e2e::measure_guest_zfs_step_22_detached_step::readers_of_one_run;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

#[test]
pub fn captured_reader_cases_match() {
    let document: Value = fixture("readers.json");
    for case in document["cases"].as_array().expect("reader cases") {
        let name: String = case["name"].as_str().expect("case name").to_owned();
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch: tempfile::TempDir = fresh_case(name.as_str());
        let case_root: PathBuf = scratch.path().to_path_buf();
        let materialized: Value = materialize(input, case_root.as_path());
        let backend_word: String = materialized["backendWord"].as_str().unwrap().to_owned();
        let guest: String = materialized["guest"].as_str().unwrap().to_owned();
        let file_name: String = materialized["file"].as_str().unwrap().to_owned();
        let host_log: String = materialized["hostLog"].as_str().unwrap().to_owned();
        let home: PathBuf = PathBuf::from(materialized["home"].as_str().unwrap());
        let log_dir: PathBuf = PathBuf::from(materialized["logDir"].as_str().unwrap());
        fs::create_dir_all(log_dir.as_path()).expect("log dir");
        let message: &[u8] = b"STEP22 the arm ran\nDONE=0\n";
        let backend: GuestBackend =
            resolve_guest_backend(Some(backend_word.as_str()), None).expect("known backend");
        let shared_path: PathBuf = if backend_word == "libvirt" {
            let shared_dir: PathBuf = home
                .join(".local/share/mvm/vms")
                .join(guest.as_str())
                .join("shared");
            fs::create_dir_all(shared_dir.as_path()).expect("shared dir");
            let path: PathBuf = shared_dir.join(file_name.as_str());
            fs::write(path.as_path(), message).expect("shared log");
            path
        } else {
            let machine_dir: PathBuf = case_root.join("machine-files");
            fs::create_dir_all(machine_dir.as_path()).expect("machine dir");
            let path: PathBuf = machine_dir.join(file_name.as_str());
            fs::write(path.as_path(), message).expect("machine log");
            path
        };
        let scenario: Scenario = Scenario::default();
        let mut runner: RecordingRunner =
            RecordingRunner::new(case_root.clone(), home.clone(), scenario);
        let chosen: GuestChosen = GuestChosen {
            name: guest,
            log_dir: log_dir.to_string_lossy().into_owned(),
        };
        let readers = readers_of_one_run(home.to_string_lossy().as_ref(), &backend);
        let last_line: String = readers
            .last_line(&mut runner, &chosen, file_name.as_str())
            .expect("last line answers");
        let pulled: String = readers
            .pull(&mut runner, &chosen, file_name.as_str(), host_log.as_str())
            .expect("pull answers");
        readers
            .discard(&mut runner, &chosen, file_name.as_str())
            .expect("discard answers");
        assert_eq!(
            Value::String(last_line),
            expected["lastLine"],
            "{name} lastLine"
        );
        assert_eq!(Value::String(pulled), expected["pulled"], "{name} pulled");
        assert_eq!(
            Value::Array(runner.calls.clone()),
            expected["calls"],
            "{name} calls"
        );
        let pulled_path: PathBuf = log_dir.join(file_name.as_str());
        let pulled_value: Value = if pulled_path.exists() {
            Value::String(
                String::from_utf8_lossy(
                    fs::read(pulled_path.as_path())
                        .expect("pulled reads")
                        .as_slice(),
                )
                .into_owned(),
            )
        } else {
            Value::Null
        };
        assert_eq!(pulled_value, expected["pulledFile"], "{name} pulledFile");
        let pull_step_log: PathBuf = log_dir.join(host_log.as_str());
        let pull_step_value: Value = if pull_step_log.exists() {
            Value::String(fs::read_to_string(pull_step_log.as_path()).expect("step log reads"))
        } else {
            Value::Null
        };
        assert_eq!(
            pull_step_value, expected["pullStepLog"],
            "{name} pullStepLog"
        );
        assert_eq!(
            Value::Bool(shared_path.exists()),
            expected["sharedFileExistsAfterDiscard"],
            "{name} sharedFileExistsAfterDiscard"
        );
    }
}

#[test]
pub fn arm_readers_select_the_host_share_or_the_guest_by_backend() {
    let libvirt: GuestBackend = resolve_guest_backend(Some("libvirt"), None).expect("libvirt");
    let ovh: GuestBackend = resolve_guest_backend(Some("ovh"), None).expect("ovh");
    assert!(matches!(
        readers_of_one_run("/home/a", &libvirt),
        git_policy_cli_e2e::measure_guest_zfs_step_22_detached_step::Step22LogReaders::HostShare { .. }
    ));
    assert!(matches!(
        readers_of_one_run("/home/a", &ovh),
        git_policy_cli_e2e::measure_guest_zfs_step_22_detached_step::Step22LogReaders::GuestAsking { .. }
    ));
}
