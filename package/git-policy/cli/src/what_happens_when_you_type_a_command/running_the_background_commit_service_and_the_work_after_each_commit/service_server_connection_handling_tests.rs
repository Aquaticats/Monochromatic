//! Controls for a connection when the system refuses every thread:
//! the connection's reads of the journal run on the blocking pool,
//! so a pool that cannot start a thread is the refusal path of the connection task.
//! The refusal is an answer the client reads (`Unavailable`),
//! a withdrawal handed to the landing thread,
//! or a beat without its note,
//! and never a panic of tokio's `spawn_blocking` ("OS can't spawn worker thread"):
//! every blocking call of the service goes through `run_blocking_job`,
//! which catches that panic and gives `NoThreadToStart`.

use super::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard;
use monochromatic_waits_logs_and_checksums::stopping_the_program_at_a_named_step_for_tests::service_fault_hooks_test_support::HoldOnAnyThread;
use monochromatic_waits_logs_and_checksums::stopping_the_program_at_a_named_step_for_tests::service_fault_hooks_test_support as hooks;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_decode_service_answers::decode_service;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client;
use monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    FailureCode,
    HEARTBEAT_EVERY,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_reply::NoteSource;
use monochromatic_waits_logs_and_checksums::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::is_held;
use monochromatic_waits_logs_and_checksums::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::release;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_one_message::answer_request;
#[cfg(test)]
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_the_note_of_a_stuck_landing::StuckNotice;
#[cfg(test)]
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_the_note_of_a_stuck_landing::note_read_point;
#[cfg(test)]
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_the_note_of_a_stuck_landing::stuck_notice;
#[cfg(test)]
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_the_wait_of_a_commit::queue_a_commit;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_what_every_connection_shares::ConnectionShared;
#[cfg(test)]
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_whose_message_it_is::instance_read_point;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::Arrival;
use monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use tokio::io::{
    AsyncBufRead,
    AsyncBufReadExt,
    AsyncWriteExt,
};
use tokio::sync::mpsc::{
    UnboundedReceiver,
    unbounded_channel,
};

/// The instance this control's service serves.
const INSTANCE: &str = "an-instance";

/// The places this control gives the process:
/// two,
/// because a pool of one thread is not the pool an ordinary service runs,
/// and a round that takes every place of it is what the controls of the waiting path must survive.
const CONTROL_PLACES: usize = 2;

/// What a connection of a control shares,
/// and the end where the landing thread would read its queue.
fn shared_in(name: &str) -> (ConnectionShared, UnboundedReceiver<Job>) {
    let journal: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
    let (queue, jobs) = unbounded_channel::<Job>();
    let (work, _wakes) = unbounded_channel::<Wake>();
    let board: Arc<LandingBoard> = LandingBoard::new(journal, Duration::from_secs(60));
    let shared: ConnectionShared = ConnectionShared {
        queue,
        work,
        drawn: crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows::none_yet(),
        board,
        release: String::from("test"),
        instance: Some(String::from(INSTANCE)),
        own_git_dir: None,
    };
    return (shared, jobs);
}

/// A connection's share for a service that was named for one worktree,
/// which is the shipped shape.
fn shared_serving(
    name: &str,
    own_git_dir: PathBuf,
) -> (ConnectionShared, UnboundedReceiver<Job>) {
    let (mut shared, jobs) = shared_in(name);
    shared.own_git_dir = Some(own_git_dir);
    return (shared, jobs);
}

/// What:
///  The one retirement one control's service life holds,
///  made by the control so two controls of a threaded run never share it.
/// Why:
///  A service run makes the value once,
///  for its life,
///  and hands it to every connection it accepts,
///  so a control hands in one of its own for each life it is about,
///  and a control of a second ask hands in the same one twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aRetirementOfItsOwn = () => ({ value: false });
/// ```
fn a_retirement_of_its_own() -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    return std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
}

/// The two ends of a connection:
/// the service's halves and the client's reader.
fn connection() -> (OwnedReadHalf, OwnedWriteHalf, BufReader<UnixStream>) {
    let (service, client) = UnixStream::pair().expect("a connected pair");
    let (read_half, write_half) = service.into_split();
    return (read_half, write_half, BufReader::new(client));
}

/// A message about a Git directory is answered `Unavailable` where the pool cannot look at its instance,
/// and nothing panics.
#[test]
fn where_no_thread_can_start_a_message_about_a_git_directory_is_answered_unavailable() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "where_no_thread_can_start_a_message_about_a_git_directory_is_answered_unavailable",
        || {
            let (shared, _jobs) = shared_in("connection-no-thread-instance");
            let line: String = encode_client(&ClientMessage::Warm {
                git_dir: PathBuf::from("/srv/repo/.git"),
                repository: PathBuf::from("/srv/repo"),
            });
            let ((), _ticks) = with_a_ticker_beside(async {
                let (_read_half, mut write_half, mut client) = connection();
                answer_request(
                    line.as_str(),
                    &mut write_half,
                    &shared,
                    Instant::now(),
                    a_retirement_of_its_own(),
                )
                .await;
                drop(write_half);
                let mut answer: String = String::new();
                client
                    .read_line(&mut answer)
                    .await
                    .expect("an answer arrives");
                assert_eq!(
                    decode_service(answer.trim_end_matches('\n')),
                    Ok(ServiceMessage::Failed {
                        id: String::new(),
                        code: FailureCode::Unavailable,
                        cause: None
                    })
                );
            });
        },
    );
}

/// The positive control of the refusal:
/// with threads available the same message about a Git directory of another instance is refused `Rejected`,
/// so `Unavailable` above comes from the pool's refusal and not from the message.
#[test]
fn with_threads_the_same_message_about_another_instance_is_rejected() {
    let (shared, _jobs) = shared_in("connection-threads-instance");
    let line: String = encode_client(&ClientMessage::Warm {
        git_dir: PathBuf::from("/srv/repo/.git"),
        repository: PathBuf::from("/srv/repo"),
    });
    let ((), _ticks) = with_a_ticker_beside(async {
        let (_read_half, mut write_half, mut client) = connection();
        answer_request(
            line.as_str(),
            &mut write_half,
            &shared,
            Instant::now(),
            a_retirement_of_its_own(),
        )
        .await;
        drop(write_half);
        let mut answer: String = String::new();
        client
            .read_line(&mut answer)
            .await
            .expect("an answer arrives");
        assert_eq!(
            decode_service(answer.trim_end_matches('\n')),
            Ok(ServiceMessage::Failed {
                id: String::new(),
                code: FailureCode::Rejected,
                cause: None
            })
        );
    });
}

