//! What:
//!  Replays every pure exported behavior captured from the service-manager proof TypeScript group,
//!  including rejected options and boundary text.
//! Why:
//!  The committed corpus locks constants,
//!  generated script lines,
//!  desktop judgements,
//!  install option refusals and the three container-text readers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of cases) expect(actual(testCase.input)).toEqual(testCase.expected);
//! ```

use monochromatic_empty_home as _;

#[path = "service_manager_proof_records_support/mod.rs"]
mod support;

use git_policy_cli_container_tests::service_manager_proof_constants::{
    CONTAINER_GIT,
    CONTAINER_RUNTIME_DIRECTORY,
    CONTAINER_USER,
    EARLIER_NOTES_FOLDER,
    EARLIER_RECORD_FILE,
    EARLIER_RELEASE,
    INSTALL_MACHINE_UNITS,
    INSTALL_NOTES_FOLDER,
    MANAGER_LOG_PATH,
    MEMORY_LIMIT,
    MILLISECONDS_PER_SECOND,
    OLDER_RELEASE,
    READINESS_ATTEMPTS,
    READINESS_PAUSE_MILLISECONDS,
    RELEASE_PATHS,
    WORKTREE_PATHS,
    WORKTREE_ROOT,
};
use git_policy_cli_container_tests::service_manager_proof_desktop::{
    DesktopState,
    describe,
    is_alive,
    reload_duration,
};
use git_policy_cli_container_tests::service_manager_proof_install_answers::{
    counts_of_journal_lines,
    non_empty_lines,
    status_of,
};
use git_policy_cli_container_tests::service_manager_proof_unit_text::earlier_service_text;
use git_policy_cli_container_tests::service_manager_proof_worktrees::{
    starter,
    worktree_script,
};
use serde_json::Value;
use support::{
    load_fixture,
    string_list,
};

/// Read one required string field from a JSON object.
fn text<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read one required boolean field from a JSON object.
fn flag(
    value: &Value,
    key: &str,
) -> bool {
    return value[key]
        .as_bool()
        .unwrap_or_else(|| panic!("field {key} is a boolean"));
}

