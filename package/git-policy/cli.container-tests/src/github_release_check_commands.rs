//! What:
//!  The work of the GitHub release check's runner command line.
//! Why:
//!  The binary keeps only its option parser,
//!  and every shell-free step and log reader is tested through the library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runPrepareCommand(...), runGateCommand(...), runChecksCommand(...), runMergeChecksCommand(...)
//! ```

/// Import the podman shadow verdict reader printed in the gate job log.
use crate::gate_podman_shadow_record::podman_shadow_verdict_lines_of;
/// Import the shells verdict reader printed in the gate job log.
use crate::gate_shells_record::shells_verdict_lines_of;
/// Import the split checks helpers.
use crate::github_release_check_checks::{
    checks_tasks_of_part,
    write_merged_checks,
};
/// Import the checker that compares the gate shares and builds their one gate log.
use crate::github_release_check_shares::{
    ShareGateCheck,
    check_gate_shares,
};
/// Import the gate verdict helpers.
use crate::github_release_check_verdict::{
    GithubVerdictInput,
    append_gate_exit_status_to,
    gate_final_status_of,
    gate_final_status_without_controls_of,
    run_github_verdict,
};
/// Import the line a prepared runner must print.
use crate::remote_prepare_gate_prepare_script::GATE_PREPARATION_ALREADY_LINE;
/// Import the script builders for the gate and checks jobs on a runner.
use crate::remote_prepare_gate_runner_scripts::{
    checks_script_on_a_runner_for_tasks_of,
    gate_script_on_a_runner_with_suite_partition_of,
    gate_script_on_a_runner_without_suite_of,
};
/// Import the pins and runner preparation script builder.
use crate::remote_prepare_machine_pins::repository_rented_machine_pins;
/// Import the runner preparation script builder.
use crate::remote_prepare_runner_prepare_script::runner_prepare_script_of;
/// Import the step report reader.
use crate::remote_prepare_steps_beside_each_other::step_report_lines_of;
/// Import the rented log paths.
use crate::remote_verdict_script_constants::{
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
    RENTED_MACHINE_ROOT,
};
/// Import the summary readers.
use crate::rented_options_summary::{
    btrfs_not_run_verdict_lines_of,
    not_run_control_lines_of,
    pid_namespace_control_lines_of,
    stage_lines_of,
};
/// Import the shell quote helper.
use git_policy_rented_try::rented_commit_shell_quote::shell_quote;
/// Import the borrowed filesystem path type for the log checks.
use std::path::Path;
/// Import the command runner used to run a generated shell script.
use std::process::Command;

/// Run one shell script through bash with its whole output kept in a stream log.
fn run_shell_script(
    script: &str,
    script_path: &str,
    stream_log: &str,
) -> i32 {
    if let Some(parent) = Path::new(script_path).parent() {
        let _made = std::fs::create_dir_all(parent);
    }
    if let Err(error) = std::fs::write(script_path, script) {
        eprintln!("the script {script_path} could not be written: {error}");
        return 1;
    }
    let line: String = format!(
        "bash {} 2>&1 | tee {}",
        shell_quote(script_path),
        shell_quote(stream_log)
    );
    return match Command::new("bash")
        .args(["-o", "pipefail", "-c", line.as_str()])
        .status()
    {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            eprintln!("bash could not run {script_path}: {error}");
            1
        }
    };
}

/// Print the gate job log summary lines and the proof lines the gate wrote.
fn print_gate_report() {
    let log_text: String = std::fs::read_to_string(RENTED_GATE_LOG).unwrap_or_default();
    let samples_text: String =
        std::fs::read_to_string(RENTED_GATE_SAMPLES_FILE).unwrap_or_default();
    let timeline_text: String = std::fs::read_to_string(RENTED_GATE_TIMELINE).unwrap_or_default();
    for line in stage_lines_of(
        log_text.as_str(),
        samples_text.as_str(),
        timeline_text.as_str(),
    ) {
        println!("{line}");
    }
    for line in step_report_lines_of(timeline_text.as_str()) {
        println!("{line}");
    }
    for line in pid_namespace_control_lines_of(log_text.as_str()) {
        println!("{line}");
    }
    for line in not_run_control_lines_of(log_text.as_str()) {
        println!("{line}");
    }
    for line in btrfs_not_run_verdict_lines_of(log_text.as_str()) {
        println!("{line}");
    }
    let (shadow_lines, _accepted) = podman_shadow_verdict_lines_of(log_text.as_str());
    for line in shadow_lines {
        println!("{line}");
    }
    let (shell_lines, _shells_accepted) = shells_verdict_lines_of(log_text.as_str());
    for line in shell_lines {
        println!("{line}");
    }
}

