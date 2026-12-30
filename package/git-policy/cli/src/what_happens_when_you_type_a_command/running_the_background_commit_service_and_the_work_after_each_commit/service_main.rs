//! What:
//!  The resident commit service as a mode of the one executable:
//! `monochromatic-git-policy-cli monochromatic-git-policy-cli service run <options>`.
//! Why:
//!  The release ships one program (owner,
//! 2026-11-04:
//! "Bazel doesn't need to distribute as 2 bins."),
//! so the service is a mode of the wrapper's executable and not a second one.
//! The operating system starts it on demand and hands it the listening socket (socket activation);
//! the wrapper never starts it.
//! The mode is chosen by the three leading words of the arguments and never by the name the program was started as,
//! so the executable's own path in a unit file names nothing but itself.
//!  Development and test runs name an address instead.
//!  Options:
//! `--journal <directory>` (required),
//! `--git <path>` (default `/usr/bin/git`),
//! and one of `--abstract <name>` or `--path <socket>`;
//! with neither,
//! the socket comes from the service manager.
//! Test runs may also give `--idle-seconds <n>` and `--release <text>` (the release announced to clients;
//! default this build's).
//! The unit instance of one worktree passes `--instance <name>` (`service_instance.rs`),
//! and that service refuses messages about any other worktree;
//! without it a development run serves any.
//! A start that finds its own worktree gone stops its own socket and serves nothing
//!  (`service_units_of_removed_worktrees.rs`),
//! so the units of a worktree that a removal Git ran with the wrapper replaced took with it,
//!  or of one deleted without Git,
//! end at the first connection instead of waiting for a person to run the sweep.
//!  The service finishes no batch of an earlier release's helper and has no option that does:
//! the look that would guard it cannot
//!  exclude a wrapper of the earlier release that starts the helper meanwhile (cross-vendor reviews of 2026-11-07),
//! so only `git monochromatic-git-policy-cli service settle-earlier-batches`,
//! run by a person,
//! does it
//!  (`earlier_service_journal_adopted.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (argv.slice(0, 3).join(' ') === 'monochromatic-git-policy-cli service run') process.exit(await runService(argv.slice(3)));
//! ```

