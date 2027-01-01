//! What:
//!  Controls for a service on its way out:
//!  a service asked to retire leaves while the syncs of the landings it already answered still wait,
//!  so the client that asked it to retire is answered inside the wait it gives.
//! Why:
//!   The exit of the serving loop waited for the background queue of the landing's records
//!  (`service_durable::drain`,
//!  with no deadline),
//!  so a service asked to retire while a batch of those syncs still waited stayed until the queue emptied.
//!  The client that asked gives the service `START_WAIT` and then goes on without it
//!  (`service_client_listen_and_ask_to_retire.rs`,
//!  `ask_to_retire`),
//!  and the owner's rule is "nothing should ever wait forever or indefinitely".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hold the point before a batch of syncs -> queue a batch -> ask the service to retire
//! // expect the serving thread gone inside the client's own wait
//! ```

use super::*;
use crate::waiting_your_turn_to_change_git_files::deciding_whether_a_commit_waits_for_the_disk::service_durable::{
    begin,
    flush_file,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::BEFORE_A_BATCHES_SYNCS;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::read_message;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    HEARTBEAT_EVERY,
    ServiceMessage,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_batch_and_idle_limits::IDLE_EXIT;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_serve_settings::ServeSettings;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
use std::io::{
    BufReader,
    Write,
};
use std::os::unix::net::UnixStream;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `START_WAIT` is the client's own wait for a service it asked to retire,
///     as a `Duration` of whole seconds.
/// Why:
///      this control holds a service to the same wait its client gives it,
///      so a service that leaves only after its whole queue of syncs has landed fails here,
///      and the number is the client's own rather than a figure of this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_WAIT: number = 10_000; // milliseconds
/// ```
const START_WAIT: Duration = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::START_WAIT;

/// The longest a socket's path may be on this kernel:
/// one byte under the 108 bytes a `sockaddr_un` holds for `sun_path`.
const LONGEST_SOCKET_PATH: usize = 107;

/// The room the socket's own name takes below the folder it stands in,
/// which is its one character and the slash before it.
const SOCKET_NAME_ROOM: usize = 2;

/// The name of the one record the queued batch flushes.
const A_RECORD: &str = "record";

/// How long the control waits between looks at the serving thread:
/// a poll of its own,
/// never the code's promise.
const A_LOOK: Duration = Duration::from_millis(10);

/// What:
///  A folder of this test's own whose socket path fits a socket address.
/// Why:
///   A socket path holds about a hundred bytes,
///  and a fixture root the person points the tests at would not leave room for one;
///  the folder is removed with this thread's fixtures however the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = runtimeDirectoryParent('sx-', LONGEST_SOCKET_PATH - SOCKET_NAME_ROOM);
/// ```
fn socket_folder() -> PathBuf {
    return runtime_directory_parent("sx-", LONGEST_SOCKET_PATH - SOCKET_NAME_ROOM);
}

/// What:
///  Holds the point the background task reaches before it makes a batch of a landing's syncs,
///  and answers the end that lets it go and the flag that says the batch arrived there.
/// Why:
///   The state the exit must not wait for is a batch that is still waiting,
///  and a sync's own length is the disk's;
///  a hold turns that length into a state the control states and then lets go.
/// The flag is set by a task of the runtime,
///  so the control's own thread waits for it with a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { letGo, arrived } = holdBeforeABatchIsSynced();
/// ```
fn hold_before_a_batch_is_synced() -> (tokio::sync::oneshot::Sender<()>, Arc<AtomicBool>) {
    // What:     the two ends of the hold: the one the reaching task says it arrived on, and the one that lets it go.
    // Why:      the task that makes a batch's syncs is one of the runtime's, so a control cannot hold it on its own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { send: reached, recv: reachedWait } = oneshot(); const { send: letGo, recv: held } = oneshot();
    // ```
    let (reached, reached_wait) = tokio::sync::oneshot::channel::<()>();
    let (let_go, held) = tokio::sync::oneshot::channel::<()>();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::hold_awaiting_on_any_thread(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::HoldAwaitingOnAnyThread {
            point: String::from(BEFORE_A_BATCHES_SYNCS),
            reached,
            let_go: held,
        },
    );
    // What:     the flag the task of the runtime sets once the batch is inside the point.
    // Why:      an `AtomicBool` is shared between two threads with no lock, and its sibling `bool` cannot be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrived = { value: false }; // shared with the watcher below
    // ```
    let arrived: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let told: Arc<AtomicBool> = Arc::clone(&arrived);
    // What:     the task that waits for the reach and sets the flag, so the control's thread reads a plain bool.
    // Why:      awaiting a runtime channel needs a runtime, and the control's thread is not one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(async () => { await reachedWait; told.value = true; });
    // ```
    let _watching = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
        let _said = reached_wait.await;
        told.store(true, Ordering::SeqCst);
    })
    .expect("the runtime has a worker to wait for the reach");
    return (let_go, arrived);
}