/// A withdrawal that the pool cannot decide is handed to the landing thread,
/// which answers between two landings,
/// and nothing panics.
#[test]
fn where_no_thread_can_start_a_withdrawal_goes_to_the_landing_thread() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "where_no_thread_can_start_a_withdrawal_goes_to_the_landing_thread",
        || {
            let (shared, mut jobs) = shared_in("connection-no-thread-withdraw");
            let line: String = encode_client(&ClientMessage::Withdraw {
                id: String::from("a-request"),
            });
            let ((), _ticks) = with_a_ticker_beside(async {
                let (_read_half, mut write_half, _client) = connection();
                // The connection waits for the landing's answer,
                // so it runs beside this body, which plays the landing thread.
                let waiting = answer_request(
                    line.as_str(),
                    &mut write_half,
                    &shared,
                    Instant::now(),
                    a_retirement_of_its_own(),
                );
                let landing = async {
                    loop {
                        if let Ok(job) = jobs.try_recv() {
                            return job;
                        }
                        tokio::time::sleep(Duration::from_millis(1)).await;
                    }
                };
                let (job, _answer) = tokio::join!(
                    async {
                        let job: Job = landing.await;
                        // Dropping the reply is answering the request: the waiting connection ends.
                        if let Job::Withdraw(id, reply) = job {
                            assert_eq!(id, "a-request");
                            drop(reply);
                            return true;
                        }
                        return false;
                    },
                    waiting
                );
                assert!(job, "the withdrawal reached the landing thread's queue");
            });
        },
    );
}

/// A beat's note that the pool cannot read is no note,
/// and the beat itself is still written by the writer.
#[test]
fn where_no_thread_can_start_the_note_of_a_beat_is_left_out() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "where_no_thread_can_start_the_note_of_a_beat_is_left_out",
        || {
            let (shared, _jobs) = shared_in("connection-no-thread-note");
            let ((), _ticks) = with_a_ticker_beside(async {
                let mut notice: StuckNotice =
                    stuck_notice(Arc::clone(&shared.board), Some(String::from("a-request")));
                assert_eq!(notice.note().await, None, "no note, and no panic");
            });
        },
    );
}

/// What the note says once the write a waiting request was told about is over:
///  empty words,
///  by which the client stops saying it is inside that write.
/// Why:
///   A client keeps the words about a write and says them once its wait has mattered,
///  which may be long after the write ended:
///  a commit was told it was inside `git update-ref --stdin` while the index was being updated.
#[test]
fn a_write_that_is_over_is_taken_back() {
    let (shared, _jobs) = shared_in("connection-note-taken-back");
    let ((), _ticks) = with_a_ticker_beside(async {
        let _admitted = shared.board.begin_group(&[String::from("a-request")]);
        let step: PathBuf = shared.board.directory.join(
            monochromatic_waits_logs_and_checksums::recording_the_write_the_program_is_stuck_in::current_step_record::STEP_FILE,
        );
        std::fs::create_dir_all(shared.board.directory.as_path()).expect("the record's folder");
        let now: u128 = monochromatic_waits_logs_and_checksums::recording_the_write_the_program_is_stuck_in::current_step_record::now_millis();
        std::fs::write(step.as_path(), format!("{now}\ngit update-ref --stdin\n\n"))
            .expect("the record of a write");
        let mut notice: StuckNotice =
            stuck_notice(Arc::clone(&shared.board), Some(String::from("a-request")));
        // The first ask of a connection tells of a write that does not end and of nothing else.
        assert_eq!(notice.note().await, None);
        assert!(
            matches!(notice.note().await, Some(ServiceMessage::InsideWrite { text }) if text.contains("git update-ref")),
            "the request is told the write it is inside"
        );
        std::fs::remove_file(step.as_path()).expect("the write ends");
        assert_eq!(
            notice.note().await,
            Some(ServiceMessage::InsideWrite {
                text: String::new()
            }),
            "the write is over, so what was said of it is taken back"
        );
        assert_eq!(notice.note().await, None, "once");
    });
}

/// A request the fake services below never look at,
/// so it needs no repository.
fn a_request_of(
    id: &str
) -> monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest{
    return a_request_at(Path::new("/nowhere/repo/gitdir"), id);
}

