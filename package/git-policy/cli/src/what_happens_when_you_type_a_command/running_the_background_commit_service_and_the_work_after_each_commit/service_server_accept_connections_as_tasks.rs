//! What:
//!  The service's acceptor of connections:
//! one task that accepts and starts a task per connection,
//! on a thread that runs nothing but connections.
//! Why:
//!  A client that waits on the service costs a task,
//! not a thread (`doc/planning/git-policy-cli-full-tokio.md`,
//! step T10),
//! so the process's limited threads are never spent on waiting clients and no connection is refused because the system would
//! not start a thread for it.
//! The greeting and the beats are the sign that the service lives,
//! so the thread that writes them does none of the service's disk work:
//! on the runtime the after-commit work shares,
//! steps that wait on a busy disk held every worker,
//! no beat went out,
//! and a command ended a commit of a service that was only slow (issue 7306).
//! What a connection needs from disk it asks of the blocking pool,
//! whose threads this runtime has of its own.
//! A system that gives this thread no runtime ends the service with a plain line and status 4,
//! because a service that goes on without its acceptor answers no one,
//! while an ended service is started again by the manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! server.on('connection', (socket) => handleConnection(socket, shared));
//! ```

/// What:
///  The exit status of a service that could not start something it cannot serve without,
///  the words for a runtime with no worker,
///  the line about how the shared runtime was built,
///  and the start that waits for that runtime.
/// Why:
///  The connections have a thread of their own,
///  and the rest of the service still cannot go on without a worker of the shared runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXIT_NO_WORKER, noWorkerWords, sayHowTheRuntimeWasBuilt, startWhatTheServiceCannotServeWithout } from './service_runtime_build_report';
/// ```
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_runtime_build_report::{
    EXIT_NO_WORKER,
    no_worker_words,
    say_how_the_runtime_was_built,
    start_what_the_service_cannot_serve_without,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling::handle_connection;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_what_every_connection_shares::ConnectionShared;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_connection_handling_whose_message_it_is::tell_unavailable;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    PROTOCOL_VERSION,
    ServiceMessage,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::send;
use std::os::unix::net::UnixListener;
use std::time::Duration;
use tokio::io::AsyncReadExt;
/// What:
///  Starts a thread under a name,
///  and answers the system's refusal as a value instead of ending the program.
/// Why:
///  The standard library's `std::thread::spawn` panics on a refusal,
///  and this service has its own words and exit status for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::spawn_named;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;

/// How long the acceptor waits after an accept that failed (no descriptor left,
/// a connection aborted) before it asks again:
/// the failure lasts while the pressure does,
/// and waiting keeps the acceptor from spinning on it.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

/// How long a connection accepted only because the reserved descriptor was given up may take to send its request line
/// before the acceptor closes it and opens the reserve again.
/// Why:
///  the greeting and the refusal are written before this wait,
///  so the client has its word at once;
///  this is the second the decision gives a client to be answered,
///  so a client that says nothing cannot hold the next one longer.
const REFUSAL_READ_LIMIT: Duration = Duration::from_secs(1);

/// The threads of the blocking pool the runtime of the connections may start at most.
/// It is the bound the service's other runtime already has (`SERVICE_WORKER_CAP`,
/// `service_main.rs`),
/// so a disk that stalls cannot make the connections start threads without end.
const CONNECTION_BLOCKING_THREADS: usize = 4;

/// What:
///  Makes sure the shared runtime has a worker,
///  then starts the thread of the connections,
///  builds it a runtime of its own and accepts on it,
/// or ends the service with a plain line and status 4 when the system refuses one of them.
/// Why:
///  The first greeting says that the service lives,
///  so everything it cannot live without stands before it.
///  A sign of life has to come from a thread that does no disk work.
///  `new_current_thread` runs every task of the connections on this one thread,
///  unlike `new_multi_thread`,
///  which would be more threads for tasks that only move bytes on sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Worker(() => acceptConnections(listener, shared)).on('error', () => process.exit(EXIT_NO_WORKER));
/// ```
pub(crate) fn start_acceptor_or_exit(
    listener: UnixListener,
    shared: ConnectionShared,
) {
    // What: A task that does nothing (`std::future::ready(())`) is started on the shared runtime, waiting for that runtime
    //       where its build is late; `is_none()` says no worker took it.
    // Why:  The journal restore and the after-commit work that follow need that runtime, and a service with none ends here
    //       with the words that name what it lacks.
    //       It is asked before anything accepts: a service that greets a client and then ends for want of a worker looks
    //       started to that client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startWhatTheServiceCannotServeWithout('the tasks of this service', Promise.resolve()) === undefined) process.exit(EXIT_NO_WORKER);
    // ```
    if start_what_the_service_cannot_serve_without(
        "the tasks of this service",
        std::future::ready(()),
    )
    .is_none()
    {
        service_error_line(format!("{}", no_worker_words("the tasks of this service")).as_str());
        std::process::exit(EXIT_NO_WORKER);
    }
    // What: `spawn_named` starts a thread under this name and answers `Err` when the system refuses one;
    //       `move ||` is a closure that takes the listener and the queues with it.
    // Why:  The name is what a person reads in a listing of the service's threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worker = new Worker(() => serveConnections(listener, shared));
    // ```
    let started = spawn_named("connections", move || {
        serve_connections(listener, shared);
    });
    // What: `if let Err(error)` runs its block only when no thread was started.
    // Why:  A service nothing accepts for answers no one, so it ends and the manager starts it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (started instanceof Error) endWithoutAnAcceptor(started);
    // ```
    if let Err(error) = started {
        end_without_an_acceptor(&error);
    }
    say_how_the_runtime_was_built();
}

/// What:
///  Builds the runtime of the connections on the calling thread and accepts on it until the process ends.
/// Why:
///  The runtime has to be built and driven by the one thread that runs its tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await acceptConnections(listener, shared);
/// ```
fn serve_connections(
    listener: UnixListener,
    shared: ConnectionShared,
) {
    // What: `Builder::new_current_thread().enable_all()` describes a runtime on this thread with sockets and timers,
    //       and `build()` answers it or the system's refusal.
    // Why:  The beats need the timer and the connections need the sockets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Built in: every worker thread has an event loop of its own.
    // ```
    let built: std::io::Result<tokio::runtime::Runtime> =
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .max_blocking_threads(CONNECTION_BLOCKING_THREADS)
            .build();
    // What: `match` takes the runtime out of a successful build and drives the acceptor on it;
    //       `&error` lends the refusal to the function that says it.
    // Why:  `block_on` returns only when the acceptor does, which is never while the service lives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (runtime instanceof Error) endWithoutAnAcceptor(runtime); else await acceptConnections(listener, shared);
    // ```
    match built {
        Ok(runtime) => runtime.block_on(accept_connections(listener, shared)),
        Err(error) => end_without_an_acceptor(&error),
    }
}

/// What:
///  Says why no connection can be accepted and ends the process.
///  `-> !` marks a function that never returns.
/// Why:
///  Both the refused thread and the refused runtime end the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endWithoutAnAcceptor(error: Error): never
/// ```
fn end_without_an_acceptor(error: &std::io::Error) -> ! {
    // What: `format!` builds the line, and `.as_str()` lends it to the log as text.
    // Why:  The line names what was refused and what to check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // serviceErrorLine(`cannot start the acceptor of connections: ...`);
    // ```
    service_error_line(
        format!(
            "cannot start the acceptor of connections: the system refused it a thread or a runtime ({error}), so this service ends here and the manager starts it again. Check `ulimit -u`, the control group's `pids.max` and its `memory.max`"
        )
        .as_str(),
    );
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
    // What: One descriptor kept open so a full descriptor table still has one to give up for a client.
    // Why:  without it a failed accept only sleeps while clients stand in the socket's queue and hear nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let reserve = open('/dev/null');
    // ```
    let mut reserve: Option<std::fs::File> = open_reserve();
    loop {
        if reserve.is_none() {
            reserve = open_reserve();
        }
        match listener.accept().await {
            Ok((connection, _address)) => {
                tokio::spawn(handle_connection(
                    connection,
                    shared.clone(),
                    std::sync::Arc::clone(&a_client_asked_to_retire),
                ));
            }
            Err(error) if no_descriptor_left(&error) && reserve.is_some() => {
                service_error_line(format!(
                    "a connection could not be accepted because no descriptor was left, so the reserved descriptor is given up to tell the waiting client the service cannot serve it now: {error}"
                ).as_str());
                drop(reserve.take());
                match listener.accept().await {
                    Ok((connection, _address)) => {
                        refuse_when_no_descriptor_is_left(connection, &shared).await;
                    }
                    Err(second) => {
                        service_error_line(format!(
                            "a connection could not be accepted even after the reserved descriptor was given up: {second}"
                        ).as_str());
                    }
                }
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

/// Whether an accept error is the process having no descriptor left.
fn no_descriptor_left(error: &std::io::Error) -> bool {
    return error.raw_os_error() == Some(libc::EMFILE)
        || error.raw_os_error() == Some(libc::ENFILE);
}

/// Keeps one descriptor in reserve.
/// Why:
///  a descriptor opened on the null device costs nothing and stands ready to be given up when no other is free.
fn open_reserve() -> Option<std::fs::File> {
    return std::fs::File::open("/dev/null").ok();
}

/// The user id on the other end of a connection.
fn user_of(credentials: tokio::net::unix::UCred) -> u32 {
    return credentials.uid();
}

/// Tells a client accepted only because the reserve was given up that the service cannot serve it now,
/// keeps the reading side open until the client sends its request or the limit passes,
/// and closes it.
/// Why:
///  the client reads the greeting before it writes its request,
///  so closing at once would make its write fail instead of reading the refusal;
///  the wait is bounded and the word is written before it.
async fn refuse_when_no_descriptor_is_left(
    connection: tokio::net::UnixStream,
    shared: &ConnectionShared,
) {
    let sender_user: Option<u32> = connection.peer_cred().ok().map(user_of);
    if sender_user != Some(rustix::process::geteuid().as_raw()) {
        return;
    }
    let (mut read_half, mut write_half) = connection.into_split();
    send(
        &mut write_half,
        &ServiceMessage::Welcome {
            version: PROTOCOL_VERSION,
            release: Some(shared.release.clone()),
        },
    )
    .await;
    tell_unavailable(&mut write_half).await;
    drop(write_half);
    let mut one: [u8; 1] = [0; 1];
    let _read: Result<usize, std::io::Error> =
        match tokio::time::timeout(REFUSAL_READ_LIMIT, read_half.read(&mut one)).await {
            Ok(read) => read,
            Err(_elapsed) => Ok(0),
        };
}