/// Prepare one runner for the release check and answer its exit status.
pub fn run_prepare_command(
    workspace: &str,
    ready_program: Option<&str>,
    account: &str,
) -> i32 {
    let pins = match repository_rented_machine_pins() {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}", error.message());
            return 1;
        }
    };
    let script: String = runner_prepare_script_of(&pins, workspace, ready_program, account);
    let _made = std::fs::create_dir_all(RENTED_MACHINE_ROOT);
    let status: i32 = run_shell_script(
        script.as_str(),
        format!("{RENTED_MACHINE_ROOT}/github-release-prepare.sh").as_str(),
        format!("{RENTED_MACHINE_ROOT}/prepare.log").as_str(),
    );
    if status == 0 {
        let prepare_log: String =
            std::fs::read_to_string(format!("{RENTED_MACHINE_ROOT}/prepare.log"))
                .unwrap_or_default();
        if !prepare_log.contains(GATE_PREPARATION_ALREADY_LINE) {
            eprintln!("the runner preparation ended without its gate-pieces line");
            return 1;
        }
    }
    return status;
}

/// Run one gate job and answer its final status.
pub fn run_gate_command(
    ready_program: &str,
    suite_partition: Option<&str>,
    without_suite: bool,
    account: &str,
) -> i32 {
    let script: String = if without_suite && suite_partition.is_none() {
        gate_script_on_a_runner_without_suite_of(Some(ready_program), account)
    } else {
        gate_script_on_a_runner_with_suite_partition_of(
            Some(ready_program),
            account,
            suite_partition,
        )
    };
    let script_status: i32 = run_shell_script(
        script.as_str(),
        format!("{RENTED_MACHINE_ROOT}/github-release-gate.sh").as_str(),
        format!("{RENTED_MACHINE_ROOT}/rented-gate-stream.log").as_str(),
    );
    let log_text: String = std::fs::read_to_string(RENTED_GATE_LOG).unwrap_or_default();
    let final_status: i32 = if suite_partition.is_some() {
        gate_final_status_without_controls_of(log_text.as_str(), script_status)
    } else {
        gate_final_status_of(log_text.as_str(), script_status)
    };
    if let Err(error) = append_gate_exit_status_to(RENTED_GATE_LOG, final_status) {
        eprintln!("the gate exit status could not be written: {error}");
        return 1;
    }
    print_gate_report();
    return final_status;
}

/// Check every gate share,
/// print the faults and write the merged gate log.
pub fn run_check_shares_command(
    share_count: usize,
    shares_dir: &str,
    gate_log: &str,
) -> i32 {
    let checked: ShareGateCheck = check_gate_shares(share_count, shares_dir);
    for problem in &checked.problems {
        println!("error {problem}");
    }
    if let Some(parent) = Path::new(gate_log).parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        eprintln!("the gate log folder could not be made: {error}");
        return 1;
    }
    if let Err(error) = std::fs::write(gate_log, checked.log_text.as_str()) {
        eprintln!("the merged gate log {gate_log} could not be written: {error}");
        return 1;
    }
    return checked.status;
}

/// Run one checks part and answer its status.
pub fn run_checks_command(
    commit: &str,
    checks_deadline_seconds: u64,
    part: usize,
    part_count: usize,
    account: &str,
) -> i32 {
    let tasks = match checks_tasks_of_part(part, part_count) {
        Ok(found) => found,
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let script: String = checks_script_on_a_runner_for_tasks_of(
        checks_deadline_seconds,
        commit,
        account,
        tasks.as_slice(),
    );
    let status: i32 = run_shell_script(
        script.as_str(),
        format!("{RENTED_MACHINE_ROOT}/github-release-checks.sh").as_str(),
        format!("{RENTED_MACHINE_ROOT}/rented-checks-stream.log").as_str(),
    );
    let timeline_text: String = std::fs::read_to_string(RENTED_GATE_TIMELINE).unwrap_or_default();
    for line in step_report_lines_of(timeline_text.as_str()) {
        println!("{line}");
    }
    if !Path::new(RENTED_GATE_CHECKS_LOG).is_file() {
        eprintln!("the checks script ended without writing {RENTED_GATE_CHECKS_LOG}");
        return 1;
    }
    return status;
}

/// Merge every checks part log and answer the command's status.
pub fn run_merge_checks_command(
    part_count: usize,
    parts_dir: &str,
    commit: &str,
    checks_log: &str,
) -> i32 {
    return write_merged_checks(part_count, parts_dir, commit, checks_log);
}

/// Print the final verdict from the uploaded gate and checks logs.
pub fn run_verdict_command(
    gate_log: &str,
    checks_log: &str,
    commit: &str,
    gate_result: &str,
    checks_result: &str,
    checks_deadline_seconds: f64,
) -> i32 {
    return run_github_verdict(&GithubVerdictInput {
        gate_log,
        checks_log,
        commit,
        gate_result_ok: gate_result == "success",
        checks_result_ok: checks_result == "success",
        checks_deadline_seconds,
    });
}
