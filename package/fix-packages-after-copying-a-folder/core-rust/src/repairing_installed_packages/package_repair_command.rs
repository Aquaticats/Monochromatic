//! What:
//!  Starting one package-manager program for a worktree repair:
//! finding it on a search path,
//! running it in a directory with its output captured and a quiet window,
//! and saying how it ended.
//! Why:
//!  The repairs of a new worktree (`package_repair.rs`) start tools the repository uses (pnpm,
//! Cargo,
//! and the toolchain program:
//!  `chromapm`).
//! Each one must end in a plain verdict the add can word for the person:
//! the program is missing,
//! it failed with a reason,
//! it showed no sign of work for its window,
//! or it worked.
//! A tool that works is never ended for being slow (owner,
//! 2026-11-03:
//!  "Install online during the add";
//! pick 9 of `doc/planning/cli-git-shipped-limits-audit.md`,
//! the coordinator's under the owner's delegation and open to the owner's veto),
//! with the signs of work the push reads (`push_progress.rs`).
//! Nothing here decides which tool runs or what its output means.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const program = findProgram('pnpm', process.env.PATH);
//! const run = await runTool(program, { arguments: ['install'], directory, set: [] }, quietWindow);
//! ```
//!
//! Files in this module,
//! each using only the files listed before it:
//!
//! - `package_repair_command_answers.rs`:
//!   the command one run is asked for,
//!   the two bounds it runs under,
//!   how it ended,
//!   and what it left.
//! - `package_repair_command_finding_the_program.rs`:
//!   the first executable file the person's search path holds under a tool's name.
//! - `package_repair_command_words.rs`:
//!   the words a run is reported in,
//!   and the quiet gap's name.
//! - `package_repair_command_the_childs_end.rs`:
//!   the wait that reads a child's end,
//!   and the reaping of a leader a stop left behind.

/// Import the process's runtime,
/// which the synchronous face enters.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import a child owned until it is reaped,
/// and awaiting it on the runtime through its pidfd.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// Import the anonymous files a run's output goes to.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
/// Import the ledger one tool's longest quiet gap is kept in.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::longest_quiet_gaps;
/// Import the clock that reads the signs of work of a process tree.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Clock;
/// Import the patience of a run that ends on a stall.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::ToolCommand;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::ToolEnd;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::ToolLimits;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::ToolRun;
/// Import the wait that reads whether a child came within the poll interval,
/// and the reaping of a stopped leader within the push stop grace.
use crate::repairing_installed_packages::package_repair_command_the_childs_end::{
    reap_within_stop_grace,
    wait_status,
};
/// Import the words a run is reported in,
/// and the quiet gap's name.
use crate::repairing_installed_packages::package_repair_command_words::{
    describe_status,
    failure_text,
    say_what_it_waits_for,
    tool_step,
};
/// Import the bounded start of the tool,
/// and the stop of the group it leads.
use crate::repairing_installed_packages::package_repair_start::{
    ToolStart,
    start_within,
};
use crate::repairing_installed_packages::package_repair_start_gate::stop_group;
/// Import the borrowed filesystem path a run names.
use std::path::Path;
/// Import the child process handle and the standard-library command it is started from.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the instant a measurement is read at.
/// Its sibling `SystemTime` is a wall clock this run never asks for.
use std::time::Instant;

/// What:
///  Run a program to its end,
/// until it has shown no sign of work for the window,
/// or until it has run as long as the ceiling.
/// Why:
///   The add must not wait for a tool that does nothing,
/// and must keep the tail of its output for the log.
/// A tool that works is waited for until the ceiling (owner,
/// 2026-11-04,
/// "Silence plus a ceiling (Recommended)";
/// the program's `service/wait_ceilings.rs`,
///  `REPAIR_TOOL_CEILING`),
/// where it is ended like a silent one.
/// The program leads a process group of its own,
/// so the stop reaches the children it started too.
/// Where the system counts nothing (no `/proc/<pid>/io`) the quiet window never ends the tool,
/// and only the ceiling does.
/// The longest quiet gap of the run is kept in the ledger under the program's name and first argument.
/// The output goes to anonymous files,
/// so the ceiling covers the draining of it too:
/// nothing waits for a stream to close,
/// a helper that holds an inherited stream after the tool has exited holds nothing up,
/// and the stop (the group,
/// while the leader is not yet reaped,
///  so the group number is still the leader's) never has to wait for a helper that left the group.
/// A helper still running when the leader has exited successfully is left alone,
/// because a tool may start a helper on purpose;
/// at the ceiling or the window the whole group is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runTool(program: string, command: ToolCommand, limits: { windowMs: number; ceilingMs: number }): Promise<ToolRun>;
/// ```
pub fn run_tool(
    program: &Path,
    command: &ToolCommand,
    limits: ToolLimits,
) -> ToolRun {
    let started: Instant = Instant::now();
    return match run_on_runtime(run_tool_reaping_with_input(
        program,
        command,
        limits,
        None,
        &reap_within_stop_grace,
    )) {
        Ok(run) => run,
        Err(refusal) => run_refused(program, started, &refusal),
    };
}