/// What:
///  Asks the service at `socket` to retire,
///  and proves it greeted this client first.
/// Why:
///   A retire is a line of the protocol,
///  so the connection is greeted before it carries one,
///  and a client that sent it to a service that never answered would prove nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stream = await connect(socket); await greeting(stream); stream.write(encodeClient(retire) + '\n');
/// ```
fn retire(socket: &Path) {
    // What:     the connection to the service, and a second handle to read its answers from.
    // Why:      the writer sends the retire line while the reader takes the greeting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = await connect(socket); const reader = makeReader(stream);
    // ```
    let stream: UnixStream = UnixStream::connect(socket).expect("the service listens");
    let _timeout = stream.set_read_timeout(Some(HEARTBEAT_EVERY * 5));
    let mut reader: BufReader<UnixStream> = BufReader::new(
        stream
            .try_clone()
            .expect("a second handle on the connection"),
    );
    // What:     the greeting the service sends before it reads any request.
    // Why:      a retire sent to a service that never greeted was never reached, and the wait would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await readMessage(reader)).toMatchObject({ welcome: {} });
    // ```
    let greeted: bool = matches!(
        read_message(&mut reader),
        Some(ServiceMessage::Welcome { .. })
    );
    assert!(
        greeted,
        "the service greets a client that connects to ask it to retire"
    );
    let mut line: String = encode_client(&ClientMessage::Retire);
    line.push('\n');
    (&stream)
        .write_all(line.as_bytes())
        .expect("the retire reaches the service");
}

/// What:
///  Waits at most `window` for a serving thread to end,
///  and says whether it did.
/// Why:
///   The claim is that the service leaves inside the wait its client gives it,
///  so the window is that client's own constant and never a figure of this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = await untilFinished(serving, START_WAIT);
/// ```
fn ends_within(
    thread: std::thread::JoinHandle<()>,
    window: Duration,
) -> bool {
    let began: Instant = Instant::now();
    while !thread.is_finished() {
        if began.elapsed() >= window {
            return false;
        }
        std::thread::sleep(A_LOOK);
    }
    let _joined = thread.join();
    return true;
}

/// What:
///  A service asked to retire while a batch of its landings' syncs waits leaves inside the wait the client that asked gives it.
/// Why:
///   The client that asks a service to retire waits `START_WAIT` for the address to be free,
///  and then goes on without it;
///  the exit's wait for its sync queue is not something that client can see,
///  so a queue that still holds a batch decided when the service left
///  (`service_server_shutdown_after_a_stop.rs`,
///  `retire_service`).
#[test]
fn a_service_asked_to_retire_leaves_with_the_syncs_of_its_answers_still_waiting() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_service_asked_to_retire_leaves_with_the_syncs_of_its_answers_still_waiting",
        || {
            let root: PathBuf = fixture("service-leaves-with-a-waiting-sync");
            let journal: PathBuf = root.join("journal");
            std::fs::create_dir_all(journal.as_path()).expect("journal");
            // The batch needs one file to flush;
            // nothing reads its bytes.
            let record: PathBuf = root.join(A_RECORD);
            std::fs::write(&record, b"record").expect("record");
            let socket: PathBuf = socket_folder().join("s");
            let listener: UnixListener = UnixListener::bind(socket.as_path()).expect("bind");
            let context: LandContext = LandContext {
                git: git_context(),
                journal: journal.clone(),
                on_objects_written: None,
                lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
            };
            let settings: ServeSettings = ServeSettings::new(IDLE_EXIT);
            // The point is held before the batch is queued, so the batch waits there instead of being synced at once.
            let (let_go, arrived) = hold_before_a_batch_is_synced();
            let serving = std::thread::spawn(move || {
                serve(listener, &context, &settings);
            });
            let file = std::fs::File::open(record.as_path()).expect("the record's handle");
            crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
                let deferral = begin(false);
                flush_file(&file, "the exit control's record").expect("queued");
                deferral.settle(true);
            });
            assert!(
                wait_until(&|| {
                    return arrived.load(Ordering::SeqCst);
                }),
                "the batch of the landing's syncs never reached the held point, so no batch was waiting when the service was asked to retire"
            );
            retire(socket.as_path());
            assert!(
                ends_within(serving, START_WAIT),
                "a service asked to retire did not leave within the {START_WAIT:?} its client waits, because its queue of syncs still held it"
            );
            // The batch goes on, so the child ends with nothing of the control's still waiting.
            let _released = let_go.send(());
            remove(root.as_path());
        },
    );
}
