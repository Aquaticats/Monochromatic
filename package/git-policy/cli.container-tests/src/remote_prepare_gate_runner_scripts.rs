//! What:
//!  The gate and checks scripts a GitHub runner runs already holding its checkout.
//! Why:
//!  On a runner the workflow checkout is the tree,
//!  so these scripts share the rented gate scripts' step lines and omit only the archive fetch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateScriptOnARunnerOf({ readyProgram }), checksScriptOnARunnerOf({ checksDeadlineSeconds, commit })
//! ```

/// Import the folder the build contexts live in.
use crate::image_retention_scratch::NATIVE_SCRATCH_RELATIVE_PATH;
/// Import the sampler,
/// marks and check-start lines.
use crate::remote_prepare_gate_check_lines::{
    checks_start_lines_for_tasks_of,
    mark_line_of,
    sampler_lines_of,
};
/// Import the gate program lines.
use crate::remote_prepare_gate_program_lines::gate_program_lines_of;
/// Import the gate script words and helpers.
use crate::remote_prepare_gate_script_words::{
    CHECK_END_MARK,
    GATE_END_MARK,
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    STAMP_FILTER,
    check_source_name_of,
    line_as_the_account,
};
/// Import the crate fetch and PATH lines shared with the rented gate scripts.
use crate::remote_prepare_gate_scripts::{
    check_crates_lines_of,
    gate_path_export,
};
/// Import the podman shadow proof lines.
use crate::remote_prepare_podman_shadow_lines::podman_shadow_record_lines_of;
/// Import the runner account line rewriting helper.
use crate::remote_prepare_runner_prepare_script::{
    line_for_runner_account_of,
    runner_account_home_of,
};
/// Import the step functions.
use crate::remote_prepare_steps_beside_each_other::{
    step_beside_lines_of,
    step_function_lines_of,
    step_here_lines_of,
    step_wait_line_of,
};
/// Import the program start mark.
use crate::remote_ready_program_delivery::PROGRAM_START_MARK;
/// Import the checks commit mark.
use crate::remote_verdict_checks_machine::CHECKS_COMMIT_MARK;
/// Import the path of the test list a share writes.
use crate::remote_verdict_script_constants::RENTED_GATE_TEST_LIST;
/// Import the account home and machine root.
use git_policy_rented_try::remote_prepare_downloaded_release_constants::{
    RENTED_ACCOUNT_HOME,
    RENTED_MACHINE_ROOT,
};
/// Import the paths.
use git_policy_rented_try::remote_prepare_machine_constants::{
    RENTED_CRATE_DIR,
    RENTED_REPOSITORY_DIR,
};
/// Import shell quoting.
use git_policy_rented_try::rented_commit_shell_quote::shell_quote;

/// What:
///  `gate_script_on_a_runner_of` returns the gate script of a runner whose checkout is already in place.
/// Why:
///  Its container stages and PID-namespace controls are the rented gate's own stages,
///  and its gate program is the copy the runner prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateScriptOnARunnerOf(readyProgram): string
/// ```
pub fn gate_script_on_a_runner_of(
    ready_program: Option<&str>,
    account: &str,
) -> String {
    return gate_script_on_a_runner_with_choices_of(ready_program, account, None, false);
}

/// What:
///  `gate_script_on_a_runner_with_suite_partition_of` returns the gate script of one suite share.
/// Why:
///  The share runs the image stages and its suite partition,
///  and skips the PID-namespace controls and Clippy that one other job runs once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateScriptOnARunnerWithSuitePartitionOf(readyProgram, account, suitePartition): string
/// ```
pub fn gate_script_on_a_runner_with_suite_partition_of(
    ready_program: Option<&str>,
    account: &str,
    suite_partition: Option<&str>,
) -> String {
    return gate_script_on_a_runner_with_choices_of(ready_program, account, suite_partition, false);
}

/// What:
///  `gate_script_on_a_runner_without_suite_of` returns the script of the job that runs the once-only stages.
/// Why:
///  The PID-namespace controls and Clippy run in one job beside the shares,
///  not in every share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateScriptOnARunnerWithoutSuiteOf(readyProgram, account): string
/// ```
pub fn gate_script_on_a_runner_without_suite_of(
    ready_program: Option<&str>,
    account: &str,
) -> String {
    return gate_script_on_a_runner_with_choices_of(ready_program, account, None, true);
}

