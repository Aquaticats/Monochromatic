//! Renting the machine of one try:
//! which providers are asked and in which order,
//! how large the machine is,
//! and the masked log that every attempt leaves.

/// Import the bounded runner that starts `mvm` and gathers what it prints.
use crate::remote_machine_program_runner::{
    CliRemoteMachineProgramRunner,
    RemoteMachineProgramRunner,
};
/// Import the text of the script the rented machine runs.
use crate::remote_try_guest_script::guest_script_with_packages_of;
/// Import the reading of a log,
/// which tells whether the machine reached its end.
use crate::remote_try_log::{
    LogReport,
    log_report_of,
};
/// Import the masking of project names,
/// addresses and account numbers,
/// which every printed or written line goes through.
use crate::remote_try_mask::mask_line;
/// Import the changed package checks the script runs.
use crate::remote_try_package_checks::PackageCheck;
/// Import the step a caller asked for,
/// which decides the size of the machine.
use crate::remote_try_reds::TryStep;
/// Import the file the masked log is written to.
use std::fs::File;
/// Import the write call of that file.
use std::io::Write;

/// The providers asked in order,
/// both allowed by the owner's rule that no try rents Amazon.
const PROVIDERS: [&str; 2] = ["beam", "gcloud"];
/// Seconds one provider is asked before the next one is asked;
/// the scratch script asked each provider twenty seconds so a full one is left quickly.
const PROVIDER_ROOM_WAIT_SECONDS: u32 = 20;
/// Seconds the first provider is finally waited for when all were full;
/// the scratch script waited twenty minutes for room.
const FIRST_PROVIDER_FINAL_WAIT_SECONDS: u32 = 1_200;
/// Bound of one whole provider attempt,
/// in milliseconds;
/// an hour covers the twenty-minute wait and the thirteen-minute whole suite.
const PROVIDER_ATTEMPT_TIMEOUT_MS: i64 = 3_600_000;
/// vCPUs every step but the whole one gets:
/// Clippy over all targets takes about four minutes with them.
const SMALL_VCPUS: u32 = 8;
/// GiB beside them,
/// two for each vCPU,
/// which linking the test program needs.
const SMALL_MEMORY_GIB: u32 = 16;
/// vCPUs the whole step gets:
/// all tests and every Clippy take about thirteen minutes with them.
const WHOLE_VCPUS: u32 = 16;
/// GiB beside them,
/// again two for each vCPU.
const WHOLE_MEMORY_GIB: u32 = 32;

/// The provider attempt that produced the final log.
pub(crate) struct ProviderOutcome {
    /// The provider whose machine finished the try.
    pub(crate) backend: String,
    /// Everything that provider's `mvm` printed.
    pub(crate) log_text: String,
}

/// The machine size and providers one step asks for.
fn size_of(step: &TryStep) -> (u32, u32) {
    return match step {
        TryStep::Whole => (WHOLE_VCPUS, WHOLE_MEMORY_GIB),
        _other => (SMALL_VCPUS, SMALL_MEMORY_GIB),
    };
}

/// Write masked provider output to the log file.
fn write_log(
    path: &str,
    text: &str,
) -> Result<(), String> {
    let mut masked: String = String::new();
    for line in text.split('\n') {
        masked.push_str(mask_line(line).as_str());
        masked.push('\n');
    }
    let mut file: File = File::create(path)
        .map_err(|error| return format!("could not create the log {path}: {error}"))?;
    return file
        .write_all(masked.as_bytes())
        .map_err(|error| return format!("could not write the log {path}: {error}"));
}

/// Build the command arguments for one provider attempt.
fn provider_args_of(
    backend: &str,
    name: &str,
    vcpus: u32,
    memory_gib: u32,
    wait_seconds: u32,
    script: &str,
    commit: Option<&str>,
) -> Vec<String> {
    let mut args: Vec<String> = vec![
        String::from("--backend"),
        backend.to_owned(),
        String::from("run-commit"),
    ];
    if let Some(commit) = commit {
        args.push(String::from("--commit"));
        args.push(commit.to_owned());
    }
    args.extend([
        String::from("--name"),
        name.to_owned(),
        String::from("--quota-wait-seconds"),
        wait_seconds.to_string(),
        String::from("--vcpus"),
        vcpus.to_string(),
        String::from("--memory"),
        memory_gib.to_string(),
        String::from("--"),
        script.to_owned(),
    ]);
    return args;
}

