//! One whole try call:
//! check the worktree and name,
//! wait for the pushed commit,
//! rent through the providers with room,
//! judge the log and print the short report.

/// Import the reading of every Rust package a changed file belongs to.
use crate::remote_try_changed_source_files::changed_packages_of;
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
/// Import the plan of format and Clippy checks for the changed packages.
use crate::remote_try_package_checks::{
    PackageCheck,
    WRAPPER_PACKAGE,
    package_checks_of,
};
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
/// Import the selection of the tests a tests try adds for changed source files,
/// and its short printed lines.
use crate::remote_try_tests_of_changed_sources::{
    SelectedTests,
    added_lines_of,
    selected_tests_for_commit,
};
/// Import the verdict on one log.
use crate::remote_try_verdict::{
    TryVerdict,
    try_verdict_of,
};
/// Import the Git questions the rented gate asks too.
use crate::rented_commit_address::is_full_commit_hash_of;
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
    commit_revision: Option<&str>,
) -> Result<(), String> {
    if let Some(refusal) = name_refusal(name) {
        return Err(refusal);
    }
    if commit_revision.is_some() {
        return Ok(());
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
fn wait_for_origin(
    worktree: &str,
    revision: Option<&str>,
) -> Result<String, String> {
    let git: PlainGit = PlainGit::new();
    let text: String = worktree.to_owned();
    let commit: String = match revision {
        Some(revision) => {
            let spec: String = format!("{revision}^{{commit}}");
            let outcome = git.query(
                text.as_str(),
                &["rev-parse", "--verify", "--end-of-options", spec.as_str()],
            );
            if outcome.status != 0 {
                return Err(format!(
                    "the revision '{revision}' names no commit in the worktree at '{worktree}': git rev-parse exited {}",
                    outcome.status
                ));
            }
            let resolved: String = outcome.stdout.trim().to_owned();
            if !is_full_commit_hash_of(resolved.as_str()) {
                return Err(format!(
                    "the revision '{revision}' answered '{resolved}', which is not a full hash"
                ));
            }
            resolved
        }
        None => head_commit_of(&git, text.as_str())
            .map_err(|error| return error.message().to_owned())?,
    };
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

/// Print what became of the controls that asked for a btrfs folder,
/// each by name when the machine could make none.
fn print_what_asked_for_btrfs(report: &LogReport) {
    let Some(asked) = report.asked_for_btrfs.as_ref() else {
        return;
    };
    if asked.left_out_because.is_some() {
        for control in &asked.asked {
            println!(
                "  left out for want of Btrfs: {}",
                mask_line(control.as_str())
            );
        }
        return;
    }
    println!("ran on Btrfs: {}", asked.ran_again.unwrap_or(0));
}

/// Run one try call and answer its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = runTry(argv);
/// ```
pub fn run_try(
    worktree: &str,
    commit_revision: Option<&str>,
    name: &str,
    log_dir: &Path,
    words: &[String],
) -> Result<i32, String> {
    let mut step: TryStep = try_step_of(words)?;
    let requested: String = request_words_of(&step);
    check_request(worktree, name, commit_revision)?;
    std::fs::create_dir_all(log_dir).map_err(|error| {
        return format!(
            "could not make the log folder {}: {error}",
            log_dir.display()
        );
    })?;
    let commit: String = wait_for_origin(worktree, commit_revision)?;
    let absolute_worktree = std::fs::canonicalize(worktree)
        .map_err(|error| return format!("could not resolve the worktree {worktree}: {error}"))?;
    let mut selection_problem: Option<String> = None;
    let mut log_notice: Option<String> = None;
    let mut added_lines: Vec<String> = Vec::new();
    let mut package_checks: Vec<PackageCheck> = Vec::new();
    if let TryStep::Tests(test_words) = &step {
        let git: PlainGit = PlainGit::new();
        let selected: SelectedTests = selected_tests_for_commit(
            &git,
            absolute_worktree.to_string_lossy().as_ref(),
            absolute_worktree.to_string_lossy().as_ref(),
            commit.as_str(),
            test_words.as_slice(),
        );
        if commit_revision.is_some() {
            log_notice = Some(String::from(
                "added test names read the worktree module files, not the named commit",
            ));
        }
        selection_problem = selected.problem.clone();
        added_lines = added_lines_of(&selected);
        step = TryStep::Tests(selected.words.clone());
    }
    if matches!(step, TryStep::Compile | TryStep::Whole) {
        let git: PlainGit = PlainGit::new();
        match changed_packages_of(
            &git,
            absolute_worktree.to_string_lossy().as_ref(),
            absolute_worktree.to_string_lossy().as_ref(),
            commit.as_str(),
        ) {
            Ok(packages) => {
                let mut changed: Vec<String> = Vec::new();
                for package in packages {
                    if package != WRAPPER_PACKAGE {
                        changed.push(package);
                    }
                }
                match package_checks_of(
                    &git,
                    absolute_worktree.to_string_lossy().as_ref(),
                    commit.as_str(),
                    changed.as_slice(),
                ) {
                    Ok(checks) => package_checks = checks,
                    Err(message) => selection_problem = Some(message),
                }
            }
            Err(message) => selection_problem = Some(message),
        }
    }
    std::env::set_current_dir(absolute_worktree.as_path())
        .map_err(|error| return format!("could not enter the worktree {worktree}: {error}"))?;
    let log_path: String = log_path_of(log_dir, &step);
    println!("asked: {requested}");
    println!("machine: {name}");
    println!("worktree: {worktree} at {commit}");
    for line in &added_lines {
        println!("{}", mask_line(line.as_str()));
    }
    if let Some(ref notice) = log_notice {
        println!("notice: {}", mask_line(notice.as_str()));
    }
    let commit_option: Option<&str> = match commit_revision {
        Some(_revision) => Some(commit.as_str()),
        None => None,
    };
    let outcome: ProviderOutcome = rent_through_providers(
        &step,
        package_checks.as_slice(),
        name,
        log_path.as_str(),
        commit.as_str(),
        commit_option,
        log_notice.as_deref(),
    )?;
    println!("provider: {}", outcome.backend);
    let report: LogReport = log_report_of(outcome.log_text.as_str());
    for record in &report.steps {
        print_step(record);
    }
    let entries: Vec<RedEntry> = red_entries_of(RED_ONLY_ON_A_BARE_MACHINE)?;
    let mut verdict = try_verdict_of(&step, &report, entries.as_slice());
    if let Some(problem) = selection_problem {
        verdict.problems.push(problem);
        verdict.ok = false;
    }
    print_reds(&report, entries.as_slice(), &verdict);
    print_what_asked_for_btrfs(&report);
    println!("whole log: {log_path}");
    println!("end: {}", if verdict.ok { "green" } else { "not green" });
    if verdict.ok {
        return Ok(0);
    }
    return Ok(1);
}
