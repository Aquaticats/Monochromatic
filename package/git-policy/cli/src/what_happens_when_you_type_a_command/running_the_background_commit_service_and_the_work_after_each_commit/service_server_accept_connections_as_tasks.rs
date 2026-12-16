//! What:
//!  The service's acceptor of connections:
//! one task that accepts and starts a task per connection.
//! Why:
//!  A client that waits on the service costs a task,
//! not a thread (`doc/planning/git-policy-cli-full-tokio.md`,
//! step T10),
//! so the process's limited threads are never spent on waiting clients and no connection is refused because the system would
//! not start a thread for it.
//! The runtime that runs the tasks is the process's lazy runtime;
//! a system that gives it no worker thread within `RUNTIME_BUILD_PATIENCE` of its build deadline ends the service with a plain line and status 4,
//! because a service that goes on without its acceptor answers no one,
//! while an ended service is started again by the manager.
//! A build that merely missed `BUILD_DEADLINE` is waited for,
//! since that build is kept for the work it was built for and used to cost a commit the service it needed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! server.on('connection', (socket) => handleConnection(socket, shared));
//! ```

use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_runtime_build_report::{
    EXIT_NO_WORKER,
    no_worker_words,
    say_how_the_runtime_was_built,
    start_what_the_service_cannot_serve_without,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling::handle_connection;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_what_every_connection_shares::ConnectionShared;
use std::os::unix::net::UnixListener;
use std::time::Duration;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;

/// How long the acceptor waits after an accept that failed (no descriptor left,
/// a connection aborted) before it asks again:
/// the failure lasts while the pressure does,
/// and waiting keeps the acceptor from spinning on it.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

/// What:
///  Starts the acceptor as a task of the process's runtime,
/// waiting `RUNTIME_BUILD_PATIENCE` for a build that missed its deadline,
/// or ends the service with a plain line and status 4 when no worker arrived.
/// Why:
///  The acceptor and the landing loop are the two things a service cannot do without,
/// and a build that outlasted `BUILD_DEADLINE` is kept for the work it was built for:
/// ending the service at that deadline itself failed the commits of a person whose machine was slow to give the process its threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startOrExit('the acceptor of connections', () => acceptConnections(listener, shared));
/// ```
pub(crate) fn start_acceptor_or_exit(
    listener: UnixListener,
    shared: ConnectionShared,
) {
    if start_what_the_service_cannot_serve_without(
        "the acceptor of connections",
        accept_connections(listener, shared),
    )
    .is_some()
    {
        say_how_the_runtime_was_built();
        return;
    }
    service_error_line(format!("{}", no_worker_words("the acceptor of connections")).as_str());
    std::process::exit(EXIT_NO_WORKER);
}

/// Accepts connections for as long as the process runs,
/// each served by a task of its own.
async fn accept_connections(
    inherited: UnixListener,
    shared: ConnectionShared,
) {
    if let Err(error) = inherited.set_nonblocking(true) {
        service_error_line(
            format!("cannot make the listening socket non-blocking for the acceptor: {error}")
                .as_str(),
        );
        std::process::exit(EXIT_NO_WORKER);
    }
    let listener: tokio::net::UnixListener = match tokio::net::UnixListener::from_std(inherited) {
        Ok(registered) => registered,
        Err(error) => {
            service_error_line(
                format!("cannot hand the listening socket to the runtime: {error}").as_str(),
            );
            std::process::exit(EXIT_NO_WORKER);
        }
    };
    // What: The one retirement this service run holds, made here because the acceptor's life is the run's life.
    // Why:  A client of an older release asks at every pass until the address is free,
    //       so a service that queued a retirement per ask held a job per ask from one client;
    //       the value is made once for the run and handed to every connection it accepts, so exactly one ask queues one
    //       retirement (`service_server_connection_handling_one_message.rs`).
    //       It belongs beside the queues in `ConnectionShared`, whose value is built by the serving loop's own file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aClientAskedToRetire = { value: false };
    // ```
    let a_client_asked_to_retire: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    loop {
        match listener.accept().await {
            Ok((connection, _address)) => {
                tokio::spawn(handle_connection(
                    connection,
                    shared.clone(),
                    std::sync::Arc::clone(&a_client_asked_to_retire),
                ));
            }
            Err(error) => {
                service_error_line(format!(
                    "a connection could not be accepted, so the acceptor waits a moment before it asks again: {error}"
                ).as_str());
                tokio::time::sleep(ACCEPT_BACKOFF).await;
            }
        }
    }
}