/// Run one provider attempt and answer its full output text.
fn run_provider_attempt(
    backend: &str,
    name: &str,
    vcpus: u32,
    memory_gib: u32,
    wait_seconds: u32,
    script: &str,
    commit: Option<&str>,
) -> String {
    let mvm_args: Vec<String> = provider_args_of(
        backend,
        name,
        vcpus,
        memory_gib,
        wait_seconds,
        script,
        commit,
    );
    let mut runner: CliRemoteMachineProgramRunner = CliRemoteMachineProgramRunner::new();
    let outcome = runner.run_command("mvm", mvm_args.as_slice(), PROVIDER_ATTEMPT_TIMEOUT_MS);
    // What: a program that could not be started or did not end in time says so in the text the caller reads.
    // Why:  without it the person sees no reason for an attempt without an end.
    // In TS: `return problem ? `${stdout}\n${stderr}\n${problem}` : `${stdout}\n${stderr}``
    if let Some(problem) = outcome.problem.as_ref() {
        return format!("{}\n{}\nmvm: {problem:?}", outcome.stdout, outcome.stderr);
    }
    return format!("{}\n{}", outcome.stdout, outcome.stderr);
}

/// Whether a log reached its END line green.
fn reached_end(log_text: &str) -> bool {
    let report: LogReport = log_report_of(log_text);
    return report
        .steps
        .iter()
        .any(|record| return record.name == "END" && record.status == 0);
}

/// The text of one attempt as the log keeps it,
/// behind a line that names its provider.
pub(crate) fn attempt_text_of(
    backend: &str,
    raw: &str,
) -> String {
    return format!("=== attempt at {backend}\n{raw}\n");
}

/// Rent through the providers in order,
/// then wait for the first when all are full.
pub(crate) fn rent_through_providers(
    step: &TryStep,
    package_checks: &[PackageCheck],
    name: &str,
    log_path: &str,
    commit: &str,
    commit_option: Option<&str>,
    notice: Option<&str>,
) -> Result<ProviderOutcome, String> {
    let script: String = guest_script_with_packages_of(step, package_checks);
    // What: every attempt's text stays in the log, each behind a line with its provider.
    // Why:  an attempt that ended early is only understood from its own text,
    // and the next provider's text must not replace it.
    // In TS: `let kept = '';`
    let mut kept: String = format!("COMMIT {commit}\n");
    if let Some(notice) = notice {
        kept.push_str(format!("NOTICE {notice}\n").as_str());
    }
    let (vcpus, memory_gib): (u32, u32) = size_of(step);
    for backend in PROVIDERS {
        let raw: String = run_provider_attempt(
            backend,
            name,
            vcpus,
            memory_gib,
            PROVIDER_ROOM_WAIT_SECONDS,
            script.as_str(),
            commit_option,
        );
        kept.push_str(attempt_text_of(backend, raw.as_str()).as_str());
        write_log(log_path, kept.as_str())?;
        if reached_end(raw.as_str()) {
            return Ok(ProviderOutcome {
                backend: backend.to_owned(),
                log_text: raw,
            });
        }
        let last_lines: Vec<&str> = raw
            .lines()
            .rev()
            .filter(|line| return !line.trim().is_empty())
            .take(2)
            .collect();
        for line in last_lines.iter().rev() {
            println!("  {backend}: {}", mask_line(line));
        }
    }
    let first: &str = PROVIDERS[0];
    let raw: String = run_provider_attempt(
        first,
        name,
        vcpus,
        memory_gib,
        FIRST_PROVIDER_FINAL_WAIT_SECONDS,
        script.as_str(),
        commit_option,
    );
    kept.push_str(attempt_text_of(first, raw.as_str()).as_str());
    write_log(log_path, kept.as_str())?;
    if reached_end(raw.as_str()) {
        return Ok(ProviderOutcome {
            backend: first.to_owned(),
            log_text: raw,
        });
    }
    let last_lines: Vec<&str> = raw
        .lines()
        .rev()
        .filter(|line| return !line.trim().is_empty())
        .take(2)
        .collect();
    for line in last_lines.iter().rev() {
        println!("  {first}: {}", mask_line(line));
    }
    return Err(format!(
        "no provider finished the try, even after waiting for {first}; the whole log is {log_path}"
    ));
}