/// The same request,
/// naming the Git directory it is about.
fn a_request_at(
    git_dir: &Path,
    id: &str,
) -> monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest{
    return monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest {
        id: String::from(id),
        repository: PathBuf::from("/nowhere"),
        common_dir: PathBuf::from("/nowhere/.git"),
        git_dir: git_dir.to_path_buf(),
        reference: monochromatic_waits_logs_and_checksums::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        base: "a".repeat(40),
        changes: Vec::new(),
        message: String::from("m\n"),
        author: None,
        committer: String::from("T <t@example.invalid> 1793535889 +0000"),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: git_dir.join("index"),
        scratch: git_dir.join("monochromatic-git-policy-cli-service-a-0"),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
}

/// The next message the client reads.
async fn next_line(client: &mut BufReader<UnixStream>) -> ServiceMessage {
    let mut line: String = String::new();
    client.read_line(&mut line).await.expect("a line arrives");
    return decode_service(line.trim_end_matches('\n')).expect("a message");
}

/// What:
///  A commit whose check of the Git directory's name waits is beaten while it waits,
/// and its answer is written after those beats.
/// Why:
///   A client ends a service it has heard nothing from for five seconds and sends the commit again;
/// the check resolves the directory's real path through the filesystem,
/// which under a busy disk took thirty-two seconds in the record of 2026-11-10T17:50:19Z,
/// where six sends of one commit were answered by nothing at all and the commit was
///  reported failed although it landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await nextLine(client)).toBe(heartbeat); expect(await queuedJob).toBeDefined();
/// ```
#[test]
fn a_commit_whose_directory_check_waits_is_beaten_while_it_waits() {
    // Six beats: wide enough that no delay of this loaded machine passes for the wait itself, and a line that never
    //  came is the failure this control names.
    let the_longest_a_beat_may_wait: Duration = HEARTBEAT_EVERY.saturating_mul(6);
    let (shared, mut jobs) = shared_in("connection-slow-directory-check");
    let ((), _ticks) = with_a_ticker_beside(async move {
        let (_read_half, write_half, mut client) = connection();
        // The check answers only when this control lets it, so "while the check waits" is a state and not a duration.
        let (released, held) = tokio::sync::oneshot::channel::<()>();
        let deciding = async move {
            let _released = held.await;
            return Some(false);
        };
        let serving: tokio::task::JoinHandle<()> = tokio::spawn(async move {
            let mut writing: OwnedWriteHalf = write_half;
            queue_a_commit(
                Box::new(a_request_of("slow-check")),
                &mut writing,
                &shared,
                Instant::now(),
                deciding,
            )
            .await;
        });
        // The first line is a beat: the check has not answered, so nothing of the landing has been said yet.
        let first: ServiceMessage =
            tokio::time::timeout(the_longest_a_beat_may_wait, next_line(&mut client))
                .await
                .expect("the beat comes while the check waits");
        assert_eq!(
            first,
            ServiceMessage::Heartbeat,
            "the beat comes while the check waits"
        );
        released.send(()).expect("the check is let go");
        // The request reaches the landing once the check says it is this instance's, and only then is it answered.
        let Job::Commit(request, reply, _arrival) =
            jobs.recv().await.expect("the request is queued")
        else {
            panic!("a commit request is queued");
        };
        // A request the service queued holds the tree its landing has still to read, however long the queue before it takes
        //  (`service_scratch_trees_of_queued_requests.rs`).
        assert!(
            is_held(request.scratch.as_path()),
            "the tree of a queued request is one a collection spares"
        );
        release(request.id.as_str());
        let landed: ServiceMessage = ServiceMessage::Landed {
            id: String::from("slow-check"),
            commit: String::from("c"),
            already: false,
            landing: None,
        };
        reply.send(&landed);
        drop(reply);
        loop {
            let heard: ServiceMessage = next_line(&mut client).await;
            if heard == landed {
                break;
            }
            assert_eq!(
                heard,
                ServiceMessage::Heartbeat,
                "only beats come between the check and the answer"
            );
        }
        serving.await.expect("the connection ends with the answer");
    });
}

/// What:
///  A commit that names this worktree's own Git directory exactly reaches the landing where the system refuses every
/// thread:
/// the instance it belongs to is decided without asking the filesystem.
/// Why:
///   The ask that resolves a directory's real path sits on the answering path of every commit and every wake,
/// and under a
///  busy disk it waited thirty-two seconds in the record of 2026-11-10T17:50:19Z while the client heard nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await queuedJob).toBeDefined(); // and no `Unavailable` answer
/// ```
#[test]
fn where_no_thread_can_start_a_commit_naming_this_worktree_still_reaches_the_landing() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "where_no_thread_can_start_a_commit_naming_this_worktree_still_reaches_the_landing",
        || {
            let own: PathBuf = PathBuf::from("/srv/repo/gitdir");
            let (shared, mut jobs) =
                shared_serving("connection-own-directory-no-thread", own.clone());
            let line: String = encode_client(&ClientMessage::Commit(Box::new(a_request_at(
                own.as_path(),
                "own-directory",
            ))));
            let ((), _ticks) = with_a_ticker_beside(async move {
                let (_read_half, mut write_half, _client) = connection();
                let answered: Option<Job> = tokio::select! {
                    _answered = answer_request(line.as_str(), &mut write_half, &shared, Instant::now(), a_retirement_of_its_own()) => None,
                    queued = jobs.recv() => queued,
                };
                assert!(
                    matches!(answered, Some(Job::Commit(..))),
                    "the request named this worktree and reached the landing"
                );
            });
        },
    );
}

/// What:
///  A commit that arrives on a connection is beaten while the check that decides whose request it is waits,
/// and the answer of that check is written after the beats.
/// Why:
///   A client ends a service it has heard nothing from for five seconds (`HEARTBEAT_SILENCE`,
/// `service_client.rs`) and sends the commit again,
///  and the check resolves a Git directory's real path through the filesystem,
/// which under a busy disk took thirty-two seconds in the record of 2026-11-10T17:50:19Z.
///  The control above proves that `queue_a_commit` beats beside a check it was handed;
/// this one drives the path a real connection takes,
///  where the answer of the first check of a commit used to be awaited before any writer existed,
/// so a check that waited left the client silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await nextLine(client)).toBe(heartbeat); // while the directory check is held
/// ```
#[test]
fn a_commit_sent_over_a_connection_is_beaten_while_its_directory_check_waits() {
    // Six beats: wide enough that no delay of this loaded machine passes for the wait itself.
    let the_longest_a_beat_may_wait: Duration = HEARTBEAT_EVERY.saturating_mul(6);
    let own: PathBuf = PathBuf::from("/srv/repo/gitdir");
    // The identity of the commit this control sends, which also names the note read of its own connection.
    let request_id: &str = "held-check";
    // What: the Git directory this control's request names, which is not this worktree's.
    // Why:  the hold this control arms names the read of this directory, so it is this control's hold and no other
    //       control's (issue 6497).
    let another_worktree: PathBuf = PathBuf::from("/elsewhere/held-check/gitdir");
    let (shared, mut jobs) = shared_serving("connection-held-directory-check", own);
    let line: String = encode_client(&ClientMessage::Commit(Box::new(a_request_at(
        another_worktree.as_path(),
        request_id,
    ))));
    let ((), _ticks) = with_a_ticker_beside(async move {
        let (_read_half, mut write_half, mut client) = connection();
        // The read of the directory's instance answers only when this control lets it go, so "while the check waits" is a
        //  state and not a duration.
        let (reached, reached_wait) = tokio::sync::oneshot::channel::<()>();
        let (let_go, held) = std::sync::mpsc::channel::<()>();
        let held_point: String = instance_read_point(another_worktree.as_path());
        hooks::hold_on_any_thread(HoldOnAnyThread {
            point: held_point,
            reached,
            let_go: held,
        });
        let answering = async {
            answer_request(
                line.as_str(),
                &mut write_half,
                &shared,
                Instant::now(),
                a_retirement_of_its_own(),
            )
            .await;
        };
        let watching = async {
            tokio::time::timeout(the_longest_a_beat_may_wait, reached_wait)
                .await
                .expect("the check of the Git directory reaches its read")
                .expect("the check says it reached its read");
            let while_waiting =
                tokio::time::timeout(the_longest_a_beat_may_wait, next_line(&mut client)).await;
            // The read is let go whatever came, so a run that saw no beat still ends and still reads the answer.
            let_go.send(()).expect("the read is let go");
            let answer: ServiceMessage = next_line(&mut client).await;
            return (while_waiting, answer);
        };
        let ((), (while_waiting, answer)) = tokio::join!(answering, watching);
        assert!(
            jobs.try_recv().is_err(),
            "a commit another instance serves never reaches the landing"
        );
        assert_eq!(
            answer,
            ServiceMessage::Failed {
                id: String::from("held-check"),
                code: FailureCode::Rejected,
                cause: None
            },
            "the answer of the check is written after the beats"
        );
        assert_eq!(
            while_waiting.expect("a beat arrives while the check waits"),
            ServiceMessage::Heartbeat,
            "the beat comes while the check waits"
        );
    });
}

