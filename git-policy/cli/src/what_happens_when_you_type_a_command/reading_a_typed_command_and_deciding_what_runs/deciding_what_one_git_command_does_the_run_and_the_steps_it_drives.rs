//! What:
//!  The run of one invocation and the loop that drives every step it hands up:
//!  the runtime probe and the lock sweep of a person's own command,
//!  the question each step is asked,
//!  the command it hands up,
//!  and the status the outermost invocation ends with.
//! Why:
//!  A coordinated run and a push that may stack are not finished when their command starts,
//!  so the top level runs each command they hand up and asks them again;
//!  that loop is what every command a part of the program hands up goes through,
//!  and it stands in a file of its own,
//!  after the plan it asks for each command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runProcess(args, environment, start, forcedArm); drive(first, forcedArm); ask(pending, driving, forcedArm)
//! ```

/// The command a step hands the top level to run next.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_command_to_run_next::NextCommand;
/// What a test-only probe of the runtime asks for.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::runtime_probe;
/// The seam a removal carrying two forces hands its holders over through,
/// which the crate root builds the arm for and this file carries down.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    failure,
};
/// The facts a planner needs about this process.
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::process_resolution_inputs;
/// The locks a killed command of this repository left,
/// which are met before this command reaches Git.
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::abandoned_locks::{
    meet_the_locks_of_the_working_directory,
    meet_the_optional_locks_of_the_working_directory,
};
/// The coordinated run and its one command,
/// which are steps of their own.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward_step::{
    CoordinatedStep,
    coordinated_step,
};
/// Where the command it runs starts.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// The variable the runtime probe answers to,
///  which is the program's own name for the switch.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::RUNTIME_PROBE_VARIABLE;
/// The refusal of a command this wrapper is itself running as Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::started_as_git::refusal_when_started_as_git;
/// Which locks one invocation may take of its repository,
/// read from its words and environment before Git starts.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    LocksAnAnswerMayTake,
    locks_an_answer_may_take,
};
/// The push of an explicit push that lost a race,
/// which is a step of its own.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_stacking_of_a_failed_push::{
    StackingStep,
    stacking_step,
};
/// What:
///  `OsString` is owned operating-system text of raw OS bytes,
///  and its sibling `String` is the one that must be UTF-8.
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv and process.env, but byte-preserving.
/// ```
use std::ffi::OsString;
/// The plan of a command that is not a management command,
///  which every invocation the loop starts asks for each of its commands.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::plan_invocation;
/// The words a run is driven with,
///  and what a command becomes when it is run.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does_the_endings_a_running_command_becomes::{
    Answer,
    Driving,
    Ending,
    HowItRuns,
    Pending,
    become_the_persons_command,
    run_the_action,
};

