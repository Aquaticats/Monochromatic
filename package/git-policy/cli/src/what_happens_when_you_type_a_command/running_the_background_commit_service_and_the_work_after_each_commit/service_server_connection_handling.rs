//! What:
//!  Handles one client connection of the commit service:
//! reads the request line within the read timeout,
//! checks who sent it,
//! answers messages that need no landing,
//! and queues the rest;
//! also the note that tells a waiting client what the landing thread is stuck in.
//! Why:
//!  Each connection runs as a task of its own (`doc/planning/git-policy-cli-full-tokio.md`,
//! step T10),
//! so a client that waits costs memory and no thread.
//!
//! The parts of this connection,
//! each a file of this folder,
//! in the order they build on each other:
//!
//! - `service_server_connection_handling_what_every_connection_shares.rs`:
//!   the queues,
//!   the board and the drawn shadows one service run hands every connection.
//! - `service_server_connection_handling_the_note_of_a_stuck_landing.rs`:
//!   the note a beat sends about what the landing is stuck in.
//! - `service_server_connection_handling_whose_message_it_is.rs`:
//!   whether a message is this instance's own,
//!   and the words for the ones it is not.
//! - `service_server_connection_handling_the_wait_of_a_commit.rs`:
//!   a queued commit answered with beats,
//!   and a withdrawal answered the same way.
//! - `service_server_connection_handling_one_message.rs`:
//!   what one decoded line of a connection comes to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! server.on('connection', (socket) => handleConnection(socket, shared));
//! ```
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_one_message::answer_request;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_what_every_connection_shares::ConnectionShared;

use monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    MAX_LINE_BYTES,
    PROTOCOL_VERSION,
    ServiceMessage,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::send;