/// What:
///  A commit whose journal note waits is beaten while it waits,
///  more than once,
///  and its answer is written after the note is let go.
/// Why:
///  A client ends a service it has heard nothing from for five seconds (`HEARTBEAT_SILENCE`,
/// `service_client.rs`),
/// sends the commit again,
///  and may report it failed although it landed.
///  Every beat asks the note what the landing thread is inside,
/// and that note reads the journal,
/// which can wait on storage:
///  a beat that asked the note before writing anything would hold back the note,
/// the answer,
///  and the proof of life itself,
/// and a note that is still waiting when the next beat is due would hold back the beats after it.
///  Two beats are read while the note waits,
/// so a holder of the first beat and a writer that never came back to its interval both fail this control.
///  The note is let go here whatever happened,
///  so a run that saw no beat still ends and still reads the answer.
#[test]
fn a_commit_is_beaten_while_the_note_read_waits() {
    // Six beats: wide enough that no delay of this loaded machine passes for the wait itself.
    let the_longest_a_beat_may_wait: Duration = HEARTBEAT_EVERY.saturating_mul(6);
    let own: PathBuf = PathBuf::from("/srv/repo/gitdir");
    // The identity of the commit this control sends, which also names the note read of its own connection.
    let request_id: &str = "held-check-and-note";
    // What: the Git directory this control's request names, which is not this worktree's.
    // Why:  the hold this control arms names the read of this directory, so it is this control's hold and no other
    //       control's (issue 6497).
    let another_worktree: PathBuf = PathBuf::from("/elsewhere/held-check-and-note/gitdir");
    let (shared, mut jobs) = shared_serving("connection-held-instance-and-note", own);
    let line: String = encode_client(&ClientMessage::Commit(Box::new(a_request_at(
        another_worktree.as_path(),
        request_id,
    ))));
    let ((), _ticks) = with_a_ticker_beside(async move {
        let (_read_half, mut write_half, mut client) = connection();
        // The instance read and the note's journal read answer only when this control lets them go, so "while they wait" is a
        //  state and not a duration.
        let (instance_reached, instance_wait) = tokio::sync::oneshot::channel::<()>();
        let (instance_go, instance_held) = std::sync::mpsc::channel::<()>();
        let instance_point: String = instance_read_point(another_worktree.as_path());
        hooks::hold_on_any_thread(HoldOnAnyThread {
            point: instance_point,
            reached: instance_reached,
            let_go: instance_held,
        });
        let (note_reached, note_wait) = tokio::sync::oneshot::channel::<()>();
        let (note_go, note_held) = std::sync::mpsc::channel::<()>();
        let answering = async {
            answer_request(
                line.as_str(),
                &mut write_half,
                &shared,
                Instant::now(),
                a_retirement_of_its_own(),
            )
            .await;
        };
        let watching = async {
            tokio::time::timeout(the_longest_a_beat_may_wait, instance_wait)
                .await
                .expect("the instance read is reached")
                .expect("the instance read says it is reached");
            // The note's hold is armed after the instance read is reached, so this control sees the two states it names one
            //  after the other and the note it waits for is the note of its own beat.
            hooks::hold_on_any_thread(HoldOnAnyThread {
                point: note_read_point(Some(request_id)),
                reached: note_reached,
                let_go: note_held,
            });
            tokio::time::timeout(the_longest_a_beat_may_wait, note_wait)
                .await
                .expect("the note's journal read is reached")
                .expect("the note says it reached its read");
            let mut beats: Vec<ServiceMessage> = Vec::new();
            while beats.len() < 2 {
                let heard: ServiceMessage =
                    tokio::time::timeout(the_longest_a_beat_may_wait, next_line(&mut client))
                        .await
                        .expect("a beat arrives while the instance and journal reads wait");
                beats.push(heard);
            }
            // Both reads are let go before any assertion, so a run that saw no beat still ends and still reads the answer.
            note_go.send(()).expect("the note's read is let go");
            instance_go.send(()).expect("the instance read is let go");
            let answer: ServiceMessage = loop {
                let heard: ServiceMessage =
                    tokio::time::timeout(the_longest_a_beat_may_wait, next_line(&mut client))
                        .await
                        .expect("the answer arrives after both reads are released");
                if heard == ServiceMessage::Heartbeat {
                    continue;
                }
                break heard;
            };
            return (beats, answer);
        };
        let ((), (beats, answer)) = tokio::join!(answering, watching);
        assert!(
            jobs.try_recv().is_err(),
            "a commit another instance serves never reaches the landing"
        );
        assert_eq!(
            answer,
            ServiceMessage::Failed {
                id: String::from("held-check-and-note"),
                code: FailureCode::Rejected,
                cause: None
            }
        );
        assert_eq!(
            beats,
            vec![ServiceMessage::Heartbeat, ServiceMessage::Heartbeat],
            "the note must not gate the beats"
        );
    });
}

