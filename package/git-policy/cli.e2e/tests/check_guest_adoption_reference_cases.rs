//! What:
//!  Compares the Rust adoption guest driver and its arm modules against the
//!  committed TypeScript reference corpus case by case.
//! Why:
//!  The corpus is the durable oracle for commands,
//!  logs,
//!  output and rejections.

use monochromatic_empty_home as _;

use git_policy_cli_e2e::check_guest_adoption_fixture;

#[path = "check_guest_adoption_support/check_guest_adoption_case_arm_runner.rs"]
mod arm_runner;
#[path = "check_guest_adoption_support/check_guest_adoption_probe.rs"]
mod probe;
#[path = "check_guest_adoption_support/check_guest_adoption_case_runner.rs"]
mod runner;
#[path = "check_guest_adoption_support/check_guest_adoption_support.rs"]
mod support;

use runner::run_and_check_case;
use support::{
    ReferenceCase,
    read_cases,
};

/// Run the cases whose names one selector picks.
fn run_selected_cases(select: impl Fn(&ReferenceCase) -> bool) -> usize {
    let cases = read_cases();
    let mut count: usize = 0;
    for test_case in &cases {
        if select(test_case) {
            run_and_check_case(test_case);
            count += 1;
        }
    }
    return count;
}

#[test]
fn cli_caller_cases_match_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.entry == "cli"
            && test_case.name != "cli-no-backend"
            && test_case.name != "cli-unknown-backend";
    });
    assert!(count > 0);
}

#[test]
fn cli_refuses_a_run_that_names_no_backend_or_an_unknown_one() {
    let names: [&str; 2] = ["cli-no-backend", "cli-unknown-backend"];
    let count: usize = run_selected_cases(|test_case| {
        return names.contains(&test_case.name.as_str());
    });
    assert_eq!(count, names.len());
}

#[test]
fn direct_arm_cases_match_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.entry == "direct";
    });
    assert!(count > 0);
}

#[test]
fn driver_and_whole_run_cases_match_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.entry == "driver";
    });
    assert!(count > 0);
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/mount-git-worktree-clone-datasets-guest.ts', 'no-such-step']);
/// ```
#[test]
fn cli_refuses_unknown_step_without_a_backend_with_the_missing_backend_message() {
    use std::collections::BTreeMap;
    use std::process::Command;

    let changes: BTreeMap<String, Option<String>> = BTreeMap::new();
    let folder =
        support::CaseFolder::create("adoption-unknown-step-no-backend-", None, &changes, false);
    let logs = folder.path().join("logs");
    let logs_text: String = logs.to_string_lossy().into_owned();
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_adoption"));
    command.args(["no-such-step", "--log-dir", logs_text.as_str()]);
    command.current_dir(folder.path());
    command.env_clear();
    for (name, value) in &folder.environment {
        command.env(name, value);
    }
    let output = command.output().expect("the adoption driver binary starts");
    assert_eq!(output.status.code(), Some(1), "missing backend exit code");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "missing backend stdout"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(!logs.exists(), "missing backend leaves no log folder");
}