/// Build the gate script with the chosen suite stage and the stages run once elsewhere skipped.
fn gate_script_on_a_runner_with_choices_of(
    ready_program: Option<&str>,
    account: &str,
    suite_partition: Option<&str>,
    without_suite: bool,
) -> String {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("set -o pipefail"),
        String::from("export CONTAINER_LIMIT_DISK_WEIGHT=off"),
        String::from("export GATE_BUILD_NETWORK_HOST=1"),
        format!("export HOME={RENTED_ACCOUNT_HOME}"),
        format!("export GIT_POLICY_MACHINE_ACCOUNT={account}"),
        format!(
            "export GIT_POLICY_MACHINE_HOME={}",
            runner_account_home_of(account)
        ),
        format!("export CARGO_HOME={RENTED_ACCOUNT_HOME}/.cargo"),
        format!("export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
        gate_path_export(),
        String::from("ulimit -n \"$(ulimit -Hn)\""),
        format!(": > {RENTED_GATE_LOG}"),
    ];
    lines.extend(step_function_lines_of("the-gate-script"));
    lines.push(mark_line_of("repository-ready"));
    lines.push(mark_line_of("install-start"));
    let mut fetch: Vec<String> = vec![format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR))];
    fetch.extend(check_crates_lines_of());
    fetch.extend(vec![
        format!("cd {}", shell_quote(RENTED_CRATE_DIR)),
        line_as_the_account("cargo fetch --locked"),
        line_as_the_account("cargo fetch --locked --manifest-path ../cli.fuzz/Cargo.toml"),
    ]);
    lines.extend(step_beside_lines_of("cargo-fetch", fetch));
    lines.extend(step_beside_lines_of(
        "podman-shadow-proof",
        podman_shadow_record_lines_of(RENTED_GATE_LOG),
    ));
    lines.extend(step_beside_lines_of(
        "shells-record",
        crate::gate_shells_record::shells_record_lines_of(RENTED_GATE_LOG),
    ));
    lines.push(format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR)));
    lines.extend(step_here_lines_of(
        "pnpm-install",
        vec![line_as_the_account("pnpm install --frozen-lockfile")],
    ));
    lines.extend(step_here_lines_of(
        "build-context-folder",
        vec![line_as_the_account(&format!(
            "mkdir --parents {NATIVE_SCRATCH_RELATIVE_PATH}"
        ))],
    ));
    lines.push(step_wait_line_of("cargo-fetch"));
    lines.push(step_wait_line_of("podman-shadow-proof"));
    lines.push(step_wait_line_of("shells-record"));
    lines.push(mark_line_of("install-end"));
    lines.extend(sampler_lines_of());
    lines.extend(vec![
        format!("cd {}", shell_quote(RENTED_CRATE_DIR)),
        mark_line_of(PROGRAM_START_MARK),
    ]);
    lines.extend(gate_program_lines_of(ready_program, RENTED_GATE_LOG));
    let gate_call: String = match (suite_partition, without_suite) {
        (Some(partition), _) => format!(
            "\"$gate_program\" --without-pid-namespace-controls --without-clippy --suite-partition {} --suite-test-list-file {} 2>&1",
            shell_quote(partition),
            shell_quote(RENTED_GATE_TEST_LIST)
        ),
        (None, true) => String::from("\"$gate_program\" --without-suite 2>&1"),
        (None, false) => String::from("\"$gate_program\" 2>&1"),
    };
    lines.extend(vec![
        mark_line_of("gate-start"),
        String::from("set +e"),
        format!(
            "cd {} && {gate_call} | {STAMP_FILTER} | tee --append {RENTED_GATE_LOG}",
            shell_quote(RENTED_CRATE_DIR)
        ),
        String::from("gate_status=$?"),
        String::from("set -e"),
        format!(
            "printf '%s %s%s\\n' \"$(date +%s)\" '{GATE_END_MARK}' \"$gate_status\" | tee --append {RENTED_GATE_LOG}"
        ),
        mark_line_of("gate-status"),
        format!(
            "printf '%s\\n' \"$gate_status\" > {RENTED_MACHINE_ROOT}/rented-gate-status"
        ),
        String::from("exit \"$gate_status\""),
        String::new(),
    ]);
    let converted: Vec<String> = lines
        .into_iter()
        .map(|line| return line_for_runner_account_of(line.as_str(), account))
        .collect();
    return format!("{}\n", converted.join("\n"));
}

