//! Runs one direct lost-event case through the library functions and compares
//! its returned value or refusal.

use crate::probe;
use crate::case_folder::CaseFolder;
use crate::support::ReferenceCase;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_lost_events_fixture::{
    DEFAULT_GUEST_NAME,
    JUDGE_BOUND_SECONDS,
};
use git_policy_cli_e2e::check_guest_lost_events_prebuilt_guest_test::{
    GuestTest,
    check_guest_test,
    install_guest_test,
};
use git_policy_cli_e2e::check_guest_lost_events_zed_arms::{
    case_script,
    judge_arguments,
    pull_arm_log,
};
use serde_json::Value;

/// Build one backend target from its recorded kind word.
pub fn target_of(word: &str) -> AdoptionGuestTarget {
    let backend = resolve_guest_backend(Some(word), None)
        .unwrap_or_else(|error| panic!("backend {word} resolves: {}", error.message()));
    return AdoptionGuestTarget::from_backend(backend, "");
}

/// Replace the `<case>` placeholder with one case folder's path.
fn substitute_case(
    text: &str,
    folder: &CaseFolder,
) -> String {
    let case_text: String = folder.path().to_string_lossy().into_owned();
    return text.replace("<case>", case_text.as_str());
}

/// Run one direct case and answer its returned JSON value or refusal.
pub fn run_direct(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) -> Result<Option<Value>, GuestScriptRefusal> {
    let backend_word: &str = test_case.backend.as_deref().unwrap_or("");
    let chosen: GuestChosen = GuestChosen {
        name: test_case
            .chosen_name
            .clone()
            .unwrap_or_else(|| return String::from(DEFAULT_GUEST_NAME)),
        log_dir: folder.logs.to_string_lossy().into_owned(),
    };
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(folder.environment.clone());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let module: &str = test_case.module.as_deref().unwrap_or("");
    let function: &str = test_case.function.as_deref().unwrap_or("");
    if module == "zed-arms.ts" && function == "judgeArguments" {
        return Ok(Some(Value::String(judge_arguments())));
    }
    if module == "zed-arms.ts" && function == "caseScript" {
        let target: AdoptionGuestTarget = target_of(backend_word);
        let script: String = test_case.script.clone().unwrap_or_default();
        let log: String = test_case.log_name.clone().unwrap_or_default();
        let seconds: i64 = test_case.seconds.unwrap_or(JUDGE_BOUND_SECONDS);
        let value: String = case_script(
            &mut runner,
            &target,
            &chosen,
            script.as_str(),
            log.as_str(),
            seconds,
        )?;
        return Ok(Some(Value::String(value)));
    }
    if module == "zed-arms.ts" && function == "pullArmLog" {
        let target: AdoptionGuestTarget = target_of(backend_word);
        let value: String =
            pull_arm_log(&mut runner, &mut prepared, &target, &chosen)?;
        return Ok(Some(Value::String(value)));
    }
    if module == "prebuilt-guest-test.ts" && function == "checkGuestTest" {
        let archive: String =
            substitute_case(test_case.archive.as_deref().unwrap_or(""), folder);
        let directory: String =
            substitute_case(test_case.directory.as_deref().unwrap_or(""), folder);
        let binary: GuestTest =
            check_guest_test(&mut runner, &chosen, archive.as_str(), directory.as_str())?;
        // The digest matches the linked wrapper's SHA-256 of the file.
        let bytes: Vec<u8> =
            std::fs::read(binary.path.as_str()).expect("extracted file is read");
        let actual: String = hexadecimal_of_bytes(&sha256(bytes.as_slice()));
        assert_eq!(binary.digest, actual, "digest matches extracted file");
        let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
        object.insert(String::from("path"), Value::String(binary.path));
        object.insert(String::from("digest"), Value::String(binary.digest));
        return Ok(Some(Value::Object(object)));
    }
    if module == "prebuilt-guest-test.ts" && function == "installGuestTest" {
        let target: AdoptionGuestTarget = target_of(backend_word);
        let binary: GuestTest = GuestTest {
            path: substitute_case(
                test_case.binary_path.as_deref().unwrap_or(""),
                folder,
            ),
            digest: test_case.binary_digest.clone().unwrap_or_default(),
        };
        install_guest_test(&mut runner, &mut prepared, &target, &chosen, &binary)?;
        return Ok(None);
    }
    panic!("unknown direct case {} {module} {function}", test_case.name);
}

/// Compare the normalized outcome of one direct call with the reference.
pub fn check_direct_outcome(
    test_case: &ReferenceCase,
    result: &Result<Option<Value>, GuestScriptRefusal>,
    folder: &CaseFolder,
) {
    if test_case.outcome.ok == Some(true) {
        let value = match result {
            Ok(found) => found,
            Err(error) => panic!("{} returned error {}", test_case.name, error.message()),
        };
        let actual: Option<Value> = value
            .as_ref()
            .map(|found| return probe::normalize_value(found, folder.path()));
        assert_eq!(
            actual.as_ref(),
            test_case.outcome.value.as_ref(),
            "value of {}",
            test_case.name
        );
        return;
    }
    let error = match result {
        Ok(_) => panic!("{} should refuse", test_case.name),
        Err(found) => found,
    };
    let expected = test_case
        .outcome
        .error
        .as_ref()
        .unwrap_or_else(|| panic!("{} has a recorded error", test_case.name));
    assert_eq!(error.name(), expected.name.as_str(), "name of {}", test_case.name);
    assert_eq!(
        probe::normalize(error.message(), folder.path()).as_str(),
        expected.message.as_str(),
        "message of {}",
        test_case.name
    );
}