#[test]
fn replays_constants_scripts_desktop_and_text_readers() {
    let fixture: Value = load_fixture("pure-cases.json");
    let constants: &Value = &fixture["constants"];
    assert_eq!(text(constants, "containerUser"), CONTAINER_USER);
    assert_eq!(
        text(constants, "containerRuntimeDirectory"),
        CONTAINER_RUNTIME_DIRECTORY
    );
    assert_eq!(text(constants, "managerLogPath"), MANAGER_LOG_PATH);
    assert_eq!(text(constants, "containerGit"), CONTAINER_GIT);
    assert_eq!(text(constants, "memoryLimit"), MEMORY_LIMIT);
    assert_eq!(text(constants, "worktreeRoot"), WORKTREE_ROOT);
    assert_eq!(text(constants, "earlierRelease"), EARLIER_RELEASE);
    assert_eq!(text(constants, "earlierNotesFolder"), EARLIER_NOTES_FOLDER);
    assert_eq!(text(constants, "earlierRecordFile"), EARLIER_RECORD_FILE);
    assert_eq!(text(constants, "olderRelease"), OLDER_RELEASE);
    assert_eq!(text(constants, "installNotesFolder"), INSTALL_NOTES_FOLDER);
    assert_eq!(
        constants["readinessAttempts"].as_u64(),
        Some(READINESS_ATTEMPTS)
    );
    assert_eq!(
        constants["readinessPauseMilliseconds"].as_u64(),
        Some(READINESS_PAUSE_MILLISECONDS)
    );
    assert_eq!(
        constants["millisecondsPerSecond"].as_u64(),
        Some(MILLISECONDS_PER_SECOND)
    );
    assert_eq!(
        constants["machineUnits"].as_u64(),
        Some(INSTALL_MACHINE_UNITS)
    );
    assert_eq!(
        text(&constants["releasePaths"], "first"),
        RELEASE_PATHS.first
    );
    assert_eq!(
        text(&constants["releasePaths"], "second"),
        RELEASE_PATHS.second
    );
    assert_eq!(text(&constants["releasePaths"], "seed"), RELEASE_PATHS.seed);
    assert_eq!(
        text(&constants["worktreePaths"], "first"),
        WORKTREE_PATHS.first
    );
    assert_eq!(
        text(&constants["worktreePaths"], "second"),
        WORKTREE_PATHS.second
    );
    assert_eq!(
        text(constants, "earlierServiceText"),
        earlier_service_text()
    );

    for entry in fixture["worktreeScripts"]
        .as_array()
        .expect("worktree scripts")
    {
        let input: &Value = &entry["input"];
        let actual: String = worktree_script(
            text(input, "root"),
            text(input, "first"),
            text(input, "second"),
            text(input, "git"),
            text(input, "user"),
        );
        assert_eq!(actual, text(entry, "expected"), "{}", text(entry, "name"));
    }
    for entry in fixture["starters"].as_array().expect("starters") {
        let input: &Value = &entry["input"];
        let actual: String = starter(
            text(input, "release"),
            text(input, "worktree"),
            text(input, "change"),
        );
        assert_eq!(actual, text(entry, "expected"), "{}", text(entry, "name"));
    }
    for entry in fixture["desktopStates"].as_array().expect("desktop states") {
        let state = DesktopState {
            service: text(&entry["input"], "service").to_owned(),
            target: text(&entry["input"], "target").to_owned(),
            owner: text(&entry["input"], "owner").to_owned(),
        };
        assert_eq!(
            describe(&state),
            text(&entry["expected"], "described"),
            "{}",
            text(entry, "name")
        );
        assert_eq!(
            is_alive(&state),
            flag(&entry["expected"], "alive"),
            "{}",
            text(entry, "name")
        );
    }
    for entry in fixture["reloadDurationCases"]
        .as_array()
        .expect("reload duration cases")
    {
        assert_eq!(
            reload_duration(text(entry, "input")),
            text(entry, "expected")
        );
    }
    for entry in fixture["statusCases"].as_array().expect("status cases") {
        assert_eq!(
            status_of(text(entry, "input")),
            entry["expected"].as_f64().expect("status number")
        );
    }
    for entry in fixture["nonEmptyLinesCases"]
        .as_array()
        .expect("non-empty line cases")
    {
        assert_eq!(
            non_empty_lines(text(entry, "input")),
            string_list(&entry["expected"])
        );
    }
    for entry in fixture["journalCountsCases"]
        .as_array()
        .expect("journal count cases")
    {
        let counts = counts_of_journal_lines(text(entry, "input"));
        assert_eq!(
            counts.starts as u64,
            entry["expected"]["starts"].as_u64().expect("starts")
        );
        assert_eq!(
            counts.exec_failures as u64,
            entry["expected"]["execFailures"]
                .as_u64()
                .expect("exec failures")
        );
        assert_eq!(
            counts.limits as u64,
            entry["expected"]["limits"].as_u64().expect("limits")
        );
    }
    for entry in fixture["transportCases"]
        .as_array()
        .expect("transport cases")
    {
        assert_eq!(
            git_policy_cli_container_tests::service_manager_proof_context::is_transport_failure(
                text(entry, "input")
            ),
            flag(entry, "expected")
        );
    }
    let earlier: &str = earlier_service_text();
    let earlier_program: String = format!(
        "ExecStart={CONTAINER_RUNTIME_DIRECTORY}/systemd/user/{EARLIER_NOTES_FOLDER}/service-program monochromatic-git-policy-cli service run"
    );
    let this_program: String =
        format!("{CONTAINER_RUNTIME_DIRECTORY}/monochromatic-git-policy-cli-bin");
    let checks: [(&str, bool); 3] = [
        (
            "names-earlier-program",
            earlier.contains(earlier_program.as_str()) && !earlier.contains(this_program.as_str()),
        ),
        (
            "fills-placeholders",
            !earlier.contains("@SERVICE_BINARY@")
                && !earlier.contains("@GIT@")
                && !earlier.contains("@STOP_TIMEOUT_SECONDS@")
                && earlier.contains("--git /usr/bin/git")
                && earlier.contains("TimeoutStopSec=30"),
        ),
        (
            "has-sections",
            earlier.contains("[Unit]")
                && earlier.contains("[Service]")
                && earlier.contains("Requires=monochromatic-git-policy-cli@%i.socket"),
        ),
    ];
    for entry in fixture["earlierUnitChecks"]
        .as_array()
        .expect("earlier unit checks")
    {
        let name: &str = text(entry, "name");
        let actual: bool = checks
            .iter()
            .find(|(check_name, _value)| return *check_name == name)
            .map(|(_check_name, value)| return *value)
            .expect("known check name");
        assert_eq!(actual, flag(entry, "expected"), "{name}");
    }
}
