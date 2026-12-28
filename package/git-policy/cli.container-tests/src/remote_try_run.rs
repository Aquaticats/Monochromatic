//! One whole try call:
//! check the worktree and name,
//! wait for the pushed commit,
//! rent through the providers with room,
//! judge the log and print the short report.

use crate::remote_machine_program_runner::{
    CliRemoteMachineProgramRunner,
    RemoteMachineProgramRunner,
};
use crate::remote_try_guest_script::guest_script_of;
use crate::remote_try_log::{
    LogReport,
    StepRecord,
    first_message_lines,
    log_report_of,
};
use crate::remote_try_mask::mask_line;
use crate::remote_try_reds::{
    MESSAGE_LINES_IN_OUTPUT,
    RED_ONLY_ON_A_BARE_MACHINE,
    RedEntry,
    TryStep,
    entry_of,
    name_refusal,
    red_entries_of,
    try_step_of,
    try_verdict_of,
    uncommitted_names_of,
    uncommitted_refusal,
};
use crate::rented_commit_git_query::{
    GitQueries,
    PlainGit,
};
use crate::rented_commit_published::{
    RemoteRefsAnswer,
    head_commit_of,
    is_published_at_remote_of,
    remote_refs_of,
};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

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
/// Seconds the call waits for the pushed commit to reach origin;
/// the scratch script waited ten minutes for the push.
const ORIGIN_WAIT_SECONDS: u64 = 600;
/// Seconds between two origin questions;
/// the scratch script asked every four seconds.
const ORIGIN_POLL_SECONDS: u64 = 4;
/// vCPUs compile,
/// tests and siblings ask for,
/// as the scratch script did.
const SMALL_VCPUS: u32 = 8;
/// GiB compile,
/// tests and siblings ask for,
/// as the scratch script did.
const SMALL_MEMORY_GIB: u32 = 16;
/// vCPUs whole asks for,
/// as the scratch script did.
const WHOLE_VCPUS: u32 = 16;
/// GiB whole asks for,
/// as the scratch script did.
const WHOLE_MEMORY_GIB: u32 = 32;

/// The provider attempt that produced the final log.
struct ProviderOutcome {
    backend: String,
    log_text: String,
}

/// The machine size and providers one step asks for.
fn size_of(step: &TryStep) -> (u32, u32) {
    return match step {
        TryStep::Whole => (WHOLE_VCPUS, WHOLE_MEMORY_GIB),
        _other => (SMALL_VCPUS, SMALL_MEMORY_GIB),
    };
}

/// The step word and filters,
/// printed as the request.
fn request_words_of(step: &TryStep) -> String {
    return match step {
        TryStep::Compile => String::from("compile"),
        TryStep::Siblings => String::from("siblings"),
        TryStep::Whole => String::from("whole"),
        TryStep::Tests(words) => format!("tests {}", words.join(" ")),
    };
}

/// The log file name for one step,
/// stamped with the current epoch second and process id.
fn log_path_of(
    log_dir: &Path,
    step: &TryStep,
) -> String {
    let step_word: &str = match step {
        TryStep::Compile => "compile",
        TryStep::Siblings => "siblings",
        TryStep::Whole => "whole",
        TryStep::Tests(_words) => "tests",
    };
    let seconds: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|span| return span.as_secs())
        .unwrap_or(0);
    let process_id: u32 = std::process::id();
    return log_dir
        .join(format!("try-{step_word}-{seconds}-{process_id}.log"))
        .to_string_lossy()
        .into_owned();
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
) -> Vec<String> {
    return vec![
        String::from("--backend"),
        backend.to_owned(),
        String::from("run-commit"),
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
    ];
}

