//! What:
//!  The resident service's loop:
//! accept connections,
//! queue requests in arrival order,
//! land what is queued as a batch,
//!  answer each client,
//! and exit when told to retire.
//! Why:
//!  One writer lands every commit,
//! so there is no lock to take,
//! hold or wait for:
//! order is the order of the queue,
//! the cost of the one durable write is shared by the batch,
//! and a client that waits blocks on its socket instead of polling (`doc/planning/cli-git-resident-service.md`).
//! The service never starts itself:
//! the operating system hands it the listening socket (socket activation),
//! or a development run binds one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for await (const batch of queue.batches()) { const outcomes = await landBatch(batch); for (...) reply(outcome); }
//! ```

use crate::the_background_commit_helper::landing_commits::service_captures::CaptureMemory;
use crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::{
    ClaimWatch,
    WATCH_DIRECTORY,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::is_the_lock_still_ours::unsettled_locks;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::marker_of_the_next_batch::PrestageGuard;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retrying_a_stopped_push::PushRetries;
use crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard;
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::{
    DONE_RETAINED,
    landed_commits,
    prune_done,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_queue_received_on_the_runtime::Received;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_accept_connections_as_tasks::start_acceptor_or_exit;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_after_commit_work_start::start_the_after_commit_work_or_exit;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_batch_and_idle_limits::MAX_BATCH;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_batch_read::{
    ReadBatch,
    answer_the_withdrawals,
    group_the_batch,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_what_every_connection_shares::ConnectionShared;
use crate::the_background_commit_helper::settling_the_batches_an_earlier_service_left_open::service_server_land_group_the_batches_left_open::settle_open_batches;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_landing_one_group::{
    TheGroupLanding,
    land_the_group,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_own_worktree_question::own_worktree_gone_now;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_serve_settings::ServeSettings;
#[cfg(test)]
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::ensure_socket_passed_in;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::{
    ExitReason,
    exit_line,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
/// How a Git step is run:
/// the real Git,
/// its environment and the record of a landing's step.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::collections::HashMap;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
    unbounded_channel,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;

/// What:
///  Runs the service until it is told to retire.
/// Why:
///   The acceptor starts before the recovery of the batch an earlier service left open,
/// so a client that connects
///  while that recovery runs is greeted and beaten instead of reading as a service that stopped;
/// the loop then takes everything queued as one batch,
/// groups it by branch in order of first arrival,
/// lands each group,
/// and answers.
/// Nothing is landed before the recovery is over:
/// only this thread lands,
/// and it lands nothing until it reads the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await serve(listener, context)
/// ```
pub fn serve(
    listener: UnixListener,
    context: &LandContext,
    settings: &ServeSettings,
) {
    // The loop is the one landing: what a landing remembers (its board, its queued syncs, its unsettled locks) belongs to this
    //  scope and ends with it, and no other thread of the service reads it (`landing_state_carried_by_its_task.rs`).
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing_with(
        (listener, context, settings),
        serve_in_a_landing,
    );
}

/// `serve`,
/// inside the scope of the landing's state.
fn serve_in_a_landing((listener, context, settings): (UnixListener, &LandContext, &ServeSettings)) {
    // What: The journal of this run is this service's scope in the step ledger, and this is its first step.
    // Why:  A control of a fixture owns that journal, so the service's steps of this fixture reach its answer alone, and the
    //        first step is what the rest are measured from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(context.journal, 'service/serve-entered');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(context.journal.as_path(), "service/serve-entered");
    // What:
    //  The note that names this process is written now that the address is bound,
    //  and it is removed whichever way this run ends.
    // Why:
    //  A command that finds a service which holds its socket and answers nothing reads this note to end that process and
    //  start a fresh one, and a note left by a service that ended would name a process that is not the service
    //  (`service_server_pid_note_of_an_instance.rs`).
    //  The note is dropped when the loop returns, and a stop removes it as one piece of the work the shutdown waits for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using note = keep(TheNoteOfThisRun.written(listener, settings.instance));
    // ```
    let _note_of_this_run =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::TheNoteOfThisRun::written(
            &listener,
            settings.instance.as_deref(),
        )
        .map(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::kept_until_the_service_ends);
    let serving_since: Instant = Instant::now();
    let idle: Duration = settings.idle;
    // The identities of the requests their clients withdrew; a request with one of these is never landed.
    let mut withdrawn: std::collections::HashSet<String> = std::collections::HashSet::new();
    // What the landed commits were captured at: owned by this loop, the only thread that lands and answers.
    let mut captures: CaptureMemory = CaptureMemory::default();
    let (sender, mut receiver): (UnboundedSender<Job>, UnboundedReceiver<Job>) =
        unbounded_channel();
    let acceptor_queue: UnboundedSender<Job> = sender.clone();
    // After-commit work (push, upkeep) runs as a task of its own, so a slow network never delays a landing.
    let (work_sender, work_receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let worker_busy: Arc<AtomicUsize> = Arc::clone(&busy);
    let handlers: GitHandlers = GitHandlers::new(context.git.clone()).with_busy(Arc::clone(&busy));
    // The finished shadows this service drew ahead of the commits that ask for one, and the answers that take them: memory of
    //  this run only, so a restarted service hands out nothing it did not draw (`service_shadow_draw.rs`).
    let drawn: Arc<crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows> =
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows::none_yet();
    // What this landing thread is inside, for the threads that talk to clients (`service_busy.rs`).
    let board: Arc<LandingBoard> = LandingBoard::new(context.journal.clone(), settings.stuck_after);
    // What: The landing's own records folder is there and this service has taken it.
    // Why:  A request of this fixture waits on nothing of the board until this step, so a control measures a request's wait
    //        from here and not from the fixture's own call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(context.journal, 'service/board-made');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(context.journal.as_path(), "service/board-made");
    // What:
    //  The same context, with the record of the step a landing is inside set to this landing's board folder.
    // Why:
    //   Only a landing waits for a write it cannot end, so only its steps are announced;
    //  the handlers that run after a commit were given the base context above, which answers nothing,
    //  so their upkeep keeps its ceiling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context = { ...context, git: { ...context.git, stepRecord: { directory: board.directory } } };
    // ```
    let in_the_landing: LandContext = LandContext {
        git: GitContext {
            step_record:
                crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord::in_the_landing_at(
                    board.directory.clone(),
                ),
            ..context.git.clone()
        },
        journal: context.journal.clone(),
        on_objects_written: context.on_objects_written.clone(),
        lock_ceiling: context.lock_ceiling,
    };
    // The plan of the pushes waiting for a new try is kept in this instance's own journal, so a restarted service rebuilds it.
    let plan_directory: PathBuf = context.journal.join(PLAN_DIRECTORY);
    // The repositories this instance was woken for are kept in the journal the same way, so a restarted service looks at them.
    let watch_directory: PathBuf = in_the_landing.journal.join(WATCH_DIRECTORY);
    let watch_instance: Option<String> = settings.instance.clone();
    // What:
    //  The acceptor starts here,
    // before the recovery of the batch an earlier service left open.
    // Why:
    //  The recovery writes the journal's records and the index,
    // which waits on the disk,
    // and finding C of the audit
    //  `commit-kills-and-concurrency` (2026-11-09) is a service whose slow recovery made every waiting client exit 1
    // with "not known whether the commit was made" although the service landed their commits:
    // a connection accepted before the
    //  recovery is greeted and beaten every second,
    // so a slow recovery reads as a service that works.
    // The plan and the watch of the after-commit work are read after this,
    // and on a thread of their own,
    // so a
    //  journal that stopped answering delays them and never the greeting either.
    // A request that arrives
    //  meanwhile waits in the queue,
    // which only the landing thread reads,
    // and that thread reads it after the recovery,
    // so nothing lands before the recovery is over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startAcceptor(listener); const reports = await settleOpenBatches(in_the_landing);
    // ```
    start_acceptor_or_exit(
        listener,
        ConnectionShared {
            queue: acceptor_queue,
            work: work_sender.clone(),
            drawn: Arc::clone(&drawn),
            board: Arc::clone(&board),
            release: settings.release.clone(),
            instance: settings.instance.clone(),
            // The worktree this instance was named for, so a request naming it exactly is answered without a resolution.
            own_git_dir: settings.own_git_dir.clone(),
        },
    );
    // What: The acceptor is asked for, so a connection made from this step on is taken by the service.
    // Why:  The difference between this step and the first connection the service takes is the wait the runtime's own build
    //        and this service's start put in front of a client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(context.journal, 'service/acceptor-started');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        context.journal.as_path(),
        "service/acceptor-started",
    );
    // The plan and the watch are read here, after the acceptor started and before the task that runs the loop starts, so the
    //  loop's task begins with what a service that stopped last left and neither reading delays a client's greeting.
    let (started_retries, mut started_watch): (PushRetries, ClaimWatch) =
        crate::merging_without_touching_your_files::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::service_journal_restored_at_start::restored_within(
            settings.journal_restore_ceiling,
            plan_directory,
            watch_directory,
            watch_instance,
        );
    // What: The worktree this service serves is one of the repositories the loop looks at by itself.
    // Why:  Every record a client leaves for this instance is written under this worktree's own Git directory, so a record whose
    //       wake was lost is found by the look even when no landing of this process wrote a note for it and no client ever woke
    //       it (`service_claim_watch.rs`, `LOOK_AGAIN_AFTER`).
    if let Some(own) = settings.own_git_dir.as_deref() {
        started_watch.remember(own);
    }
    let watched: Vec<PathBuf> = started_watch.directories();
    crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::requeue_landed_sweeps_at_start(
        watched.as_slice(),
        std::path::Path::new("/proc"),
    );
    start_the_after_commit_work_or_exit(
        work_receiver,
        handlers,
        worker_busy,
        started_retries,
        started_watch,
    );
    let reports = settle_open_batches(
        &in_the_landing,
        settings.instance.as_deref(),
        settings.own_git_dir.as_deref(),
    );
    let mut held = crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_settling::HeldService::at_start(reports.as_slice());
    let mut held_counted: bool = false;
    let mut held_wait = held.look(
        &in_the_landing,
        settings.instance.as_deref(),
        settings.own_git_dir.as_deref(),
        &work_sender,
        &busy,
        &mut held_counted,
    );
    // The memory of landed requests is bounded: a finished record goes only when no client of it may still read it,
    //  and only past the newest `DONE_RETAINED` of the journal, before the rest are read into that memory.
    let pruned: usize = prune_done(
        in_the_landing.journal.as_path(),
        DONE_RETAINED,
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
    );
    if pruned > 0 {
        log(format!(
            "removed the records of {pruned} old finished batches from {}",
            in_the_landing.journal.display()
        )
        .as_str());
    }
    let mut landed: HashMap<String, String> = landed_commits(in_the_landing.journal.as_path());
    // What the earlier release's helper of this worktree finished counts as landed too: a client it never answered asks again.
    if let Some(instance) = settings.instance.as_deref() {
        landed.extend(
            crate::the_background_commit_helper::settling_the_batches_an_earlier_service_left_open::earlier_service_journal_adopted::earlier_commits_landed(
                in_the_landing.journal.as_path(),
                instance,
            ),
        );
    }
    // The service's own shutdown: a stop is recorded by the handler and ended here, after the Gits the service waits on are ended.
    crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_shutdown_after_a_stop::start_shutdown_after_a_stop_or_exit();
    // Microseconds, so that instances started at different times count from different numbers; the number each batch takes is
    //  still claimed in the journal (`claim_batch`), because equal readings and counts that overtake another's are possible.
    let clock_seed: u64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => u64::try_from(elapsed.as_micros()).unwrap_or(1),
        Err(_before_the_epoch) => 1,
    };
    let mut seq: u64 = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::pinned_first_batch().unwrap_or(clock_seed);
    // The marker made ahead is removed whichever way this loop ends.
    let _prestaged = PrestageGuard;
    let mut retiring: bool = false;
    // What: How many commits this process was asked to land.
    // Why:  A service retired before it served anything has nothing to finish, and its socket is stopped so the client that
    //       retired it cannot start it again and again (`stop_own_socket_before_serving_anything`).
    let mut served: usize = 0;
    // When the service last took work, so that the idle exit stays what `IDLE_EXIT` says while a known worktree is asked about
    //  far more often.
    let mut last_work: Instant = Instant::now();
    while !retiring {
        // What: The service's log moves aside when it has grown past its bound, once per round.
        // Why:  the service comes by here anyway, and no thread of its own writes the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rotateTheLogWhenFull();
        // ```
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_log_file_of_an_instance::rotate_the_log_when_full();
        // A service whose worktree is known wakes at least every `own_worktree_check`: nothing else asks whether that worktree
        //  is still there, and the removal that takes it may happen while this service runs.
        let until_idle: Duration = idle.saturating_sub(last_work.elapsed());
        let wait: Duration = if settings.own_git_dir.is_some() {
            until_idle.min(settings.own_worktree_check)
        } else {
            idle
        };
        let first: Job = match crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_settling::receive_next(&mut receiver, wait, &mut held, &mut held_wait) {
            Received::Item(job) => job,
            // Work: The worktree whose units are this service's may have been removed while the service runs, and that
            //       question is answered before any other answer to a timeout.
            // Why:  The after-commit work counts itself busy while a push waits for a new try, and the busy arm below keeps the
            //       service alive for that work's sake; a service of a repository that was deleted, with a plan nothing can run,
            //       therefore never reached this question and never ended (measured 2026-11-11: units retrying at try 149 for a
            //       repository deleted hours before). Nothing can be delivered to a directory that is gone, so nothing waits for
            //       the work to finish first.
            Received::Timeout if own_worktree_gone_now(settings, until_idle) => {
                let instance: &str = settings.instance.as_deref().unwrap_or_default();
                let _asked = (settings.own_units_stop)(instance, in_the_landing.journal.as_path());
                leave(ExitReason::WorktreeGone, serving_since);
                return;
            }
            // Work in flight keeps the service; otherwise it exits and the manager starts it on the next connection.
            Received::Timeout if busy.load(Ordering::SeqCst) > 0 => {
                last_work = Instant::now();
                continue;
            }
            // The interval of a service whose worktree is known, and that worktree is still there: serve on.
            Received::Timeout
                if settings.own_git_dir.is_some() && until_idle > settings.own_worktree_check =>
            {
                continue;
            }
            Received::Timeout => {
                leave(ExitReason::Idle, serving_since);
                return;
            }
            Received::Closed => {
                leave(ExitReason::Error, serving_since);
                return;
            }
        };
        // Nothing is landed after a stop was recorded: the landing in flight unwinds and the shutdown ends the process; a request that
        //  arrives now is not answered, and its client asks again when the service is started (the journal knows what landed).
        if is_stopping() {
            continue;
        }
        last_work = Instant::now();
        let mut jobs: Vec<Job> = vec![first];
        while jobs.len() < MAX_BATCH {
            match receiver.try_recv() {
                Ok(job) => jobs.push(job),
                Err(_) => break,
            }
        }
        answer_the_withdrawals(jobs.as_slice(), &landed, &mut withdrawn);
        let ReadBatch {
            groups,
            retiring: asked_to_retire,
            commits,
        } = group_the_batch(jobs, &withdrawn);
        retiring = asked_to_retire;
        served += commits;
        for (_, queued_group) in groups {
            let landed_one: TheGroupLanding = land_the_group(
                &in_the_landing,
                settings.instance.as_deref(),
                settings.own_git_dir.as_deref(),
                &mut seq,
                queued_group,
                &mut landed,
                &mut captures,
                settings.place_after,
                settings.note_ceiling,
                &drawn,
                &board,
            );
            if matches!(landed_one, TheGroupLanding::TheStopBegan) {
                break;
            }
        }
        held_wait = held.look(
            &in_the_landing,
            settings.instance.as_deref(),
            settings.own_git_dir.as_deref(),
            &work_sender,
            &busy,
            &mut held_counted,
        );
        // A lock this thread could not settle names this process: the restart reclaims it once this process is gone.
        if unsettled_locks() > 0 {
            error(
                "ending, because an index lock could not be settled; the next connection starts the service again and its recovery reclaims the lock",
            );
            return;
        }
    }
    // What: A service retired before it served anything stops its own socket, so the connection that retired it does not
    //       start another one.
    // Why:  A client of another release retires every service it meets, and each of its connections starts one; the manager's
    //       start limit then leaves the unit failed for as long as no command in that worktree runs
    //       (`stop_own_socket_before_serving_anything`).
    if served == 0
        && let Some(instance) = settings.instance.as_deref()
    {
        let _stopped: bool = crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_own_socket_of_a_retire_that_served_nothing::stop_own_socket_before_serving_anything(instance);
    }
    // Leaving: every way out says its one line here, and none of them waits for the syncs of the landings it answered.
    leave(ExitReason::Retire, serving_since);
}

/// What:
///  Ends the serving loop with the one line that says why the service goes,
///  and without waiting for the syncs of the landings it already answered.
/// Why:
///   A batch of those syncs takes the disk's time,
///  which on a volume other sessions write to is not this landing's work at all;
///  the client that asked this service to retire waits `START_WAIT` for it to go
///  (`service_client_listen_and_ask_to_retire.rs`,
///  `ask_to_retire`),
///  and a service that has answered nothing else must not spend that wait on another session's disk.
/// What is still queued reaches the disk with the operating system's write-back,
///  which a power cut loses as it loses any write the page cache held
///  (`waiting_your_turn_to_change_git_files/deciding_whether_a_commit_waits_for_the_disk/service_durable.rs`,
///  the owner's "Force at leaving,
///  else background").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leave(reason: ExitReason, servingSince: Instant) { log(exitLine(reason, servingSince.elapsed())); }
/// ```
fn leave(
    reason: ExitReason,
    serving_since: Instant,
) {
    log(exit_line(reason, serving_since.elapsed()).as_str());
}

/// Socket controls stay out of the release executable.
#[cfg(test)]
#[path = "service_server_tests.rs"]
mod tests;

/// Controls for a service whose own worktree is deleted while it serves stay out of the release executable.
#[cfg(test)]
#[path = "service_server_own_worktree_tests.rs"]
mod own_worktree_tests;

/// Controls for a service that is still recovering the batch an earlier service left open stay out of the release executable.
#[cfg(test)]
#[path = "service_server_beats_while_recovering_tests.rs"]
mod beats_while_recovering_tests;

/// Controls for a service on its way out stay out of the release executable.
#[cfg(test)]
#[path = "service_server_leaving_tests.rs"]
mod leaving_tests;

/// Controls for the greeting of a client while the journal of the after-commit work gives no answer stay out of the
/// release executable.
#[cfg(test)]
#[path = "service_server_greets_before_the_journal_is_restored_tests.rs"]
mod greets_before_the_journal_is_restored_tests;