/// What:
///  `checks_script_on_a_runner_of` returns the checks script of a runner whose checkout is already in place.
/// Why:
///  It runs the same recorded checks as the rented machine beside a gate,
///  records the commit it checked and reads back every check's own mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksScriptOnARunnerOf(checksDeadlineSeconds, commit): string
/// ```
pub fn checks_script_on_a_runner_of(
    checks_deadline_seconds: u64,
    commit: &str,
    account: &str,
) -> String {
    return checks_script_on_a_runner_for_tasks_of(
        checks_deadline_seconds,
        commit,
        account,
        crate::remote_prepare_gate_script_words::RENTED_GATE_CHECK_TASKS,
    );
}

/// What:
///  `checks_script_on_a_runner_for_tasks_of` returns the checks script for one part of the recorded checks.
/// Why:
///  two GitHub checks jobs each run part of the checks on a machine of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksScriptOnARunnerForTasksOf(checksDeadlineSeconds, commit, account, tasks): string
/// ```
pub fn checks_script_on_a_runner_for_tasks_of(
    checks_deadline_seconds: u64,
    commit: &str,
    account: &str,
    tasks: &[&str],
) -> String {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("export CONTAINER_LIMIT_DISK_WEIGHT=off"),
        String::from("export GATE_BUILD_NETWORK_HOST=1"),
        format!("export HOME={RENTED_ACCOUNT_HOME}"),
        format!("export GIT_POLICY_MACHINE_ACCOUNT={account}"),
        format!(
            "export GIT_POLICY_MACHINE_HOME={}",
            runner_account_home_of(account)
        ),
        format!("export CARGO_HOME={RENTED_ACCOUNT_HOME}/.cargo"),
        format!("export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
        String::from("ulimit -n \"$(ulimit -Hn)\""),
        gate_path_export(),
        format!(": > {RENTED_GATE_CHECKS_LOG}"),
    ];
    lines.extend(step_function_lines_of("the-checks-script"));
    lines.push(mark_line_of("repository-ready"));
    lines.push(mark_line_of("install-start"));
    let mut fetch: Vec<String> = vec![format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR))];
    fetch.extend(check_crates_lines_of());
    lines.extend(step_beside_lines_of("cargo-fetch", fetch));
    lines.extend(step_beside_lines_of(
        "podman-shadow-proof",
        podman_shadow_record_lines_of(RENTED_GATE_CHECKS_LOG),
    ));
    lines.push(format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR)));
    lines.extend(step_here_lines_of(
        "pnpm-install",
        vec![line_as_the_account("pnpm install --frozen-lockfile")],
    ));
    lines.push(step_wait_line_of("cargo-fetch"));
    lines.push(step_wait_line_of("podman-shadow-proof"));
    lines.push(mark_line_of("install-end"));
    lines.push(mark_line_of("checks-start"));
    lines.extend(checks_start_lines_for_tasks_of(
        "checks_process",
        checks_deadline_seconds,
        tasks,
    ));
    lines.push(format!(
        "printf '%s {CHECKS_COMMIT_MARK} %s\\n' \"$(date +%s)\" {} >> {RENTED_GATE_CHECKS_LOG}",
        shell_quote(commit)
    ));
    lines.extend(vec![
        String::from("for checks_pid in $checks_process; do wait \"$checks_pid\" || true; done"),
        String::from("checks_failed=0"),
    ]);
    for &task in tasks {
        let source_name: String = check_source_name_of(task);
        lines.push(format!(
            "if ! grep --quiet ' {CHECK_END_MARK} {source_name} 0$' {RENTED_GATE_CHECKS_LOG}; then checks_failed=1; fi"
        ));
    }
    lines.extend(vec![
        mark_line_of("checks-end"),
        String::from("exit \"$checks_failed\""),
    ]);
    let converted: Vec<String> = lines
        .into_iter()
        .map(|line| return line_for_runner_account_of(line.as_str(), account))
        .collect();
    return format!("{}\n", converted.join("\n"));
}