use std::time::{
    Duration,
    Instant,
};
use tokio::io::{
    AsyncBufReadExt,
    AsyncReadExt,
    BufReader,
};
use tokio::net::UnixStream;
use tokio::net::unix::{
    OwnedReadHalf,
    OwnedWriteHalf,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// How long a connection may take to send its request line before it is dropped.
pub const REQUEST_READ_TIMEOUT: Duration = Duration::from_secs(10);

/// How long the service keeps its claim on a drawn tree after answering with it,
/// while it waits for the client either to take its own claim and close the connection or to die.
/// Why:
///   The client takes its own claim as it reads the answer and closes the connection when it does,
///  so a client killed between the answer and that claim closes it by dying and leaves a tree nobody holds,
///  which the sweep collects a bound later;
///  a client that took its claim does not need the service's,
/// and the tree stays the commit's own.
///  Measured:
///  an answer to this question took at most 1.684 ms in 3,000 round trips,
///  and the commit's claim follows the answer with no other work between them.
///  The wait is bounded,
/// so a client that neither claims nor dies costs this task the bound and no more.
pub(crate) const THE_CLIENTS_CLAIM_IS_WAITED_FOR: Duration = Duration::from_secs(5);

/// The user id of the process on the other end of a connection.
fn user_of(credentials: tokio::net::unix::UCred) -> u32 {
    return credentials.uid();
}

/// Reads one request line from a new connection,
/// checks who sent it,
/// and queues it.
/// The run's one retirement is handed to it as well,
/// so a second ask of one client queues nothing.
pub(crate) async fn handle_connection(
    stream: UnixStream,
    shared: ConnectionShared,
    a_client_asked_to_retire: std::sync::Arc<std::sync::atomic::AtomicBool>,
    request_seen: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    let accepted: Instant = Instant::now();
    // What: The service took this connection, which is the first step of one request on the service's side.
    // Why:  A control reads this beside the client's own connect, so a late greeting is told from a connection the acceptor did
    //        not take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(shared.board.directory, 'service/connection-taken');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        shared.board.directory.as_path(),
        "service/connection-taken",
    );
    let sender_user: Option<u32> = stream.peer_cred().ok().map(user_of);
    // What: Another account's process is told nothing at all, not even which release this service is.
    // Why:  A socket file is protected by the directory it stands in, and an abstract name has no file and no permission
    //       bits (`service_address_of_a_worktree.rs`), so the kernel's word about who took the connection is what keeps
    //       every other account out. Greeting first told such a process the release of this wrapper, and the check that
    //       followed read no byte of its request either.
    if sender_user != Some(rustix::process::geteuid().as_raw()) {
        return;
    }
    let (first_half, mut write_half): (OwnedReadHalf, OwnedWriteHalf) = stream.into_split();
    send(
        &mut write_half,
        &ServiceMessage::Welcome {
            version: PROTOCOL_VERSION,
            release: Some(shared.release.clone()),
        },
    )
    .await;
    // What: The greeting of this service is on its way to the client.
    // Why:  A client's wait for a greeting ends at this step, so a control that found the greeting late reads whether the
    //        service had written it and the connection carried it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(shared.board.directory, 'service/welcome-sent');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        shared.board.directory.as_path(),
        "service/welcome-sent",
    );
    let limit: u64 = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX) + 1;
    let mut line: String = String::new();
    let mut reader = BufReader::new(first_half.take(limit));
    match tokio::time::timeout(REQUEST_READ_TIMEOUT, reader.read_line(&mut line)).await {
        Ok(Ok(read)) => {
            if read > 0 {
                // What: The connection has read a request byte, so it is no longer a silent connection.
                // Why:  A connection waiting for its answer must not be ended as a silent one.
                request_seen.store(true, std::sync::atomic::Ordering::Release);
            }
        }
        // A line that is not text, a failed read or a request line that is too slow: the connection is dropped.
        Ok(Err(_)) | Err(_) => return,
    }
    // What: One whole request line of this connection was read, with its framing newline still on it.
    // Why:  The first step of a request that waits on the landing is this read, and a control measures the landing's wait from
    //        it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(shared.board.directory, 'service/request-line-read');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        shared.board.directory.as_path(),
        "service/request-line-read",
    );
    if line.is_empty() {
        // A connection that only looked (a readiness probe) sends nothing and is not an error.
        return;
    }
    // What: A line that ended with the stream and not with its framing newline is not a request, and nothing of it is read
    //       as a message or queued.
    // Why:  A client that gives up writing says the service never took the request, and that is true only if the service
    //       refuses a line the client could not finish; the other way round, a request it declares not made is landed by the
    //       service and the client removes the scratch tree the landing reads (the review of this change, finding 1: a
    //       request of 3,262 bytes without its newline was decoded and landed, twice, once after a full close).
    //       The line still has a bound (`REQUEST_READ_TIMEOUT`) and the same `MAX_LINE_BYTES` cap, so a client that keeps
    //       talking without a newline is cut off as before.
    if !line.ends_with('\n') {
        warn(
            "refused a request line that ended with its connection instead of its framing newline, so nothing of it was read as a message and nothing was queued",
        );
        return;
    }
    let handed: Option<std::path::PathBuf> = answer_request(
        &line,
        &mut write_half,
        &shared,
        accepted,
        a_client_asked_to_retire,
    )
    .await;
    let Some(tree) = handed else {
        return;
    };
    // What: The claim the service kept on the tree it handed out goes when the client closes this connection,
    //       or at the bound if it never does.
    // Why:  The client takes its own claim as it reads the answer and closes this connection as it does,
    //       so a client killed between the answer and that claim closes it by dying and leaves a tree nobody holds,
    //       which the sweep collects a bound later;
    //       a client that took its claim does not need the service's, and the tree stays the commit's own.
    //       The wait is bounded, so a client that neither claims nor dies costs this task the bound and no more.
    let _waited: Result<Result<usize, std::io::Error>, tokio::time::error::Elapsed> =
        tokio::time::timeout(THE_CLIENTS_CLAIM_IS_WAITED_FOR, reader.read(&mut [0u8; 1])).await;
    let _let_go: bool = shared.drawn.let_go_of(tree.as_path());
}

/// The refusal paths of a connection are controlled in the test module.
#[cfg(test)]
#[path = "service_server_connection_handling_tests.rs"]
mod tests;
