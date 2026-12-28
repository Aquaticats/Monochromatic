//! What:
//!  The verdict of the wrapper release check run on GitHub runners.
//! Why:
//!  The gate job writes the same gate log and exit-status marker a gate unit writes,
//!  and the checks job writes the same check marks a checks script writes.
//!  This module turns those two logs into the answer records `native.gate.verdict` reads,
//!  computes the gate's final status with the same readers,
//!  and prints the verdict in the command's words.

/// Import the podman shadow verdict reader the gate status needs.
use crate::gate_podman_shadow_record::podman_shadow_verdict_lines_of;
/// Import the shells verdict reader the gate status needs.
use crate::gate_shells_record::shells_verdict_lines_of;
/// Import the answer record writers and names.
use crate::gate_verdict_check_answer_names::{
    answers_directory_of,
    named_checks,
};
/// Import the answer record names and one check's answer shape.
use crate::gate_verdict_check_answer_types::{
    CheckAnswer,
    NamedCheck,
};
/// Import the answer record writers for a started and ended verdict.
use crate::gate_verdict_check_answer_write::{
    write_answers_ended,
    write_answers_started,
    write_check_answer_file,
};
/// Import the check verdict line reader printed by the command.
use crate::gate_verdict_check_lines::check_verdict_lines_of;
/// Import the constants the verdict command prints and returns.
use crate::gate_verdict_constants::{
    CHECK_FAILED_EXIT_CODE,
    GATE_EXIT_STATUS_MARKER,
    RECORDED_CHECK_TASKS,
};
/// Import the gate error whose message names a refused verdict.
use crate::gate_verdict_error::NativeGateError;
/// Import the gate log reader the bounded wait polls.
use crate::gate_verdict_log::read_gate_log;
/// Import the bounded verdict wait and its outcome types.
use crate::gate_verdict_wait::{
    StillRunningCheck,
    VerdictNoneReason,
    VerdictOutcome,
    WaitParameters,
    wait_for_gate_verdict,
};
/// Import the check mark and commit readers.
use crate::remote_prepare_gate_script_words::{
    CHECK_END_MARK,
    check_source_name_of,
};
/// Import the mark a checks log uses to name the commit it checked.
use crate::remote_verdict_checks_machine::CHECKS_COMMIT_MARK;
/// Import the checks answer lines and the gate verdict with shells.
use crate::remote_verdict_verdict::{
    checks_answer_lines_of,
    gate_verdict_with_shells_of,
};
/// Import the timed log line reader the checks log is parsed with.
use crate::rented_options_log_lines::timed_lines_of;
/// Import the controls and btrfs skip readers the gate verdict uses.
use crate::rented_options_summary::{
    btrfs_not_run_controls_of,
    pid_namespace_controls_ran,
};
/// Import the wall clock and sleep for the bounded wait.
use std::thread;
/// Import the wall clock and duration types for the bounded wait.
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// One check's last reported status in a checks log.
fn check_statuses_of(checks_text: &str) -> std::collections::BTreeMap<String, String> {
    let mut statuses: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    for line in timed_lines_of(checks_text) {
        let Some(at) = line.text.find(CHECK_END_MARK) else {
            continue;
        };
        let after_mark: &str = &line.text[at + CHECK_END_MARK.len()..];
        let mut words = after_mark.trim().split(' ');
        let Some(name) = words.next() else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let status: String = words.next().unwrap_or("").to_string();
        statuses.insert(name.to_string(), status);
    }
    return statuses;
}

/// The commit a checks log says it checked.
pub fn checks_commit_of(checks_text: &str) -> Option<String> {
    for line in timed_lines_of(checks_text) {
        if let Some((_before, after)) = line.text.split_once(CHECKS_COMMIT_MARK) {
            return Some(after.trim().to_string());
        }
    }
    return None;
}

