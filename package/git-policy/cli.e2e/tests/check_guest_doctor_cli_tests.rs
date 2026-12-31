//! Executable caller controls and TypeScript test terms for the ZFS doctor driver.

use monochromatic_empty_home as _;

mod check_guest_doctor_support;

use check_guest_doctor_support as support;
use serde_json::Value;

/// Return one corpus case by name.
fn named_case(
    document: &Value,
    name: &str,
) -> Value {
    for test_case in support::cases(document) {
        if test_case["input"]["name"].as_str() == Some(name) {
            return test_case.clone();
        }
    }
    panic!("the corpus holds case {name}");
}

/// Run one named case through the built executable and compare its record.
fn replay_named(
    document: &Value,
    name: &str,
) -> Value {
    let test_case: Value = named_case(document, name);
    let actual: Value = support::replay::replay_case_through_binary(&test_case);
    assert_eq!(
        actual,
        test_case["expected"],
        "case {name}\n{}",
        serde_json::to_string_pretty(&actual).expect("actual record serializes")
    );
    return actual;
}

/// Replay the default-log-directory case through the reusable library entry.
#[test]
fn library_replay_keeps_the_default_log_directory_case() {
    let document: Value = support::corpus();
    let test_case: Value = named_case(&document, "destroy-keep-guest-default-log-directory");
    let actual: Value = support::replay::replay_case(&test_case);
    assert_eq!(actual, test_case["expected"]);
    assert!(!support::constants()["greenMarkers"].is_null());
}

/// Replay every captured non-snapshot case through the built executable.
#[test]
fn cli_replays_captured_cases_through_the_executable() {
    let document: Value = support::corpus();
    let mut replayed: usize = 0;
    for test_case in support::cases(&document) {
        let name: &str = support::field(&test_case["input"], "name");
        let uses_default: bool = test_case["input"]["defaultLogDirectory"].as_bool() == Some(true);
        let reaches_build: bool = name.starts_with("build-")
            || matches!(
                name,
                "all-success" | "all-keep-guest-success" | "all-work-failure-destroy-failure"
            );
        if uses_default || reaches_build {
            continue;
        }
        let actual: Value = support::replay::replay_case_through_binary(test_case);
        assert_eq!(
            actual,
            test_case["expected"],
            "case {name}\n{}",
            serde_json::to_string_pretty(&actual).expect("actual record serializes")
        );
        replayed = replayed.saturating_add(1);
    }
    assert!(
        replayed > 0,
        "at least one captured case ran through the binary"
    );
}

/// Check the listing refusals and recipe ordering of the TypeScript test.
#[test]
fn cli_create_listing_failures_report_plain_error_and_ask_recipe_only_when_readable() {
    let document: Value = support::corpus();
    let unreadable: Value = replay_named(&document, "create-listing-unreadable-provider-500");
    assert_eq!(unreadable["exitStatus"].as_i64(), Some(1));
    assert_eq!(unreadable["stdout"].as_str(), Some(""));
    let unreadable_text: &str = unreadable["stderr"].as_str().expect("stderr text");
    assert!(unreadable_text.starts_with(
        "Error: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:\n"
    ));
    assert!(unreadable_text.contains("mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n"));
    assert!(unreadable_text.contains("Run the same call again"));
    assert_eq!(unreadable["calls"].as_array().expect("calls").len(), 1);
    let listed: Value = replay_named(&document, "create-listing-listed");
    assert_eq!(listed["exitStatus"].as_i64(), Some(1));
    assert_eq!(
        listed["stderr"].as_str(),
        Some("Error: a guest named zh-r1 is already listed; name another with --name\n")
    );
    let readable: Value = replay_named(&document, "create-listing-other");
    assert_eq!(readable["exitStatus"].as_i64(), Some(0));
    let recipe_calls: Vec<&Value> = readable["calls"]
        .as_array()
        .expect("calls")
        .iter()
        .filter(|call| return call["program"] == "node")
        .collect();
    assert_eq!(recipe_calls.len(), 1);
    let recipe_args: Vec<String> = support::string_list(&recipe_calls[0]["args"]);
    assert!(recipe_args.contains(&String::from("create")));
    assert!(recipe_args.contains(&String::from("zh-r1")));
}