/// What:
///  `run_tool` with `input` as the program's standard input.
/// Why:
///  A program that reads its request from standard input gets the bytes from an
///  anonymous file,
///  so it starts under the same bounds and nothing writes to a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = runToolWithInput(program, command, limits, input);
/// ```
pub fn run_tool_with_input(
    program: &Path,
    command: &ToolCommand,
    limits: ToolLimits,
    input: Vec<u8>,
) -> ToolRun {
    let started: Instant = Instant::now();
    return match run_on_runtime(run_tool_reaping_with_input(
        program,
        command,
        limits,
        Some(input),
        &reap_within_stop_grace,
    )) {
        Ok(run) => run,
        Err(refusal) => run_refused(program, started, &refusal),
    };
}

/// What:
///  The run a tool never made,
/// because the runtime this process's waits need could not be entered.
/// Why:
///  A repair never fails the add:
/// a tool that could not be run is a failure finding that names the command to run,
/// which is what `run_tool` answers with the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run: ToolRun = { end: { kind: 'failed', reason: `${program} could not be run: ${refusal}` }, millis, stdout: [], notes: [] };
/// ```
pub fn run_refused(
    program: &Path,
    started: Instant,
    refusal: &monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::what_a_built_runtime_is::RuntimeError,
) -> ToolRun {
    return ToolRun {
        end: ToolEnd::Failed(format!("{} could not be run: {refusal}", program.display())),
        millis: started.elapsed().as_millis(),
        stdout: Vec::new(),
        notes: Vec::new(),
        exit_code: None,
    };
}

/// What:
///  Run a program to its end with every wait of it awaited on the runtime the caller runs on.
/// Why:
///  `run_tool` enters the runtime,
/// which a caller that is itself a task cannot do
/// (`RuntimeError::Nested`),
/// and the repairs of a new worktree await their tools on the runtime rather than holding a thread for them.
/// The waits,
///  their bounds and the words of every end are `run_tool`'s,
/// because both faces share `run_tool_reaping` and the reaper of a stopped leader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = await runToolAwaiting(program, command, limits);
/// ```
pub async fn run_tool_awaiting(
    program: &Path,
    command: &ToolCommand,
    limits: ToolLimits,
) -> ToolRun {
    return run_tool_reaping(program, command, limits, &reap_within_stop_grace).await;
}

/// The run of a tool that never started because the files for its output could not be made.
fn no_place_for_output(
    program: &Path,
    started: Instant,
    error: &std::io::Error,
) -> ToolRun {
    return ToolRun {
        end: ToolEnd::Failed(format!(
            "{} could not be started: no place for its output ({error})",
            program.display()
        )),
        millis: started.elapsed().as_millis(),
        stdout: Vec::new(),
        notes: Vec::new(),
        exit_code: None,
    };
}

/// What:
///  `run_tool` as a task of the runtime,
/// with the reaper of a stopped leader given:
/// a control sees that the stop path reaps through it.
/// Why:
///   The wait for the tool is awaited on its pidfd,
/// and the looks at the clock and the ceiling are made at `POLL_INTERVAL`.
///  Every bound the run reads comes from `limits`,
///  and nowhere else:
///  the start from `ToolLimits::start`,
///  which the run that ships takes from the request and a control makes milliseconds long,
///  and the bound after which the tool is announced from `ToolLimits::notice_after`.
///  The tool is held before its own `exec` until the run lets it go (`package_repair_start.rs`),
/// so a start the bound ends has run nothing of the tool,
/// and the one answer that cannot promise that says so in its own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runToolReaping(program, command, limits, reap): Promise<ToolRun>;
/// ```
pub async fn run_tool_reaping<Reap: AsyncFn(Child, &Capture) -> bool>(
    program: &Path,
    command: &ToolCommand,
    limits: ToolLimits,
    reap: &Reap,
) -> ToolRun {
    return run_tool_reaping_with_input(program, command, limits, None, reap).await;
}

