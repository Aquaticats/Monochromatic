//! One whole try call:
//! check the worktree and name,
//! wait for the pushed commit,
//! rent through the providers with room,
//! judge the log and print the short report.

/// Import the reading of a log into its steps,
/// red tests and their messages.
use crate::remote_try_log::{
    LogReport,
    StepRecord,
    first_message_lines,
    log_report_of,
};
/// Import the masking of project names,
/// addresses and account numbers,
/// which every printed or written line goes through.
use crate::remote_try_mask::mask_line;
/// Import the renting of the machine and the log it answers.
use crate::remote_try_providers::{
    ProviderOutcome,
    rent_through_providers,
};
/// Import the step,
/// the refusals and the list of always red tests.
use crate::remote_try_reds::{
    MESSAGE_LINES_IN_OUTPUT,
    RED_ONLY_ON_A_BARE_MACHINE,
    RedEntry,
    TryStep,
    entry_of,
    name_refusal,
    red_entries_of,
    try_step_of,
    uncommitted_names_of,
    uncommitted_refusal,
};
/// Import the verdict on one log.
use crate::remote_try_verdict::{
    TryVerdict,
    try_verdict_of,
};
/// Import the Git questions the rented gate asks too.
use crate::rented_commit_git_query::{
    GitQueries,
    PlainGit,
};
/// Import the check that origin already has the commit,
/// because the machine fetches it from there.
use crate::rented_commit_published::{
    RemoteRefsAnswer,
    head_commit_of,
    is_published_at_remote_of,
    remote_refs_of,
};
/// Import the borrowed path of the log folder.
use std::path::Path;
/// Import the clock:
/// the deadline of the wait for origin,
/// and the seconds in a log's name.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Seconds the call waits for the pushed commit to reach origin;
/// the scratch script waited ten minutes for the push.
const ORIGIN_WAIT_SECONDS: u64 = 600;
/// Seconds between two origin questions;
/// the scratch script asked every four seconds.
const ORIGIN_POLL_SECONDS: u64 = 4;

/// The step word and filters,
/// printed as the request.
fn request_words_of(step: &TryStep) -> String {
    return match step {
        TryStep::Compile => String::from("compile"),
        TryStep::Siblings => String::from("siblings"),
        TryStep::ContainerTests(words) => {
            if words.is_empty() {
                String::from("container-tests")
            } else {
                format!("container-tests {}", words.join(" "))
            }
        }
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
        TryStep::ContainerTests(_words) => "container-tests",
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
    verdict: &TryVerdict,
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

/// Print the btrfs controls left out when the guest could not make its btrfs folder.
fn print_btrfs_left_out(report: &LogReport) {
    let Some(left) = report.btrfs_left_out.as_ref() else {
        return;
    };
    for control in &left.controls {
        println!(
            "  left out for want of Btrfs: {}",
            mask_line(control.as_str())
        );
    }
    println!(
        "  btrfs controls left out: {} ({})",
        left.count,
        mask_line(left.reason.as_str())
    );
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
    print_btrfs_left_out(&report);
    println!("whole log: {log_path}");
    let end_word: String = if verdict.ok {
        String::from("green")
    } else if let Some(left) = &report.btrfs_left_out
        && left.count > 0
    {
        format!(
            "not green ({} controls left out for want of Btrfs)",
            left.count
        )
    } else {
        String::from("not green")
    };
    println!("end: {end_word}");
    if verdict.ok {
        return Ok(0);
    }
    return Ok(1);
}
