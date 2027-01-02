//! What:
//!  Acts on one decoded line of a client connection:
//!  answers a commit's question about a drawn shadow,
//!  refuses a message another instance serves,
//!  answers what needs no landing,
//!  and queues the rest.
//! Why:
//!  Every message that needs no landing is answered here and not by the landing thread,
//!  so its answer cannot wait behind another commit's landing;
//!  what needs landing goes to the queue this file names once,
//!  and the connection's own file only reads the line and hands it over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! switch (decodeClient(line).type) { case 'commit': ...; case 'withdraw': ...; case 'retire': ...; }
//! ```

use crate::the_commit_command::reading_the_line_a_client_sent_as_a_message::service_protocol_decode_lines_to_messages::decode_client;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    FailureCode,
    ServiceMessage,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_the_wait_of_a_commit::{
    queue_a_commit,
    withdraw,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_what_every_connection_shares::ConnectionShared;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_whose_message_it_is::{
    is_foreign,
    refuse_a_message_for,
    tell_unavailable,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::{
    Job,
    send,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::retire_again_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::retire_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::time::Instant;
use tokio::net::unix::OwnedWriteHalf;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// What:
///  Answers a commit's question about the finished shadow drawn ahead of it:
///  the tree,
/// or that the stock holds none.
/// Why:
///   The question is answered here and not by the landing,
///  from a list held in memory,
///  so its answer cannot wait for another commit's landing.
///  A tree leaves the stock with this answer,
///  so two commits that ask at once never get the same one:
///  the second is told there is none and takes the pool's member or its own creation.
///  The commit's scratch tree names the attempt that asked,
///  which the answer needs nothing more of:
///  the tree's life is the commit's renewal and the sweep's (`shadow_drawn.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = shared.drawn.handOut(); send(writeHalf, tree ? { type: 'drawn', tree } : { type: 'no-shadow' });
/// ```
pub(crate) async fn answer_the_shadow_question(
    scratch: &std::path::Path,
    write_half: &mut OwnedWriteHalf,
    shared: &ConnectionShared,
) -> Option<std::path::PathBuf> {
    match shared.drawn.hand_out() {
        Some(tree) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "shadowDrawn",
                format!(
                    "handed {} to the commit that asked from {}",
                    tree.display(),
                    scratch.display()
                )
                .as_str(),
            );
            send(
                write_half,
                &ServiceMessage::Drawn {
                    tree: tree.clone(),
                },
            )
            .await;
            return Some(tree);
        }
        None => {
            send(write_half, &ServiceMessage::NoShadow).await;
            return None;
        }
    }
}
/// Acts on the request line of a connection:
/// refuses what another instance serves,
/// answers what needs no landing,
/// and queues the rest.
/// The retirement a service's life holds is `a_client_asked_to_retire`,
/// which the run makes once and hands to every connection it accepts.
pub(crate) async fn answer_request(
    line: &str,
    write_half: &mut OwnedWriteHalf,
    shared: &ConnectionShared,
    accepted: Instant,
    a_client_asked_to_retire: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Option<std::path::PathBuf> {
    // A message about another worktree is not this instance's to act on: each worktree has its own instance, so one that
    //  reaches the wrong socket is a mistake of the sender's, refused where it can be seen.
    match decode_client(line.trim_end_matches('\n')) {
        Ok(ClientMessage::Commit(request)) => {
            if is_stopping() {
                tell_unavailable(write_half).await;
            } else {
                // What: The request line of this connection was decoded into a commit request of this identity.
                // Why:  A control reads this step beside the client's own writing of the line, and their distance is the time the line
                //        spent in the kernel and in this connection's task.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stepOf(shared.board.directory, 'service/request-decoded', request.id);
                // ```
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step_of(
                    shared.board.directory.as_path(),
                    "service/request-decoded",
                    request.id.as_str(),
                );
                // The question of whose this request is runs beside the beats of its connection, not before them, so a check
                //  whose own read waits on storage never leaves the client silent (`queue_a_commit`).
                let deciding = is_foreign(shared, request.git_dir.clone());
                queue_a_commit(request, write_half, shared, accepted, deciding).await;
            }
        }
        Ok(ClientMessage::Work {
            git_dir,
            review_key,
            push_programs,
        }) => {
            if is_stopping() {
                tell_unavailable(write_half).await;
            } else {
                match is_foreign(shared, git_dir.clone()).await {
                    Some(true) => refuse_a_message_for(git_dir.as_path(), write_half).await,
                    Some(false) => {
                        // What: The programs and transport settings of the command that wrote these push records are held here, for the
                        //  records it named.
                        // Why:  Nothing of them is written (the two command lines can hold a password), and the round that runs a push
                        //  looks them up by its record's id, so each push speaks and searches with the values of the command that asked
                        //  for it (`push_record_waiting_for_its_programs`).
                        for (id, programs) in push_programs {
                            crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
                                git_dir.as_path(),
                                id.as_str(),
                                programs,
                            );
                        }
                        if shared.work.send((git_dir, review_key)).is_ok() {
                            let _touched = shared.queue.send(Job::Activity);
                        } else {
                            tell_unavailable(write_half).await;
                        }
                    }
                    None => tell_unavailable(write_half).await,
                }
            }
        }
        // What: The push records this command settled or removed can no longer run, so the values held against them are given
        //  up here.
        // Why:  A record the committing wrapper removed leaves nothing the service could learn it from, and one of the values
        //  can hold a password (`push_record_waiting_for_its_programs`). Nothing is queued: no push is left to run.
        Ok(ClientMessage::ForgetPrograms {
            git_dir,
            records,
        }) => match is_foreign(shared, git_dir.clone()).await {
            Some(true) => refuse_a_message_for(git_dir.as_path(), write_half).await,
            Some(false) => {
                for id in records {
                    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget(
                        git_dir.as_path(),
                        id.as_str(),
                    );
                }
            }
            None => tell_unavailable(write_half).await,
        },
        // What: A commit asks whether a finished shadow was drawn ahead of it, and where it is.
        // Why:  The answer is taken out of the service's own stock and written by this connection's task, never by the
        //       landing thread: a commit that waited for its tree through the landing queue would queue behind every other
        //       commit's landing, which is the wait the hand-out exists to remove.
        // What: A commit asks whether a finished shadow was drawn ahead of it, and where it is.
        // Why:  The answer is taken out of the service's own stock and written by this connection's task, never by the
        //       landing thread: a commit that waited for its tree through the landing queue would queue behind every other
        //       commit's landing, which is the wait the hand-out exists to remove.
        //       The tree handed over is returned so the connection keeps its claim until the client closes the connection.
        Ok(ClientMessage::Shadow {
            git_dir,
            scratch,
        }) => {
            return match is_foreign(shared, git_dir.clone()).await {
                Some(true) => {
                    refuse_a_message_for(git_dir.as_path(), write_half).await;
                    None
                }
                Some(false) => {
                    answer_the_shadow_question(scratch.as_path(), write_half, shared).await
                }
                None => {
                    tell_unavailable(write_half).await;
                    None
                }
            };
        }
        #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
        Ok(ClientMessage::RetryZfs { git_dir, attempt, claim }) => match is_foreign(shared, git_dir.clone()).await {
            Some(true) => refuse_a_message_for(git_dir.as_path(), write_half).await,
            Some(false) => {
                // The serving task was spawned for this connection. Keep disk work off both the runtime threads
                // and the queue that lands commits. No reply or commit depends on a transaction group.
                let _touched = shared.queue.send(Job::Activity);
                let _finished = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job(move || {
                    crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::a_retry_the_commit_server_receives::handle(&git_dir,&attempt,&claim);
                }).await;
            }
            None => tell_unavailable(write_half).await,
        },
        Ok(ClientMessage::Warm {
            repository,
            git_dir,
        }) => match is_foreign(shared, git_dir.clone()).await {
            Some(true) => refuse_a_message_for(git_dir.as_path(), write_half).await,
            // Nothing is answered: the compile is a job of the blocking pool, and the connection closes with this function.
            Some(false) => crate::the_background_commit_helper::landing_commits::service_rules_precompile::warm_in_background(repository),
            None => tell_unavailable(write_half).await,
        },
        Ok(ClientMessage::Withdraw {
            id,
        }) => withdraw(id, write_half, shared).await,
        Ok(ClientMessage::Retire) => {
            // What: The first ask of this service's life queues its retirement;
            //       every later ask is answered with one line and queues nothing.
            // Why:  A client of an older release asks at every pass until the address is free,
            //       so a service that queued a retirement for each ask held a job per ask from one client,
            //       and one client's hundred asks in ten seconds were a hundred jobs of the landing queue.
            //       `swap` is the one place two connections decide it,
            //       so exactly one of them queues and no lock is taken for it.
            if a_client_asked_to_retire.swap(true, std::sync::atomic::Ordering::SeqCst) {
                log(retire_again_line(shared.release.as_str()).as_str());
            } else {
                log(retire_line(shared.release.as_str()).as_str());
                let _queued = shared.queue.send(Job::Retire);
            }
        }
        Err(reason) => {
            warn(format!("refused a request line: {reason}").as_str());
            send(
                write_half,
                &ServiceMessage::Failed {
                    id: String::new(),
                    code: FailureCode::Rejected,
                    cause: None,
                },
            )
            .await;
        }
    };
    return None;
}