/// What:
///  Run one invocation with the real process facts and return its exit code.
///       `&StartDirectory` borrows the directory this command was started in,
///  read once by the executable's entry.
///       `i32` is a signed 32-bit integer,
///  the type of process exit codes.
///       Returns only when Git was not started;
///  a forwarded command never returns.
/// Why:
///   This is everything the executable's `main` does;
///  keeping it in the library lets the same code be measured by tests and mutation runs.
///  It runs the invocation,
///  and then the loop below drives every step that invocation handed its work to,
///  so every command a part of the program hands up is run here
///       (`doc/planning/cli-git-source-layout-target-tree.md`,
///       "Run this next").
///
///  `forcedArm` is the arm a removal carrying two forces hands its holders to,
///  built by the crate root because no folder on the removal's own path may name the folder that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProcess(args: string[], environment: [string, string][], start: StartDirectory, forcedArm: TheHoldersAForceEnds): number;
/// ```
pub fn run_process(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> i32 {
    return drive(
        run_an_invocation(
            arguments,
            environment,
            start,
            HowItRuns::AsThePersonTyped,
            forced_arm,
        ),
        forced_arm,
    );
}

/// What:
///  Ask `pending` what the loop does next.
/// Why:
///   Each part of the program hands up what only it knows how to build,
///  and this is the one place that says what that answer means to the loop:
///  the merge push keeps the wrapper alive,
///  and a finish's commands are the command path a person's own command takes.
///   The coordinated step is handed this module's own ending for the command nothing had to be coordinated around,
///  because the file that decides that ending may not name this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(pending: Pending, driving: Driving, forcedArm: TheHoldersAForceEnds): Answer
/// ```
pub(crate) fn ask(
    pending: Pending,
    driving: &mut Driving,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Answer {
    let answered: Option<i32> = driving.take_the_answered_status();
    return match pending {
        Pending::Stacking(state) => {
            match stacking_step(*state, answered, &mut std::io::stderr(), forced_arm) {
                StackingStep::Done(code) => Answer::Done(code),
                StackingStep::RunThis {
                    command,
                    resume,
                } => Answer::RunThis {
                    command,
                    resume: Box::new(Pending::Stacking(resume)),
                    how: HowItRuns::KeepingTheWrapperAlive,
                },
            }
        }
        Pending::Coordinated(state) => {
            match coordinated_step(
                state,
                answered,
                &mut driving.finishes,
                forced_arm,
                become_the_persons_command,
            ) {
                CoordinatedStep::Done(code) => Answer::Done(code),
                CoordinatedStep::RunThis {
                    command,
                    resume,
                } => Answer::RunThis {
                    command,
                    resume: Box::new(Pending::Coordinated(resume)),
                    how: HowItRuns::AsThePersonTyped,
                },
            }
        }
    };
}

pub(crate) fn run_an_invocation(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    start: &StartDirectory,
    how: HowItRuns,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Ending {
    if how == HowItRuns::AsThePersonTyped {
        // The test-only runtime probe answers before anything else of the wrapper runs (nothing in production sets its
        // variable).
        // The switch is read here, in the program, and the probe is asked for by the value it holds
        //  (`foundation/runtime_probe.rs` names no variable of this program's).
        let probe_asked: Option<OsString> =
            crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value_in(environment, RUNTIME_PROBE_VARIABLE);
        if runtime_probe::is_requested(probe_asked) {
            return Ending::Done(runtime_probe::run());
        }
        // From here on every real-Git start of this process runs with traditional hooks off.
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::activate();
        // What: The locks a killed command of this repository left are met here, before this command reaches Git, unless
        //  the invocation's whole answer takes no lock of the repository.
        // Why:  A lock whose holder the wrapper's own record proves gone protects nothing, and waiting a minute for that
        //       process would be a wait the wrapper could have known to skip. Nothing is cleared on a proof that is not
        //       complete, so a lock of a live Git, of an editor, or of another machine keeps the bounded wait and the
        //       report it always had. The invocations that skip it take no lock and meet none, so the pass changes
        //       nothing they could say: the namespace's own help question, whose answer is a constant (measured
        //       2026-11-29, that pass cost 1158.2 ms of a 1163.3 ms `--help` answer under this machine's I/O pressure and
        //       the same answer in a folder outside any repository took 5.1 ms,
        //       `doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`,
        //       "A start refused because the wrapper answered slowly", and the launcher's preflight asks exactly that
        //       question before it starts a session), one of Git's global queries, and a read-only subcommand that
        //       writes no index, reference, `HEAD`, `packed-refs`, shallow file or reftable list
        //       (`wrapper_invocation::locks_an_answer_may_take`, and
        //       `doc/which-forwarded-commands-take-no-lock.md`).
        //
        // A command whose only lock is Git's optional index lock meets only that lock: it writes its own record and
        // judges its worktree's index lock when it stands, without walking every Git directory. The full pass stays
        // for every command that must take a lock, so an abandoned lock is found by the command it would stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const locks = locksAnAnswerMayTake(arguments, environment);
        // if (locks === 'optionalIndexOnly') meetTheOptionalLocksOfTheWorkingDirectory(environment, start);
        // else if (locks === 'required') meetTheLocksOfTheWorkingDirectory(environment, start);
        // ```
        match locks_an_answer_may_take(arguments, environment) {
            // No lock of the repository is touched, so neither pass changes what the answer says.
            LocksAnAnswerMayTake::None => {}
            // Ordinary status meets only its own optional index lock.
            LocksAnAnswerMayTake::OptionalIndexOnly => {
                meet_the_optional_locks_of_the_working_directory(environment, start);
            }
            // Every other answer may take or meet a lock, so the full pass stays.
            LocksAnAnswerMayTake::Required => {
                meet_the_locks_of_the_working_directory(environment, start);
            }
        }
    }
    let action: Action = match process_resolution_inputs(environment, start) {
        // A monochromatic-git-policy-cli executable that a wrapper started as Git stops before it plans anything or
        // starts anything.
        Ok(inputs) => {
            match refusal_when_started_as_git(environment, inputs.own_executable.as_path()) {
                Some(refusal) => failure(refusal.as_str()),
                None => plan_invocation(arguments, environment, &inputs),
            }
        }
        Err(error) => failure(
            format!(
                "cannot determine this executable or the current directory, so real Git \
                 cannot be selected safely: {error}"
            )
            .as_str(),
        ),
    };
    return run_the_action(action, how, forced_arm);
}

fn run_what_a_step_handed_up(
    command: &NextCommand,
    how: HowItRuns,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Ending {
    let start: StartDirectory = StartDirectory::read_from_the_process();
    return run_an_invocation(
        command.arguments.as_slice(),
        command.environment.as_slice(),
        &start,
        how,
        forced_arm,
    );
}

/// What:
///  Drive one step,
///  and everything it hands up,
///  to its end,
///  and answer the status the outermost invocation ends with.
/// Why:
///   A step answers `Done` when it is over,
///  and then the step that handed a command up reads that status;
///  a command that stops and hands one up itself is run on the stack above the one that asked for it,
///  so the order of commands is the order the parts asked for them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drive(first: Ending, forcedArm: TheHoldersAForceEnds): number
/// ```
pub(crate) fn drive(
    first: Ending,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> i32 {
    let mut driving: Driving = Driving::nothing();
    // The steps that handed a command up and wait for its status, outermost first.
    let mut waiting: Vec<Box<Pending>> = Vec::new();
    let (mut pending, mut answered): (Option<Pending>, Option<i32>) = match first {
        Ending::Done(code) => return code,
        Ending::Handed(step) => (Some(step), None),
    };
    loop {
        // What: `held` is the step the loop asks, which is set on every path below.
        // Why:  A loop that lost it would ask a step that was never handed to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = pending; pending = undefined;
        // ```
        let Some(held) = pending.take() else {
            std::unreachable!("the loop asks a step it was handed");
        };
        if let Some(code) = answered.take() {
            driving.answered_with(code);
        }
        match ask(held, &mut driving, forced_arm) {
            Answer::Done(code) => match waiting.pop() {
                // A step answered, so the step below it reads that status.
                Some(below) => {
                    pending = Some(*below);
                    answered = Some(code);
                }
                // The outermost step answered, and that is the invocation's status.
                None => return code,
            },
            Answer::RunThis {
                command,
                resume,
                how,
            } => {
                waiting.push(resume);
                match run_what_a_step_handed_up(&command, how, forced_arm) {
                    // The command ended, so the step that handed it up reads its status.
                    Ending::Done(code) => {
                        let Some(below) = waiting.pop() else {
                            std::unreachable!(
                                "the step that handed a command up waits for its status"
                            );
                        };
                        pending = Some(*below);
                        answered = Some(code);
                    }
                    // The command stopped and handed one up itself, which the loop runs first.
                    Ending::Handed(inner) => {
                        pending = Some(inner);
                        answered = None;
                    }
                }
            }
        }
    }
}