/// What:
///  `run_tool_reaping` with optional bytes as the child's standard input.
/// Why:
///  The input file is made before the start,
///  so the tool's bounds cover all of its work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runToolReapingWithInput(program, command, limits, input, reap): Promise<ToolRun>;
/// ```
async fn run_tool_reaping_with_input<Reap: AsyncFn(Child, &Capture) -> bool>(
    program: &Path,
    command: &ToolCommand,
    limits: ToolLimits,
    input: Option<Vec<u8>>,
    reap: &Reap,
) -> ToolRun {
    use std::os::unix::process::CommandExt;
    let started: Instant = Instant::now();
    let mut starting: Command = Command::new(program);
    // The output goes to anonymous files and not to pipes: a helper that keeps an inherited stream open after the tool has exited, or
    // that left the process group while holding it, then holds nothing up, because no thread waits for a stream to close.
    let captured: Capture = match Capture::new() {
        Ok(files) => match files.stdio() {
            Ok((out, err)) => {
                starting.stdout(out).stderr(err);
                files
            }
            Err(error) => return no_place_for_output(program, started, &error),
        },
        Err(error) => return no_place_for_output(program, started, &error),
    };
    let standard_input: Stdio = match input.as_deref() {
        Some(bytes) => match Capture::standard_input(bytes) {
            Ok(open) => open,
            Err(error) => return no_place_for_output(program, started, &error),
        },
        None => Stdio::null(),
    };
    starting
        .args(&command.arguments)
        .current_dir(&command.directory)
        .stdin(standard_input)
        .process_group(0);
    for (name, value) in &command.set {
        starting.env(name, value);
    }
    let mut child: OwnedChild = match start_within(limits.start, starting).await {
        ToolStart::Running(not_yet_taken) => adopt(not_yet_taken.taken()),
        ToolStart::Refused(error) => {
            return ToolRun {
                end: ToolEnd::Failed(format!("{} could not start: {error}", program.display())),
                millis: started.elapsed().as_millis(),
                stdout: Vec::new(),
                notes: Vec::new(),
                exit_code: None,
            };
        }
        ToolStart::NoAnswer => {
            // Nothing reads what the tool writes: the run says it did not start here, and the gate kept the child from
            // ever running, so the worktree keeps exactly the files Git wrote.
            captured.discard();
            return ToolRun {
                end: ToolEnd::Failed(format!(
                    "{} could not start: it gave no answer within {:?}, so nothing of it ran",
                    program.display(),
                    limits.start
                )),
                millis: started.elapsed().as_millis(),
                stdout: Vec::new(),
                notes: Vec::new(),
                exit_code: None,
            };
        }
        ToolStart::LetGoWithoutAnAnswer => {
            // The child was let go and never came up, so it was stopped: nothing reads what it may have written before
            // that, and the finding says so instead of promising that nothing ran.
            captured.discard();
            return ToolRun {
                end: ToolEnd::Failed(format!(
                    "{} could not start: it was let go and its own start gave no answer within {:?}, so it was stopped, and what it wrote before that stands",
                    program.display(),
                    limits.start
                )),
                millis: started.elapsed().as_millis(),
                stdout: Vec::new(),
                notes: Vec::new(),
                exit_code: None,
            };
        }
    };
    let mut clock: Clock = Clock::start(child.id(), patience_of(&limits)).without_wall_fallback();
    let mut at_ceiling: bool = false;
    let mut wait_failure: Option<std::io::Error> = None;
    // Whether the person has been told what this tool waits for, which is said once per run and never for a tool that ends quickly.
    let mut noticed: bool = false;
    let status: Option<std::process::ExitStatus> = loop {
        match wait_status(&mut child).await {
            Ok(Some(done)) => break Some(done),
            // The ceiling ends the program whatever it shows (owner, 2026-11-04, "Silence plus a ceiling (Recommended)").
            Ok(None) if started.elapsed() >= limits.ceiling => {
                at_ceiling = true;
                break None;
            }
            Ok(None) if clock.check().is_some() => break None,
            Ok(None) => {}
            // A wait that fails is a stop like the others: the group is stopped, the pages are released and the leader is reaped below.
            Err(error) => {
                wait_failure = Some(error);
                break None;
            }
        }
        // What: A tool that is still running after the notice bound says what it is,
        //       where it runs and what ends it.
        // Why:  An add whose `pnpm` never ended printed its last line at two seconds and said nothing for the next 613 s, though the
        //       quiet window and the ceiling above it were both running (the program's `service/wait_ceilings.rs`,
        //       `REPAIR_TOOL_NOTICE_AFTER`).
        //       The bound is the program's, handed in on `limits`, and a control names one it can wait out.
        if !noticed && started.elapsed() >= limits.notice_after {
            noticed = true;
            say_what_it_waits_for(program, command, limits);
        }
    };
    // A clock that reads nothing (no `/proc`) has no quiet gap to keep: its figure would be the elapsed time.
    if clock.measures() {
        longest_quiet_gaps::note(
            tool_step(program, command).as_str(),
            clock.longest_quiet(),
            status.is_none() && !at_ceiling && wait_failure.is_none(),
        );
    }
    let Some(finished) = status else {
        stop_group(child.id());
        // The leader is reaped so it leaves no zombie, within a budget: a process in uninterruptible I/O ends only when the I/O does,
        // and a wait with no bound would keep the add for as long as it lasts. Nothing waits for the output, which is in files.
        // What the tool wrote is released first: nobody reads it, and a descendant that keeps the files open would keep the pages.
        captured.discard();
        // A leader that the wait has collected (it ended while the wait failed) has nothing left to reap.
        if let Some(leader) = child.into_std_when_unreaped() {
            let _reaped_in_time: bool = reap(leader, &captured).await;
        }
        let end: ToolEnd = match wait_failure {
            Some(error) => ToolEnd::Failed(format!(
                "{} could not be waited for: {error}",
                program.display()
            )),
            None if at_ceiling => ToolEnd::CeilingReached(limits.ceiling),
            None => ToolEnd::TimedOut,
        };
        return ToolRun {
            end,
            millis: started.elapsed().as_millis(),
            stdout: Vec::new(),
            notes: Vec::new(),
            exit_code: None,
        };
    };
    let shown: monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Captured =
        captured.snapshot(monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT);
    // Nothing reads the files again, and a helper that still holds them would keep what they hold in memory.
    captured.discard();
    let (stdout, errors): (Vec<u8>, Vec<u8>) = (shown.stdout, shown.stderr);
    let millis: u128 = started.elapsed().as_millis();
    if finished.success() {
        return ToolRun {
            end: ToolEnd::Succeeded,
            millis,
            stdout,
            notes: shown.notes,
            exit_code: Some(0),
        };
    }
    let combined: Vec<u8> = [stdout.as_slice(), errors.as_slice()].concat();
    let text: String = failure_text(combined.as_slice());
    // What was left out, or could not be read, is part of what the person is told: the text shows the tail only.
    let disclosed: String = if shown.notes.is_empty() {
        String::new()
    } else {
        format!(" ({})", shown.notes.join("; "))
    };
    return ToolRun {
        end: ToolEnd::Failed(format!("{}: {text}{disclosed}", describe_status(finished))),
        millis,
        stdout: Vec::new(),
        notes: shown.notes,
        exit_code: finished.code(),
    };
}

/// What:
///  The patience one repair tool runs under:
///  how long it may show no sign of work,
///  and how long it may show none while its connection to a registry is open.
/// Why:
///   The clock that judges a tool is a library's job,
///  so the two figures are the program's and travel as one value:
///  the quiet window comes from the repair's own request (600 s),
///  which a tool may use up while it works,
///  and the connected window is the program's figure for a remote that has not answered (150 s,
///  `CONNECTED_PUSH_QUIET_WINDOW`),
///  handed to the request by every caller that builds one.
///   A control asks this function rather than reading the line,
///  so a clock handed the tool's quiet window in place of the connected one fails it by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const patienceOf = (limits) => ({ kind: 'progress', stall: limits.window, connected: limits.connected_window });
/// ```
pub fn patience_of(limits: &ToolLimits) -> Patience {
    return Patience::Progress {
        stall: limits.window,
        // A repair tool that holds a connection open and shows no sign of work is bound by the window the program hands in.
        connected: limits.connected_window,
    };
}