/// What:
///  `prepare_answers_of` writes the answer records a gate verdict reads.
/// Why:
///  A checks log from another commit or no checks log leaves no start record,
///  which the verdict reads as no checks started and never as green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareAnswersOf({ gateLog, checksLog, commit, deadlineSeconds }): void
/// ```
pub fn prepare_answers_of(
    gate_log_path: &str,
    checks_text: Option<&str>,
    expected_commit: &str,
    checks_deadline_seconds: f64,
) -> Result<(), NativeGateError> {
    let directory: String = answers_directory_of(gate_log_path);
    match std::fs::remove_dir_all(directory.as_str()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the previous answers folder {directory} could not be cleared: {error}"
            )));
        }
    }
    let Some(checks_text) = checks_text else {
        return Ok(());
    };
    if checks_text.is_empty() {
        return Ok(());
    }
    if checks_commit_of(checks_text).as_deref() != Some(expected_commit) {
        return Ok(());
    }
    let mut tasks: Vec<String> = Vec::new();
    for task in RECORDED_CHECK_TASKS {
        tasks.push((*task).to_string());
    }
    let named: Vec<NamedCheck> = named_checks(tasks.as_slice())?;
    write_answers_started(
        directory.as_str(),
        "git-wrapper-release-check",
        "git-wrapper-release-check-ts-checks",
        expected_commit,
        "github-runner",
        named.as_slice(),
    )?;
    let statuses = check_statuses_of(checks_text);
    let answered = checks_answer_lines_of(checks_text, checks_deadline_seconds);
    let mut every_passed: bool = true;
    for (index, check) in named.iter().enumerate() {
        let source_name: String = check_source_name_of(check.task.as_str());
        let status: Option<&String> = statuses.get(source_name.as_str());
        let passed: bool = status.is_some_and(|value| return value == "0");
        if !passed {
            every_passed = false;
        }
        let line: String = answered.lines.get(index + 1).cloned().unwrap_or_default();
        let lines: Vec<String> = if passed { Vec::new() } else { vec![line] };
        write_check_answer_file(
            directory.as_str(),
            check.label.as_str(),
            &CheckAnswer {
                task: check.task.clone(),
                scope: check.label.clone(),
                passed,
                lines,
            },
        )?;
    }
    let status: i64 = if every_passed {
        0
    } else {
        i64::from(CHECK_FAILED_EXIT_CODE)
    };
    write_answers_ended(directory.as_str(), status)?;
    return Ok(());
}

/// What:
///  `gate_final_status_of` returns the gate's status from its log and script exit status.
/// Why:
///  The same readers that judge a rented gate refuse missing controls,
///  missing shadow proof,
///  missing shell versions and unacknowledged btrfs skips here too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateFinalStatusOf({ logText, scriptStatus }): number
/// ```
pub fn gate_final_status_of(
    log_text: &str,
    script_status: i32,
) -> i32 {
    let controls_ran: bool = pid_namespace_controls_ran(log_text);
    let btrfs_unacknowledged: usize = btrfs_not_run_controls_of(log_text).unacknowledged_controls;
    let podman_shadow_accepted: bool = podman_shadow_verdict_lines_of(log_text).1;
    let (_shell_lines, shells_accepted) = shells_verdict_lines_of(log_text);
    return gate_verdict_with_shells_of(
        script_status,
        controls_ran,
        true,
        btrfs_unacknowledged,
        podman_shadow_accepted,
        shells_accepted,
    );
}

/// What:
///  `append_gate_exit_status_to` writes the gate log's final status line.
/// Why:
///  `native.gate.verdict` reads this line as the gate's own answer,
///  and a log without it reads as no verdict at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendGateExitStatusTo({ path, status }): void
/// ```
pub fn append_gate_exit_status_to(
    path: &str,
    status: i32,
) -> Result<(), String> {
    let mut text: String = std::fs::read_to_string(path).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(format!("{GATE_EXIT_STATUS_MARKER}{status}\n").as_str());
    if let Some(parent) = std::path::Path::new(path).parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            return Err(error.to_string());
        }
    }
    return std::fs::write(path, text).map_err(|error| return error.to_string());
}