/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_sweeping_lock_holder_records_beside_it::{
    start_sweeping_failed_records_beside_the_service,
    start_sweeping_finished_records_beside_the_service,
    start_sweeping_holder_records_beside_the_service,
    times_of_this_service,
};
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::recover_instance;
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::{
    DONE_RETAINED,
    prune_done,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_own_worktree_gone_and_the_stop_of_its_socket::{
    OwnWorktree,
    own_worktree_state,
    stop_own_socket_when_the_worktree_is_gone,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server::serve;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_batch_and_idle_limits::IDLE_EXIT;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_serve_settings::ServeSettings;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::bind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::started_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// The words,
/// first in the arguments,
/// that select the service mode.
/// They sit inside the wrapper's own `monochromatic-git-policy-cli` namespace,
/// and `run` is a third word apart from `status`,
/// which asks a running service whether it answers.
pub const SERVICE_WORDS: &[&str] = &[COMMAND_WORD.current, "service", "run"];

/// The words a unit file an earlier release wrote passes;
///  the service mode answers them the same.
pub const EARLIER_SERVICE_WORDS: &[&str] = &[COMMAND_WORD.earlier, "service", "run"];

/// The most workers and blocking-pool threads the service's runtime has: 4.
/// A service runs per worktree and lives for hours,
/// so the budget-sized default (one worker per CPU less a margin:
/// 25 on a 28-CPU host,
/// 27 idle threads in all) is a standing cost of every service.
/// Measured 2026-11-07 on that host with release binaries that differ only in this constant,
/// four rounds alternating 2,
/// 4,
/// 8 and the uncapped service,
/// 30 samples a scenario (`bin/native-perf.ts`),
/// the added median of a commit through the service in milliseconds:
/// uncapped 19.0,
/// 18.4,
/// 18.4,
/// 18.5 (spread 0.6);
/// 2 workers 25.6,
/// 22.7,
/// 23.0,
/// 22.4 (4.9 above the uncapped mean,
/// outside the spread);
/// 4 workers 18.4,
/// 18.3,
/// 18.1,
/// 18.7 (0.2 below it,
/// inside);
/// 8 workers 18.6,
/// 18.6,
/// 18.2,
/// 18.5.
/// The signed commit and the forwarded commands show the same:
/// only 2 workers is outside the spread.
/// So 4 is the smallest cap inside the spread,
/// and never below two (the owner's "Full on tokio.
/// Multi-thread.").
/// An idle service then has 6 threads whatever the number of connections.
/// The cap does not move the smallest address-space limit under which the service starts (93 MiB at every cap,
/// 27 MiB before T10):
/// that is the runtime plan's reserve (`ADDRESS_SPACE_RESERVE_BYTES`).
/// The numbers are kept in `doc/planning/git-policy-cli-full-tokio.md`,
/// "Step T10,
/// the worker cap".
pub const SERVICE_WORKER_CAP: usize = 4;

/// The exit status of a start that was refused for its arguments or its Git.
pub const EXIT_REFUSED: i32 = 2;

/// The exit status of a start that could not listen.
pub const EXIT_NOT_LISTENING: i32 = 3;

/// The exit status of a start that served nothing because the worktree it serves is gone.
/// Zero,
/// not a refusal:
/// the unit is meant to be gone,
/// and `Restart=on-failure` would start a refused one again until its start rate ran out.
/// The socket unit was stopped before this status is returned,
/// so no connection starts the service again;
/// a socket that could not be stopped is left for the sweep and the doctor.
pub const EXIT_NOTHING_TO_SERVE: i32 = 0;

/// What:
///  Whether the arguments (without the program name) select the service mode.
/// Why:
///   The decision reads the words only,
/// before anything else of the process is set up,
/// so the wrapper's own start never runs the service's setup and the service's start never runs the wrapper's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isServiceStart(args) // args[0..3] equal 'monochromatic-git-policy-cli', 'service', 'run'
/// ```
pub fn is_service_start(arguments: &[OsString]) -> bool {
    return arguments.len() >= SERVICE_WORDS.len()
        && (starts_with_service_words(arguments, SERVICE_WORDS)
            || starts_with_service_words(arguments, EARLIER_SERVICE_WORDS));
}

/// The words of the arguments after the service mode words,
/// as text;
/// a word that is not text is refused.
pub fn service_options(arguments: &[OsString]) -> Result<Vec<String>, OsString> {
    // The first word that is not text is the refusal.
    let mut options: Vec<String> = Vec::new();
    for argument in arguments.iter().skip(SERVICE_WORDS.len()) {
        match argument.to_str() {
            Some(text) => options.push(text.to_string()),
            None => return Err(argument.clone()),
        }
    }
    return Ok(options);
}

/// What:
///  Whether the arguments start with the words that select the service mode.
/// Why:
///  `is_service_start` needs at least that many arguments and each of them equal to its word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SERVICE_WORDS.every((word, at) => arguments[at] === word)
/// ```
fn starts_with_service_words(
    arguments: &[OsString],
    words: &[&str],
) -> bool {
    for (argument, word) in arguments.iter().zip(words) {
        if argument != *word {
            return false;
        }
    }
    return true;
}

/// What:
///  The value of a numeric option,
/// nothing when the option is absent or its value is not a number.
/// Why:
///  The ceiling and idle options are read this way;
/// a value that does not parse leaves the default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const n = Number(option(args, name)); return Number.isInteger(n) && n >= 0 ? n : undefined;
/// ```
fn number_option(
    arguments: &[String],
    name: &str,
) -> Option<u64> {
    let text: String = option(arguments, name)?;
    return text.parse::<u64>().ok();
}

fn option(
    arguments: &[String],
    name: &str,
) -> Option<String> {
    // The word after the first occurrence of the option name.
    for (at, argument) in arguments.iter().enumerate() {
        if argument == name {
            return arguments.get(at + 1).cloned();
        }
    }
    return None;
}

/// What:
///  Refuses a `--git` that would make every Git the service starts start the wrapper again.
/// Why:
///   A launcher of the wrapper,
/// a link to it,
/// a copy of it or the executable itself named as Git makes the service start
///  the wrapper for every Git step (a unit written by an earlier release can hold such a path),
/// and the executable is now the service's own program,
/// so its own file is the first candidate to refuse (owner:
/// "We should never invoke ourselves recursively.").
/// The executable's path is identification only;
/// nothing is started from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (isWrapper(git, ownExecutable)) { exit(2) }
/// ```
fn git_is_wrapper(git: &std::path::Path) -> bool {
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    // This service is a process of its own: the directory it was started in is read here, once, as its entry.
    let start: crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory =
        crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::read_from_the_process();
    return match crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::process_resolution_inputs(
        environment.as_slice(),
        &start,
    ) {
        Ok(inputs) => matches!(
            crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::classify_candidate(
                git,
                inputs.own_executable.as_path()
            ),
            crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::CandidateKind::Wrapper
        ),
        // Without its own path only a launcher's record can be recognised.
        Err(_) => crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::is_wrapper_launcher(git, None),
    };
}

/// What:
///  Runs the service until it ends and gives the exit status.
/// Why:
///   The setup of the process comes first and only here:
/// the service's Git starts run with hooks off,
/// a signal that ends the service leaves a line,
/// and the push advice names the service's remedies.
/// The wrapper's own entry never reaches this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runService(options)
/// ```
pub fn run(arguments: &[String]) -> i32 {
    // Every Git the service starts (landing, index, push, upkeep) runs with hooks off, as the wrapper's own starts do: a hook
    //  named by a repository's configuration is the person's, run by their own Git, never by the service.
    crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::activate();
    // The runtime is built by the first need (the warm below, or the acceptor): the cap comes before it.
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::cap_workers(SERVICE_WORKER_CAP);
    // The blocking jobs of the service are held to the same cap: one service runs per worktree, so the pool is bounded as its workers
    //  are. A budget that is already made is not resized, so the call comes before the service's first job.
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::hold_blocking_jobs_to(SERVICE_WORKER_CAP);
    // What: the service takes the hard limit of open files as its own soft one, and keeps the old pair for its children.
    // Why:  several fillings, commits and background syncs hold files together, and a child program keeps the old limit.
    // In TS: `takeTheHardOpenFileLimit();`
    crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_open_file_limit::take_the_hard_open_file_limit();
    // A signal that ends the service (the manager stops a unit with `SIGTERM`) leaves one line with the signal and the uptime.
    crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::last_words_when_a_signal_ends_the_service::install();
    // The push messages this process writes name the remedies that reach the service, not a terminal's variable.
    crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_deadline_advice::mark_service_process();
    // What: The log file this service was started to write, when the wrapper passed one.
    // Why:  the service's standard output and standard error are that file, opened for appending, and every round moves it
    //       aside when it reaches the bound every other log of the wrapper keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = option(arguments, '--log'); if (log) keepStandardStreamsInTheCappedLog(log);
    // ```
    let started_with_a_log: Option<PathBuf> = option(arguments, "--log").map(PathBuf::from);
    if let Some(target) = started_with_a_log.as_deref()
        && let Err(error) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_log_file_of_an_instance::keep_standard_streams_in_the_capped_log(
            target,
        )
    {
        service_error_line(
            format!(
                "the service's log {} could not be opened for appending: {error}",
                target.display()
            )
            .as_str(),
        );
    }
    let address: Bind = match (option(arguments, "--abstract"), option(arguments, "--path")) {
        (Some(name), _) => Bind::Abstract(name),
        (None, Some(path)) => Bind::Path(PathBuf::from(path)),
        (None, None) => Bind::Inherited,
    };
    // A person who typed `git monochromatic-git-policy-cli service run` has no socket from the manager and named no address: the refusal comes before
    //  anything is read, created or bound, so no stray server and no stray directory is left.
    if matches!(address, Bind::Inherited)
        && !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_inherited_socket::socket_passed_in()
    {
        service_error_line("monochromatic-git-policy-cli service run is started by the service manager, which passes it the listening socket of one worktree's commit service; no socket was passed in and no address was named, so nothing was started. Nothing needs starting by hand: the first commit in a worktree sets the service up. For a development run name an address with --path <socket> or --abstract <name>");
        return EXIT_NOT_LISTENING;
    }
    let Some(journal) = option(arguments, "--journal").map(PathBuf::from) else {
        service_error_line("--journal <directory> is required");
        return EXIT_REFUSED;
    };
    // The worktree of this unit is read before anything is created or bound: a service of a worktree that no longer exists
    //  has nothing to serve, so it stops its own socket rather than listen for a directory that is gone.
    //  A worktree that is there is remembered, so the serving loop asks again: a removal by another Git leaves the socket
    //  listening while this service runs, and a start is not what such a service gets.
    let named_instance: Option<String> = option(arguments, "--instance");
    let mut own_git_dir: Option<PathBuf> = None;
    if let Some(name) = named_instance.as_deref() {
        match own_worktree_state(name, journal.as_path()) {
            OwnWorktree::Gone(_) => {
                let _served_nothing =
                    stop_own_socket_when_the_worktree_is_gone(name, journal.as_path());
                return EXIT_NOTHING_TO_SERVE;
            }
            OwnWorktree::Served(git_dir) => {
                if let Some(runtime_dir) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_this_session() {
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_worktree(runtime_dir.as_path(), name, git_dir.as_path());
                }
                own_git_dir = Some(git_dir);
            }
            OwnWorktree::Unmapped => {}
        }
    }
    let git: PathBuf = match option(arguments, "--git") {
        Some(named) => PathBuf::from(named),
        None => PathBuf::from("/usr/bin/git"),
    };
    if git_is_wrapper(git.as_path()) {
        service_error_line(format!(
            "--git {} is the monochromatic-git-policy-cli executable itself, a copy of it or a toolchain launcher of it, so every Git the service started would start monochromatic-git-policy-cli again; pass the real Git executable (for example /usr/bin/git), or remove the unit that names this path and let the next monochromatic-git-policy-cli command write it again",
            git.display()
        ).as_str());
        return EXIT_REFUSED;
    }
    if let Err(error) = std::fs::create_dir_all(&journal) {
        service_error_line(
            format!(
                "cannot create the journal directory {}: {error}",
                journal.display()
            )
            .as_str(),
        );
        return EXIT_REFUSED;
    }
    let listener = match bind(&address) {
        Ok(listener) => listener,
        Err(error) => {
            service_error_line(format!("cannot listen: {error}").as_str());
            return EXIT_NOT_LISTENING;
        }
    };
    // What:
    //  The record of the real Git this service runs is written beside the address it bound, before it serves.
    // Why:
    //  A command whose `PATH` offers no real Git reads it back (`asking_the_commit_service_to_save_a_commit/choosing_which_git_each_start_runs/real_git_record.rs`),
    //  and a service a command starts itself writes no unit for that command to read instead.
    //  An abstract address has no file beside it, and a run that serves no instance names no worktree to record for;
    //  a record that cannot be written is one line of the service's log and never a refusal to serve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (address has a path && instance !== undefined) writeRecordedGit(recordFile(dirname(address.path), instance), git);
    // ```
    if let (Bind::Path(socket), Some(instance)) = (&address, named_instance.as_deref())
        && let Err(error) = crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_record::written_beside(
            socket.as_path(),
            instance,
            git.as_path(),
        )
    {
        warn(format!(
            "the record of the real Git this service runs cannot be written: {error}"
        ).as_str());
    }
    let context: LandContext = LandContext {
        git: GitContext {
            real_git: git,
            overlay: crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::service_child_overlay(
                std::env::vars_os().collect::<Vec<_>>().as_slice(),
            ),
            global_prefix: Vec::new(),
            common_dir: None,
            step_record: CurrentStepRecord::nothing(),
        },
        journal,
        on_objects_written: None,
        // A control gives a short ceiling with `--lock-ceiling-millis`; a service the manager starts never passes it.
        lock_ceiling: number_option(arguments, "--lock-ceiling-millis").map_or(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
            Duration::from_millis,
        ),
    };
    let idle: Duration =
        number_option(arguments, "--idle-seconds").map_or(IDLE_EXIT, Duration::from_secs);
    let mut settings: ServeSettings = ServeSettings::new(idle);
    // The serving loop asks about this worktree at its own interval, so a removal that no wrapper sees still ends the units.
    settings.own_git_dir = own_git_dir;
    if let Some(release) = option(arguments, "--release") {
        settings.release = release;
    }
    // The unit instance names the worktree this service is for; a message about any other worktree is refused.
    settings.instance = named_instance;
    // What: the runtime and state folders the upkeep's daily stop-units pass reads, when both are known.
    // Why:  the pass looks at every instance of the account, and a unit's journal names the state folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (settings.instance && stateOfJournal(context.journal, settings.instance) && runtimeOfAddress(address)) settings.accountFolders = [runtime, state];
    // ```
    if let Some(instance) = settings.instance.as_deref()
        && let Some(state) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::state_dir_of_journal(
            context.journal.as_path(),
            instance,
        )
        && let Some(runtime) = crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::runtime_folder_of_a_service_address::runtime_folder_of_a_service_address(&address)
    {
        settings.account_folders = Some((runtime, state));
    }
    // Every later entry carries the release and the instance.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::set_context(
        settings.release.as_str(),
        settings.instance.as_deref(),
    );
    // Before the recovery of the batches an earlier service left open, so the time from this line to `ready` is that recovery.
    log(started_line(
        settings.release.as_str(),
        PROTOCOL_VERSION,
        settings.instance.as_deref(),
    )
    .as_str());
    // The single service of the earlier releases kept one journal above every instance's own: this worktree's open batches in
    //  it are finished before the first connection is accepted.
    if let (Some(instance), Some(shared)) = (settings.instance.as_deref(), context.journal.parent())
    {
        let earlier: LandContext = LandContext {
            git: context.git.clone(),
            journal: shared.to_path_buf(),
            on_objects_written: None,
            lock_ceiling: context.lock_ceiling,
        };
        let _reports = recover_instance(&earlier, instance);
        // Nothing reads that journal's finished batches any more; the newest are kept, and an older one goes only once no
        //  client of it may still read it, so it stops growing.
        let _pruned = prune_done(
            shared,
            DONE_RETAINED,
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
        );
    }
    log("ready");
    // What: `if let ... = ...as_deref()` runs only for a service that serves one instance, and borrows its name.
    // Why:  A serving service removes what gone worktrees left in the state folder beside its own journal, on a thread no
    //       command waits for (`service_state_cleaning_task.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (settings.instance) startCleaningBesideTheService(context.journal, settings.instance);
    // ```
    if let Some(instance) = settings.instance.as_deref() {
        crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_state_cleaning_task::start_cleaning_beside_the_service(
            context.journal.as_path(),
            instance,
        );
    }
    // The same service sweeps the whole folder of lock-holder records of its repository, which no command reads whole
    //  (issue 7276).
    if let Some(git_dir) = settings.own_git_dir.as_deref() {
        let times = times_of_this_service();
        start_sweeping_holder_records_beside_the_service(git_dir, times);
        start_sweeping_failed_records_beside_the_service(git_dir, times);
        start_sweeping_finished_records_beside_the_service(git_dir, times);
    }
    // The repository this service served before warms its compiled rules now, on the blocking pool, so an upgrade's new cache is
    //  filled before the first commit that would compile it.
    crate::the_background_commit_helper::landing_commits::service_rules_precompile::warm_remembered(
        context.journal.as_path(),
    );
    serve(listener, &context, &settings);
    return 0;
}

/// Mode controls stay out of the release executable.
#[cfg(test)]
#[path = "service_main_tests.rs"]
mod tests;