/// What:
///  A note read that outlives its beat is waited for again by the beat behind it,
///  and never started over.
/// Why:
///  Every beat asks the journal what the landing thread is inside,
/// and that read can wait on storage:
///  a source that started a read a beat would queue a read a second behind a storage that is already late,
///  each of them holding a thread of the blocking pool that the commits of every other waiting client need,
///  and the words of the read nobody came back to would never be written.
///  The point is held a second time as soon as the first read is reached,
/// so a read started by a later beat is seen here and fails this control;
///  both points are let go before any assertion,
/// so a run that saw a restart still ends and still reads the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(readsStarted).toBe(1); // over three beats
/// ```
#[test]
fn a_note_read_that_outlives_its_beat_is_not_started_again() {
    // Six beats: wide enough that no delay of this loaded machine passes for the wait itself.
    let the_longest_a_beat_may_wait: Duration = HEARTBEAT_EVERY.saturating_mul(6);
    let own: PathBuf = PathBuf::from("/srv/repo/gitdir");
    // The identity of the commit this control sends, which also names the note read of its own connection.
    let request_id: &str = "held-note-read";
    // What: the Git directory this control's request names, which is not this worktree's.
    // Why:  the hold this control arms names the read of this directory, so it is this control's hold and no other
    //       control's (issue 6497).
    let another_worktree: PathBuf = PathBuf::from("/elsewhere/held-note-read/gitdir");
    let (shared, mut jobs) = shared_serving("connection-held-note-read-again", own);
    let line: String = encode_client(&ClientMessage::Commit(Box::new(a_request_at(
        another_worktree.as_path(),
        request_id,
    ))));
    let ((), _ticks) = with_a_ticker_beside(async move {
        let (_read_half, mut write_half, mut client) = connection();
        // The instance read answers only when this control lets it go, so the connection waits where the beats are written.
        let (instance_reached, instance_wait) = tokio::sync::oneshot::channel::<()>();
        let (instance_go, instance_held) = std::sync::mpsc::channel::<()>();
        let instance_point: String = instance_read_point(another_worktree.as_path());
        hooks::hold_on_any_thread(HoldOnAnyThread {
            point: instance_point,
            reached: instance_reached,
            let_go: instance_held,
        });
        let answering = async {
            answer_request(
                line.as_str(),
                &mut write_half,
                &shared,
                Instant::now(),
                a_retirement_of_its_own(),
            )
            .await;
        };
        let watching = async {
            tokio::time::timeout(the_longest_a_beat_may_wait, instance_wait)
                .await
                .expect("the instance read is reached")
                .expect("the instance read says it is reached");
            let (first_reached, first_wait) = tokio::sync::oneshot::channel::<()>();
            let (first_go, first_held) = std::sync::mpsc::channel::<()>();
            hooks::hold_on_any_thread(HoldOnAnyThread {
                point: note_read_point(Some(request_id)),
                reached: first_reached,
                let_go: first_held,
            });
            tokio::time::timeout(the_longest_a_beat_may_wait, first_wait)
                .await
                .expect("a beat's note reaches the journal read")
                .expect("the note says it reached its read");
            // The hold behind the first one: a beat that started its own read reaches the point again and answers it. The
            //  first hold was taken by the read it held, so this second arming of one point stands alone.
            let (second_reached, mut second_reach) = tokio::sync::oneshot::channel::<()>();
            let (second_go, second_held) = std::sync::mpsc::channel::<()>();
            hooks::hold_on_any_thread(HoldOnAnyThread {
                point: note_read_point(Some(request_id)),
                reached: second_reached,
                let_go: second_held,
            });
            let mut beats: usize = 0;
            while beats < 3 {
                let heard: ServiceMessage =
                    tokio::time::timeout(the_longest_a_beat_may_wait, next_line(&mut client))
                        .await
                        .expect("a beat arrives while the note's read waits");
                assert_eq!(
                    heard,
                    ServiceMessage::Heartbeat,
                    "only beats come while the note's read waits"
                );
                beats += 1;
            }
            let restarted: bool = second_reach.try_recv().is_ok();
            // Both holds and the instance read are let go before any assertion, so a failed run still ends and still reads the
            //  answer; a hold nobody took answers its send with an error, which is no failure of this control.
            let _unheld: Result<(), _> = second_go.send(());
            first_go.send(()).expect("the first note read is let go");
            instance_go.send(()).expect("the instance read is let go");
            let answer: ServiceMessage = loop {
                let heard: ServiceMessage =
                    tokio::time::timeout(the_longest_a_beat_may_wait, next_line(&mut client))
                        .await
                        .expect("the answer arrives after both reads are released");
                if heard == ServiceMessage::Heartbeat {
                    continue;
                }
                break heard;
            };
            return (restarted, answer);
        };
        let ((), (restarted, answer)) = tokio::join!(answering, watching);
        assert!(
            jobs.try_recv().is_err(),
            "a commit another instance serves never reaches the landing"
        );
        assert_eq!(
            answer,
            ServiceMessage::Failed {
                id: String::from("held-note-read"),
                code: FailureCode::Rejected,
                cause: None
            }
        );
        assert!(
            !restarted,
            "the beat behind a slow note read waits for the read it found instead of starting another"
        );
    });
}

/// POSITIVE CONTROL of the check itself:
/// with threads available,
/// a commit naming another worktree is refused `Rejected`,
/// so the queueing above comes from the name and not from the check being skipped for every request.
#[test]
fn with_threads_a_commit_naming_another_worktree_is_rejected() {
    let own: PathBuf = PathBuf::from("/srv/repo/gitdir");
    let (shared, mut jobs) = shared_serving("connection-other-directory", own);
    let line: String = encode_client(&ClientMessage::Commit(Box::new(a_request_at(
        Path::new("/elsewhere/repo/gitdir"),
        "other-directory",
    ))));
    let ((), _ticks) = with_a_ticker_beside(async move {
        let (_read_half, mut write_half, mut client) = connection();
        answer_request(
            line.as_str(),
            &mut write_half,
            &shared,
            Instant::now(),
            a_retirement_of_its_own(),
        )
        .await;
        drop(write_half);
        assert!(
            jobs.try_recv().is_err(),
            "a request for another worktree never reaches the landing"
        );
        assert_eq!(
            next_line(&mut client).await,
            ServiceMessage::Failed {
                id: String::from("other-directory"),
                code: FailureCode::Rejected,
                cause: None
            },
            "the refusal is written where the client reads it"
        );
    });
}