/// One final verdict request.
pub struct GithubVerdictInput<'a> {
    /// The path of the gate log artifact.
    pub gate_log: &'a str,
    /// The path of the checks log artifact.
    pub checks_log: &'a str,
    /// The commit both jobs checked.
    pub commit: &'a str,
    /// Whether the gate job ended successfully.
    pub gate_result_ok: bool,
    /// Whether the checks job ended successfully.
    pub checks_result_ok: bool,
    /// The checks deadline its marks name for a timeout line.
    pub checks_deadline_seconds: f64,
}

/// The current wall-clock time in milliseconds since the Unix epoch for the wait's clock.
fn now_milliseconds() -> u64 {
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => u64::try_from(duration.as_millis()).unwrap_or(u64::MAX),
        Err(_error) => 0,
    };
}

/// Sleep for the requested milliseconds between two polls of the gate log.
fn sleep_milliseconds(milliseconds: u64) {
    thread::sleep(Duration::from_millis(milliseconds));
}

/// Whether the log holds a line equal to the marker followed by zero,
/// meaning the waiting command exited successfully.
fn exit_status_zero_in(
    log_text: &str,
    marker: &str,
) -> bool {
    return log_text
        .lines()
        .any(|line| return line.trim() == format!("{marker}0"));
}

/// What:
///  `run_github_verdict` prepares the answer records and prints the verdict and check lines.
/// Why:
///  The printed words are `native.gate.verdict`'s own,
///  while the returned status also makes a red gate job or checks job red here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runGithubVerdict(input): number
/// ```
pub fn run_github_verdict(input: &GithubVerdictInput<'_>) -> i32 {
    let checks_text: Option<String> = std::fs::read_to_string(input.checks_log).ok();
    if let Err(error) = prepare_answers_of(
        input.gate_log,
        checks_text.as_deref(),
        input.commit,
        input.checks_deadline_seconds,
    ) {
        eprintln!("{}", error.message());
        return 1;
    }
    let parameters = WaitParameters {
        marker: GATE_EXIT_STATUS_MARKER,
        deadline_milliseconds: 30_000,
        poll_milliseconds: 1_000,
    };
    let mut read_log = read_gate_log;
    let mut wait = sleep_milliseconds;
    let mut now = now_milliseconds;
    let outcome = match wait_for_gate_verdict(
        input.gate_log,
        parameters,
        &mut read_log,
        &mut wait,
        &mut now,
        None::<&mut dyn StillRunningCheck>,
    ) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}", error.message());
            return 1;
        }
    };
    let mut checks_running = |_unit: &str| -> Result<bool, NativeGateError> {
        return Ok(false);
    };
    let checks = match check_verdict_lines_of(input.gate_log, &mut checks_running) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}", error.message());
            return 1;
        }
    };
    let gate_log_text: String = std::fs::read_to_string(input.gate_log).unwrap_or_default();
    match &outcome {
        VerdictOutcome::Verdict {
            lines,
        } => {
            println!("{}", lines.join("\n"));
            for line in &checks.lines {
                println!("{line}");
            }
            let gate_zero: bool =
                exit_status_zero_in(gate_log_text.as_str(), GATE_EXIT_STATUS_MARKER);
            if !checks.every_check_passed {
                return CHECK_FAILED_EXIT_CODE;
            }
            if !input.gate_result_ok || !input.checks_result_ok || !gate_zero {
                return 1;
            }
            return 0;
        }
        VerdictOutcome::NoVerdict {
            reason,
            tail,
        } => {
            match reason {
                VerdictNoneReason::UnitEnded => {
                    println!("unit  stopped without a verdict in {}", input.gate_log);
                }
                VerdictNoneReason::Deadline => {
                    println!("no verdict in {} within 30 s", input.gate_log);
                }
            }
            for line in &checks.lines {
                println!("{line}");
            }
            if !tail.is_empty() {
                println!("{}", tail.join("\n"));
            }
            return 1;
        }
    }
}