/// Check the check-home child environment term of the TypeScript test.
#[test]
fn cli_create_with_check_home_gives_children_check_home_and_keeps_account_home_empty() {
    let document: Value = support::corpus();
    let actual: Value = replay_named(&document, "create-check-home");
    assert_eq!(actual["exitStatus"].as_i64(), Some(0));
    assert_eq!(actual["homeTree"], Value::Array(Vec::new()));
    let calls: &Vec<Value> = actual["calls"].as_array().expect("calls");
    assert_eq!(calls.len(), 2);
    let list_env: &Value = &calls[0]["env"];
    assert_eq!(list_env["CHECK_HOME"].as_str(), Some("<case>/check"));
    assert_eq!(list_env["HOME"].as_str(), Some("<case>/check/home"));
    assert_eq!(
        list_env["XDG_RUNTIME_DIR"].as_str(),
        Some("<case>/check/runtime")
    );
    assert_eq!(list_env["TMPDIR"].as_str(), Some("<case>/check/tmp"));
    assert_eq!(list_env["PATH"].as_str(), Some("<case>/bin"));
    assert!(list_env["DBUS_SESSION_BUS_ADDRESS"].is_null());
    let recipe_env: &Value = &calls[1]["env"];
    assert_eq!(recipe_env["HOME"].as_str(), Some("<case>/check/home"));
    let check_tree: &Vec<Value> = actual["checkHomeTree"].as_array().expect("check tree");
    assert!(check_tree.iter().any(|entry| {
        return entry["path"].as_str() == Some("home/.local/share/mvm/vms/zh-r1/shared");
    }));
}

/// Check legacy option scanning,
/// defaults and unknown-step ordering through the CLI.
#[test]
fn cli_preserves_legacy_word_scan_defaults_and_unknown_step_ordering() {
    let document: Value = support::corpus();
    let default_name: Value = replay_named(&document, "destroy-keep-guest-default-name");
    assert_eq!(
        default_name["stdout"].as_str(),
        Some("kept git-policy-doctor-route\n")
    );
    let custom: Value = replay_named(&document, "destroy-keep-guest-custom-name");
    assert_eq!(custom["stdout"].as_str(), Some("kept custom\n"));
    let first_wins: Value = replay_named(&document, "destroy-keep-guest-first-name-wins");
    assert_eq!(first_wins["stdout"].as_str(), Some("kept first\n"));
    let last_word: Value = replay_named(&document, "destroy-keep-guest-last-word-flag");
    assert_eq!(
        last_word["stdout"].as_str(),
        Some("kept git-policy-doctor-route\n")
    );
    let empty_name: Value = replay_named(&document, "destroy-keep-guest-empty-name");
    assert_eq!(empty_name["stdout"].as_str(), Some("kept \n"));
    let help_first: Value = replay_named(&document, "unknown-step-help-first");
    assert_eq!(help_first["exitStatus"].as_i64(), Some(1));
    assert_eq!(
        help_first["stderr"].as_str(),
        Some("Error: unknown step --help; give create, prepare, build, arm, destroy or all\n")
    );
    assert_eq!(help_first["logDirectory"]["mode"].as_i64(), Some(0o700));
    let flag_first: Value = replay_named(&document, "unknown-step-flag-first");
    assert_eq!(
        flag_first["stderr"].as_str(),
        Some("Error: unknown step --name; give create, prepare, build, arm, destroy or all\n")
    );
    let missing_backend: Value = replay_named(&document, "create-missing-backend");
    assert_eq!(
        missing_backend["stderr"].as_str(),
        Some(
            "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those\n"
        )
    );
    assert_eq!(
        missing_backend["logDirectory"]["exists"].as_bool(),
        Some(false)
    );
}