/// What:
///  A commit's question about a drawn shadow is answered while the landing thread holds a batch it has not begun,
///  the tree leaves the stock with that answer,
///  and the question takes no place in the landing's queue.
/// Why:
///   A commit's wait for its tree must not grow while another commit lands,
///  which is the first of the record's four cons for the option the owner chose.
///  The landing thread here holds one job and has taken nothing,
///  which is a landing under way from the answering side,
///  and the answer still comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// queue.send(aCommit); expect(await askForTheTree()).toEqual({ type: 'drawn', tree }); expect(jobs.tryRecv()).toBe(theCommit);
/// ```
#[test]
fn a_question_for_a_drawn_shadow_is_answered_while_the_landing_thread_holds_a_batch() {
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("connection-shadow-answer");
    let git_dir: PathBuf = root.join("gitdir");
    let drawn: PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::drawn_root_for(root.as_path(), git_dir.as_path())
            .join("drawn-00000000000000000000000000000003");
    std::fs::create_dir_all(drawn.as_path()).expect("a drawn tree");
    // The instance is named for the Git directory the question names, so the answer is this service's to give without
    //  asking the filesystem whose the directory is.
    let (shared, mut jobs) = shared_serving("connection-shadow-answer", git_dir.clone());
    shared.drawn.note_ready(drawn.clone());
    let scratch: PathBuf = git_dir
        .join("monochromatic-git-policy-cli-scratch")
        .join("monochromatic-git-policy-cli-service-ask-0");
    std::fs::create_dir_all(
        scratch
            .parent()
            .expect("the scratch place")
            .to_path_buf()
            .as_path(),
    )
    .expect("the scratch place");
    let asked: String = encode_client(&ClientMessage::Shadow {
        git_dir: git_dir.clone(),
        scratch: scratch.clone(),
    });
    // A commit the landing thread has been given and has not begun to land.
    let (reply, _messages) = crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_reply::Reply::new();
    let busy = Job::Commit(
        Box::new(a_request_at(git_dir.as_path(), "the-commit-in-the-landing")),
        reply,
        Arrival {
            accepted: Instant::now(),
            read: Duration::ZERO,
        },
    );
    assert!(
        shared.queue.send(busy).is_ok(),
        "one commit is in the landing thread's hands"
    );
    let ((), _ticks) = with_a_ticker_beside(async move {
        let (_read_half, mut write_half, mut client) = connection();
        answer_request(
            asked.as_str(),
            &mut write_half,
            &shared,
            Instant::now(),
            a_retirement_of_its_own(),
        )
        .await;
        drop(write_half);
        assert_eq!(
            next_line(&mut client).await,
            ServiceMessage::Drawn {
                tree: drawn.clone()
            },
            "the tree is the answer while the landing holds a batch"
        );
        // A second commit that asks now is told there is none: the first one's tree left the stock with its answer.
        let again: String = encode_client(&ClientMessage::Shadow {
            git_dir,
            scratch,
        });
        let (_second_read, mut second_write, mut second_client) = connection();
        answer_request(
            again.as_str(),
            &mut second_write,
            &shared,
            Instant::now(),
            a_retirement_of_its_own(),
        )
        .await;
        drop(second_write);
        assert_eq!(
            next_line(&mut second_client).await,
            ServiceMessage::NoShadow,
            "one tree answers one commit"
        );
    });
    assert!(
        matches!(jobs.try_recv(), Ok(Job::Commit(..))),
        "the landing's own job is still the queue's whole"
    );
    assert!(
        jobs.try_recv().is_err(),
        "the question took no place in the landing's queue"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// Wait for this control's other threads at `barrier`,
/// within the window a client's silence is measured in.
/// Why a helper:
///  a barrier's wait has no ending of its own,
///  and `finished_within_at` is where that ending is written as one argument list the source guard reads.
fn met_at_the_barrier(barrier: Arc<std::sync::Barrier>) -> Option<std::sync::BarrierWaitResult> {
    return finished_within_at(HEARTBEAT_SILENCE, move || return barrier.wait());
}

/// The next message a client reads on either half of a connection.
async fn a_line<Reader: AsyncBufRead + Unpin>(reader: &mut Reader) -> ServiceMessage {
    let mut line: String = String::new();
    reader.read_line(&mut line).await.expect("a line arrives");
    return decode_service(line.trim_end_matches('\n')).expect("a message");
}

/// What:
///  Holds every place of the process's blocking pool with a job that waits,
/// as a round of the after-commit work holds them while it empties a trash.
/// Why:
///  The state the control needs is "the pool is full",
/// not a duration,
/// so each job says it has its place and waits for the barrier the caller holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gate = holdEveryPlace(places); // await each job's word, then gate.wait() to let them go
/// ```
async fn hold_every_place(places: usize) -> Arc<std::sync::Barrier> {
    let gate: Arc<std::sync::Barrier> = Arc::new(std::sync::Barrier::new(places + 1));
    let mut entered: Vec<tokio::sync::oneshot::Receiver<()>> = Vec::with_capacity(places);
    for _place in 0..places {
        let (said, said_waits) = tokio::sync::oneshot::channel::<()>();
        entered.push(said_waits);
        let held_by_this_job: Arc<std::sync::Barrier> = Arc::clone(&gate);
        let _holding = tokio::spawn(async move {
            let _held = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget(
                move || {
                    let _said = said.send(());
                    // What: the job holds its place until the caller lets every place go, under the file's window.
                    // Why:  a barrier wait has no ending of its own, so a caller that never released it would hold this
                    //       job — and the pool it occupies — for ever.
                    let _met = met_at_the_barrier(held_by_this_job);
                },
            )
            .await;
        });
    }
    for said_waits in entered {
        tokio::time::timeout(HEARTBEAT_SILENCE, said_waits)
            .await
            .expect("a place of the pool is held")
            .expect("the job that holds a place says so");
    }
    return gate;
}

/// What:
///  A client is greeted and beaten within its own silence window while every place of the process's blocking pool is held,
/// as a round of the after-commit work holds them while it empties a trash.
/// Why:
///   The beat asks the landing's board for the note it writes,
/// and that read is a job of the blocking pool
/// (`service_busy.rs`);
/// a round's trash removals are jobs of the same pool,
/// one per entry
///  (`worktree_trash_entries.rs`),
/// so a beat that waits for its note waits for a place the round's own work holds,
/// and the client hears nothing.
/// Measured in production on 2026-11-10:
/// 27 to 32 s of silence while a round was busy,
/// five silent windows of five seconds,
///  and the same commit sent six times
/// (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
/// The client ends a service it has heard nothing from for `HEARTBEAT_SILENCE`,
/// so the greeting and the beat must never wait for a place the round's work holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gate = await holdEveryPlace(places); expect(await aLine(client)).toBe(welcome); expect(await within(SILENCE, aLine(client))).toBe(heartbeat); gate.wait();
/// ```
#[test]
fn a_client_is_greeted_and_beaten_while_every_place_of_the_pool_is_held() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_client_is_greeted_and_beaten_while_every_place_of_the_pool_is_held",
        || {
            let places: usize = CONTROL_PLACES;
            let _room: usize = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::room_for_blocking_jobs_in_a_control::for_a_control(places);
            let (shared, mut jobs) =
                shared_serving("connection-held-pool", PathBuf::from("/srv/repo/gitdir"));
            let mut request_line: String = encode_client(&ClientMessage::Commit(Box::new(
                a_request_at(Path::new("/srv/repo/gitdir"), "held-pool"),
            )));
            request_line.push('\n');
            let outcome = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async move {
        let gate: Arc<std::sync::Barrier> = hold_every_place(places).await;
        // The client connects and sends a commit that names this worktree's own Git directory, which is the shape every
        //  commit of a service that knows its worktree has: the check of whose the request is asks no thread.
        let (service, client_stream) = UnixStream::pair().expect("a connected pair");
        let (client_read, mut client_write) = client_stream.into_split();
        let mut client = BufReader::new(client_read);
        let serving = tokio::spawn(handle_connection(
            service,
            shared,
            a_retirement_of_its_own(),
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        ));
        let greeting = tokio::time::timeout(HEARTBEAT_SILENCE, a_line(&mut client)).await.expect("the service greets the client while every place is held");
        assert!(matches!(greeting, ServiceMessage::Welcome { .. }), "the greeting is the first line, whatever the pool is doing");
        client_write.write_all(request_line.as_bytes()).await.expect("the client sends its request");
        // The beat is the proof of life the client's wait rests on, so it is the first thing this control asks for.
        let beaten = tokio::time::timeout(HEARTBEAT_SILENCE, a_line(&mut client)).await;
        let beat: ServiceMessage = beaten.expect("a beat arrives while every place of the pool is held, though the note of a beat cannot be read");
        assert_eq!(beat, ServiceMessage::Heartbeat, "the beat never waits for a place the round's work holds");
        let queued = tokio::time::timeout(HEARTBEAT_SILENCE, jobs.recv()).await.expect("the request reaches the landing although every place is held");
        let Job::Commit(_request, reply, _arrival) = queued.expect("a commit request is queued") else {
            panic!("a commit request is queued");
        };
        let landed: ServiceMessage = ServiceMessage::Landed { id: String::from("held-pool"), commit: String::from("c"), already: false, landing: None };
        reply.send(&landed);
        drop(reply);
        let answered = tokio::time::timeout(HEARTBEAT_SILENCE, async {
            loop {
                let heard: ServiceMessage = a_line(&mut client).await;
                if heard == landed {
                    return heard;
                }
            }
        })
        .await
        .expect("the answer arrives");
        // What: every place is let go, under the file's own window.
        // Why:  the barrier has no ending of its own, so a job that never arrived would hold this control for ever.
        assert!(
            met_at_the_barrier(gate).is_some(),
            "every place is let go within {HEARTBEAT_SILENCE:?}"
        );
        let _joined = tokio::time::timeout(HEARTBEAT_SILENCE, serving).await;
        return answered;
    })
    .expect("the process runtime runs this control");
            assert_eq!(
                outcome,
                ServiceMessage::Landed {
                    id: String::from("held-pool"),
                    commit: String::from("c"),
                    already: false,
                    landing: None
                },
                "the answer is written while every place is held"
            );
        },
    );
}