/// Run one provider attempt and answer its full output text.
fn run_provider_attempt(
    backend: &str,
    name: &str,
    vcpus: u32,
    memory_gib: u32,
    wait_seconds: u32,
    script: &str,
) -> String {
    let mvm_args: Vec<String> =
        provider_args_of(backend, name, vcpus, memory_gib, wait_seconds, script);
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

/// Rent through the providers in order,
/// then wait for the first when all are full.
fn rent_through_providers(
    step: &TryStep,
    name: &str,
    log_path: &str,
) -> Result<ProviderOutcome, String> {
    let script: String = guest_script_of(step);
    let (vcpus, memory_gib): (u32, u32) = size_of(step);
    for backend in PROVIDERS {
        let raw: String = run_provider_attempt(
            backend,
            name,
            vcpus,
            memory_gib,
            PROVIDER_ROOM_WAIT_SECONDS,
            script.as_str(),
        );
        write_log(log_path, raw.as_str())?;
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
    );
    write_log(log_path, raw.as_str())?;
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

/// Refuse an unclean worktree or a too-long name before any provider is asked.
fn check_request(
    worktree: &str,
    name: &str,
) -> Result<(), String> {
    if let Some(refusal) = name_refusal(name) {
        return Err(refusal);
    }
    let git: PlainGit = PlainGit::new();
    let status = git.query(
        worktree,
        &["status", "--porcelain=v1", "--untracked-files=normal"],
    );
    if status.status != 0 {
        return Err(format!(
            "could not read the worktree status of {worktree}: git status exited {}",
            status.status
        ));
    }
    let clean_names: Vec<String> = uncommitted_names_of(status.stdout.as_str());
    if let Some(refusal) = uncommitted_refusal(clean_names.as_slice()) {
        return Err(refusal);
    }
    return Ok(());
}

/// Wait until origin lists the worktree's commit,
/// or refuse at the deadline.
fn wait_for_origin(worktree: &str) -> Result<String, String> {
    let git: PlainGit = PlainGit::new();
    let text: String = worktree.to_owned();
    let commit: String =
        head_commit_of(&git, text.as_str()).map_err(|error| return error.message().to_owned())?;
    let deadline: Instant = Instant::now() + Duration::from_secs(ORIGIN_WAIT_SECONDS);
    loop {
        let refs: RemoteRefsAnswer = remote_refs_of(&git, text.as_str(), "origin");
        if let RemoteRefsAnswer::Read {
            shas,
        } = &refs
            && is_published_at_remote_of(&git, text.as_str(), "origin", commit.as_str(), shas)
        {
            return Ok(commit);
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "origin did not list the commit {commit} within {ORIGIN_WAIT_SECONDS} seconds; push the branch and run this call again"
            ));
        }
        std::thread::sleep(Duration::from_secs(ORIGIN_POLL_SECONDS));
    }
}

/// Print one step line from the log,
/// masked and without its indentation.
fn print_step(record: &StepRecord) {
    let line: String = if record.name == "COMMIT" {
        // The commit line holds no status: its word is the commit the machine checked out.
        format!("{} {}", record.name, record.detail)
    } else if record.detail.is_empty() {
        format!("{} {}", record.name, record.status)
    } else {
        format!("{} {} {}", record.name, record.status, record.detail)
    };
    println!("  {}", mask_line(line.as_str()));
}

/// Print the red tests,
/// listed ones by name and the others with their first message lines.
fn print_reds(
    report: &LogReport,
    entries: &[RedEntry],
    verdict: &crate::remote_try_reds::TryVerdict,
) {
    println!("red beyond the list: {}", verdict.reds_beyond.len());
    for red in &report.reds {
        match entry_of(entries, red.as_str()) {
            Some(entry) => println!("  listed red: {} (needs {})", entry.name, entry.need),
            None => {
                println!("  red: {}", red.as_str());
                let lines: Vec<String> =
                    first_message_lines(report, red.as_str(), MESSAGE_LINES_IN_OUTPUT);
                for line in lines {
                    println!("    {}", mask_line(line.as_str()));
                }
            }
        }
    }
    for entry in &verdict.list_now_passing {
        println!(
            "  listed test now passes: {} (it needed {})",
            entry.name, entry.need
        );
    }
    for problem in &verdict.problems {
        println!("  problem: {}", mask_line(problem.as_str()));
    }
}

/// Run one try call and answer its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = runTry(argv);
/// ```
pub fn run_try(
    worktree: &str,
    name: &str,
    log_dir: &Path,
    words: &[String],
) -> Result<i32, String> {
    let step: TryStep = try_step_of(words)?;
    check_request(worktree, name)?;
    std::fs::create_dir_all(log_dir).map_err(|error| {
        return format!(
            "could not make the log folder {}: {error}",
            log_dir.display()
        );
    })?;
    let commit: String = wait_for_origin(worktree)?;
    let absolute_worktree = std::fs::canonicalize(worktree)
        .map_err(|error| return format!("could not resolve the worktree {worktree}: {error}"))?;
    std::env::set_current_dir(absolute_worktree.as_path())
        .map_err(|error| return format!("could not enter the worktree {worktree}: {error}"))?;
    let log_path: String = log_path_of(log_dir, &step);
    println!("asked: {}", request_words_of(&step));
    println!("machine: {name}");
    println!("worktree: {worktree} at {commit}");
    let outcome: ProviderOutcome = rent_through_providers(&step, name, log_path.as_str())?;
    println!("provider: {}", outcome.backend);
    let report: LogReport = log_report_of(outcome.log_text.as_str());
    for record in &report.steps {
        print_step(record);
    }
    let entries: Vec<RedEntry> = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE)?;
    let verdict = try_verdict_of(&step, &report, entries.as_slice());
    print_reds(&report, entries.as_slice(), &verdict);
    println!("whole log: {log_path}");
    println!("end: {}", if verdict.ok { "green" } else { "not green" });
    if verdict.ok {
        return Ok(0);
    }
    return Ok(1);
}