/// Check arm success output,
/// marker rejections and the skip-line rejection.
#[test]
fn cli_arm_prints_the_claim_count_and_refuses_missing_markers_or_skip() {
    let document: Value = support::corpus();
    let green: Value = replay_named(&document, "arm-green-libvirt");
    assert_eq!(green["exitStatus"].as_i64(), Some(0));
    assert_eq!(
        green["stdout"].as_str(),
        Some("doctor route arm passed 32 claim(s)\n")
    );
    assert_eq!(green["stderr"].as_str(), Some(""));
    let files: &Vec<Value> = green["files"].as_array().expect("files");
    let step_file: &Value = files
        .iter()
        .find(|entry| return entry["path"].as_str() == Some("doctor-arm.log.step.sh"))
        .expect("the step script is recorded");
    assert_eq!(step_file["mode"].as_i64(), Some(0o600));
    let script: &str = step_file["content"].as_str().expect("script text");
    assert!(script.contains("export CLI_GIT_ZFS_DOCTOR_GUEST=g1"));
    assert!(script.contains("unshare --mount --propagation private"));
    let missing: Value = replay_named(&document, "arm-missing-markers");
    assert_eq!(missing["exitStatus"].as_i64(), Some(1));
    let missing_text: &str = missing["stderr"].as_str().expect("stderr text");
    assert!(
        missing_text.starts_with("Error: the arm did not print: DOCTOR-GUEST group-two-passes")
    );
    let skip: Value = replay_named(&document, "arm-skip-line");
    assert_eq!(
        skip["stderr"].as_str(),
        Some("Error: the arm printed SKIP inside the guest: its variables did not reach it\n")
    );
}

/// Check that a prepare refusal still destroys and reports a second failure.
#[test]
fn cli_all_reports_multiple_failures_in_order() {
    let document: Value = support::corpus();
    let prepare_failure: Value = replay_named(&document, "all-prepare-failure-destroy");
    assert_eq!(prepare_failure["exitStatus"].as_i64(), Some(1));
    let calls: &Vec<Value> = prepare_failure["calls"].as_array().expect("calls");
    assert_eq!(calls.last().expect("last call")["program"], "node");
    assert_eq!(
        calls.last().expect("last call")["args"][1].as_str(),
        Some("destroy")
    );
    let mut doubled: Value = named_case(&document, "all-prepare-failure-destroy");
    doubled["input"]["answers"]["node"][2]["status"] = Value::from(1);
    let actual: Value = support::replay::replay_case_through_binary(&doubled);
    let stderr_text: &str = actual["stderr"].as_str().expect("stderr text");
    let first_line: &str = "git-policy guest run: destroying 'g1' also failed: GuestDriverError: the guest recipe's destroy step exited 1\n";
    let second_line: &str = "GuestDriverError: the guest recipe's prepare step exited 1\n";
    assert!(stderr_text.starts_with(first_line));
    assert!(stderr_text.contains(second_line));
    assert!(
        stderr_text.find(first_line).expect("first failure line")
            < stderr_text.find(second_line).expect("second failure line")
    );
    let created_refusal: Value = replay_named(&document, "all-create-listed");
    assert_eq!(
        created_refusal["stderr"].as_str(),
        Some(
            "ZFS doctor guest: no guest was destroyed, because this run did not create 'g1'\nError: a guest named g1 is already listed; name another with --name\n"
        )
    );
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/doctor-zfs-route-guest.ts', 'no-such-step']);
/// ```
#[test]
fn cli_refuses_unknown_step_without_a_backend_with_the_missing_backend_message() {
    let scratch: tempfile::TempDir =
        support::fresh_case("guest-zfs-doctor-no-backend-unknown-step-");
    support::prepare_case_directories(scratch.path());
    let logs: std::path::PathBuf = scratch.path().join("logs");
    let argv: Vec<String> = vec![
        String::from("no-such-step"),
        String::from("--name"),
        String::from("guest-a"),
        String::from("--log-dir"),
        logs.to_string_lossy().into_owned(),
    ];
    let environment: Vec<(String, String)> = support::case_environment(scratch.path());
    let outcome = support::cli_runner::run_cli_binary(
        scratch.path(),
        argv.as_slice(),
        environment.as_slice(),
    );
    assert_eq!(outcome.status, 1, "missing backend exit status");
    assert_eq!(outcome.stdout, "", "missing backend stdout");
    assert_eq!(
        outcome.stderr,
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(!logs.exists(), "missing backend leaves no log folder");
}