/// What:
///  A service told that a push record of its own worktree can no longer run gives up that record's values,
///  and keeps its sibling's,
/// and the same message about another worktree is refused and forgets nothing.
/// Why:
///   The three lines of that arm are what turns a one-way message into the memory holding no credential:
///  nothing else checks them,
///  because the seam and the protocol around them are controlled elsewhere
///  (a Claude Sonnet review of this branch,
///  its low that the handler had no control of its own).
///   The sibling and the other worktree are the control:
///  they prove the arm forgets exactly the records it was told,
/// and that a refusal is not a forget.
#[test]
fn a_service_gives_up_the_values_of_the_records_a_forget_message_names() {
    use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::{
        held,
        remember,
    };
    use monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms;
    let own: PathBuf = PathBuf::from("/srv/repo/gitdir");
    let elsewhere: PathBuf = PathBuf::from("/srv/other-repo/gitdir");
    let (shared, _jobs) = shared_serving("connection-forget-programs", own.clone());
    let programs = PushPrograms {
        variables: vec![(String::from("PATH"), String::from("/srv/repo/bin"))],
        not_text: Vec::new(),
        transport: false,
    };
    let named: String =
        String::from("push-0123456789abcdef0123456789abcdef01234567-0123456789abcdef");
    let sibling: String =
        String::from("push-89abcdef0123456789abcdef0123456789abcdef-0123456789abcdef");
    let foreign: String =
        String::from("push-456789abcdef0123456789abcdef0123456789ab-fedcba9876543210");
    // Every value is held against a record of one worktree, so a message for one worktree can be told from the other by what
    //  it leaves behind alone.
    remember(own.as_path(), named.as_str(), programs.clone());
    remember(own.as_path(), sibling.as_str(), programs.clone());
    remember(elsewhere.as_path(), foreign.as_str(), programs);
    let ((), _ticks) = with_a_ticker_beside(async {
        let line: String = encode_client(&ClientMessage::ForgetPrograms {
            git_dir: own.clone(),
            records: vec![named.clone()],
        });
        let (_read_half, mut write_half, _client) = connection();
        answer_request(
            line.as_str(),
            &mut write_half,
            &shared,
            Instant::now(),
            a_retirement_of_its_own(),
        )
        .await;
        drop(write_half);
    });
    assert_eq!(
        held(own.as_path(), named.as_str()),
        None,
        "the record the message named can no longer run, so its values are gone"
    );
    assert!(
        held(own.as_path(), sibling.as_str()).is_some(),
        "a record of the same worktree the message left out keeps its values"
    );
    assert!(
        held(elsewhere.as_path(), foreign.as_str()).is_some(),
        "another worktree's values are none of this message's"
    );
    // The control of the arm: a message about another worktree is refused, and what it names keeps its values.
    let ((), _refusal_ticks) = with_a_ticker_beside(async {
        let line: String = encode_client(&ClientMessage::ForgetPrograms {
            git_dir: elsewhere.clone(),
            records: vec![foreign.clone()],
        });
        let (_read_half, mut write_half, mut client) = connection();
        answer_request(
            line.as_str(),
            &mut write_half,
            &shared,
            Instant::now(),
            a_retirement_of_its_own(),
        )
        .await;
        drop(write_half);
        assert_eq!(
            next_line(&mut client).await,
            ServiceMessage::Failed {
                id: String::new(),
                code: FailureCode::Rejected,
                cause: None
            },
            "a message for another instance is refused"
        );
    });
    assert!(
        held(elsewhere.as_path(), foreign.as_str()).is_some(),
        "a refused message forgets nothing"
    );
    // Leave the process's memory as it was found for the controls that run beside this one.
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(own.as_path());
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(elsewhere.as_path());
}

/// What:
/// A second retire in one service's life queues nothing,
/// and the service says so in one line.
/// Why:
/// A service of an older release is asked to leave at every pass of the client that meets it,
/// because that client keeps asking until the address is free,
/// and every ask queued a retirement of its own:
/// the audit of a changeover measured one client's hundred asks in ten seconds,
/// each a job of the landing queue.
/// What a service's life holds is one retirement,
/// so the first ask settles it and every later one costs one line and nothing else.
/// Nothing is answered to the client that asked again:
/// an ask is answered by the service going,
/// and a second answer would be a promise the service has already made once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await answerRequest('retire'); await answerRequest('retire');
/// expect(jobs).toEqual(['Retire']); expect(lines.filter((l) => l.includes('queues nothing'))).toHaveLength(1);
/// ```
#[test]
fn a_second_retire_in_one_service_life_queues_nothing_and_says_so() {
    let (shared, mut jobs) = shared_in("connection-one-retire-a-life");
    let line: String = encode_client(&ClientMessage::Retire);
    // What: The one retirement this control's service life holds, handed to both asks as one run hands it to every
    //       connection.
    // Why:  Two values would be two lives, and the control would prove nothing about a second ask of one life.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retirement = aRetirementOfItsOwn();
    // ```
    let retirement: std::sync::Arc<std::sync::atomic::AtomicBool> = a_retirement_of_its_own();
    // What:
    // The service's own lines while the two asks are read,
    // which this thread sees because it runs them.
    // Why:
    // The line that says a second ask was refused is the only answer there is to it,
    // so a control reads it here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = capture(() => { await answerRequest('retire'); await answerRequest('retire'); });
    // ```
    let lines: Vec<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
            let ((), _ticks) = with_a_ticker_beside(async {
                let (_read_half, mut write_half, _client) = connection();
                answer_request(
                    line.as_str(),
                    &mut write_half,
                    &shared,
                    Instant::now(),
                    std::sync::Arc::clone(&retirement),
                )
                .await;
                answer_request(
                    line.as_str(),
                    &mut write_half,
                    &shared,
                    Instant::now(),
                    retirement,
                )
                .await;
            });
        });
    // What:
    // One retirement queued,
    // and nothing else.
    // Why:
    // A job of the landing queue is the cost the second ask must not pay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(jobs).toHaveLength(1); expect(jobs[0]).toBe('Retire');
    // ```
    let mut retirements: usize = 0;
    let mut other_jobs: usize = 0;
    while let Ok(job) = jobs.try_recv() {
        match job {
            Job::Retire => retirements += 1,
            _another => other_jobs += 1,
        }
    }
    assert_eq!(
        (retirements, other_jobs),
        (1, 0),
        "one retirement was queued for the life, and no other job"
    );
    let asked: Vec<&str> = lines
        .iter()
        .map(|entry| {
            return entry.message.as_str();
        })
        .collect();
    assert_eq!(
        asked
            .iter()
            .filter(|message| {
                return message.contains("retire requested by a client");
            })
            .count(),
        1,
        "the service said it was asked to leave once: {asked:?}"
    );
    assert_eq!(
        asked
            .iter()
            .filter(|message| {
                return message.contains("queues nothing");
            })
            .count(),
        1,
        "and said the second ask was refused: {asked:?}"
    );
}

/// What:
///  A service that is ending answers a work wake that it does not take it,
///  so the add relinks its worktree itself instead of waiting for a claim that will not come.
/// Why:
///  The after-commit work loop stops reading its queue at a stop,
/// and a connection that closed without an answer would read as the service holding the record.
#[test]
fn a_stopping_service_answers_a_work_wake_that_it_does_not_take_it() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_stopping_service_answers_a_work_wake_that_it_does_not_take_it",
        || {
            monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::prepare_to_notice()
                .expect("the stop can be noticed");
            assert!(
                monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::record_from_a_signal_handler(libc::SIGTERM),
                "the stop is recorded"
            );
            let (shared, _jobs) = shared_in("connection-work-stopping");
            let line: String = encode_client(&ClientMessage::Work {
                git_dir: PathBuf::from("/srv/repo/.git"),
                review_key: None,
                push_programs: Vec::new(),
            });
            let ((), _ticks) = with_a_ticker_beside(async {
                let (_read_half, mut write_half, mut client) = connection();
                answer_request(
                    line.as_str(),
                    &mut write_half,
                    &shared,
                    Instant::now(),
                    a_retirement_of_its_own(),
                )
                .await;
                drop(write_half);
                let mut answer: String = String::new();
                client
                    .read_line(&mut answer)
                    .await
                    .expect("an answer arrives");
                assert_eq!(
                    decode_service(answer.trim_end_matches('\n')),
                    Ok(ServiceMessage::Failed {
                        id: String::new(),
                        code: FailureCode::Unavailable,
                        cause: None
                    })
                );
            });
        },
    );
}
