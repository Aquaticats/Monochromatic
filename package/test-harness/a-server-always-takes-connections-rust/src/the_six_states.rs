//! What:
//!  The six states of the decision record,
//!  each with what brings a server into it.
//! Why:
//!  One check holds every state so no server's test repeats them,
//!  and each state starts the real program fresh so earlier states cannot hide a fault.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for each state: startServer -> bringIntoState -> probeNewClient -> killServer;
//! ```

/// What:
///  One connection a state setup keeps open.
///  Its siblings are the socket implementations of the same trait.
/// Why:
///  Silent and open-file states hold connections open until the state ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ServerConnection } from './index.ts';
/// ```
use crate::ServerConnection;
/// What:
///  The server and its caller-supplied steps.
///  Its sibling is the process guard,
///  which holds one started server.
/// Why:
///  Bringing a server into a state uses its callbacks,
///  first words,
///  and bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ServerUnderCheck } from './index.ts';
/// ```
use crate::ServerUnderCheck;
/// What:
///  The limit choice for one state.
///  Its siblings are the system's own limits and the lowered two.
/// Why:
///  Only the open-file and thread states lower one limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Limits = ...
/// ```
use crate::a_server_process_the_check_starts::Limits;
/// What:
///  Starting the server command under a state's limits.
///  Its sibling is the guard it answers,
///  which kills the server when dropped.
/// Why:
///  Every state starts its own fresh real program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const running = startServer(command, limits);
/// ```
use crate::a_server_process_the_check_starts::start_server;
/// What:
///  Opening a connection before a deadline and checking the time left.
///  Its sibling is `probe_new_client`,
///  which also sends words and waits for an answer.
/// Why:
///  Setups that hold connections must not retry forever when the server never starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // connectBefore(server, deadline);
/// ```
use crate::waiting_for_one_new_client::connect_before;
/// What:
///  One new client's bounded wait to connect and get a word.
///  Its sibling is the setup wait above.
/// Why:
///  Every state ends by proving a new client still gets a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // probeNewClient(server, bound);
/// ```
use crate::waiting_for_one_new_client::probe_new_client;
/// What:
///  Reading the time left until a setup deadline.
///  Its sibling is the bounded probe wait.
/// Why:
///  A partial write is bounded by the same deadline as the setup's connects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // remainingBefore(deadline);
/// ```
use crate::waiting_for_one_new_client::remaining_before;
/// What:
///  A borrowed value that can hold any state.
///  Its sibling is a generic type parameter,
///  which callers would have to name.
/// Why:
///  A state setup returns held connections or held work as one guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unknown
/// ```
use std::any::Any;
/// What:
///  Input and output failures.
///  Its sibling is `fmt::Error`,
///  which is only for formatting.
/// Why:
///  A state setup that cannot connect reports why through this error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// What:
///  Sending a partial first message to a connection.
///  Its sibling is `Read`,
///  the reading half.
/// Why:
///  The partial-message clients send only half of the caller's first words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// What:
///  A point in time and a length of time.
///  Their siblings are `SystemTime`,
///  the wall clock,
///  and plain numbers.
/// Why:
///  Each setup has a deadline made from its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Date.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The state where all the work the server does at once is stuck.
///  Its siblings are the five other state names below.
/// Why:
///  Tests and the error message use the decision record's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_WORK_IS_STUCK = 'all the work the server does at once is stuck';
/// ```
pub(crate) const ALL_WORK_IS_STUCK: &str = "all the work the server does at once is stuck";
/// What:
///  The state where more clients than it can serve say nothing or stop mid-message.
///  Its sibling is the state name for stuck work above.
/// Why:
///  The error names the exact state from the decision record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIENTS_THAT_SAY_NOTHING = 'more clients than it can serve have connected and say nothing, or stop in the middle of a message';
/// ```
pub(crate) const CLIENTS_THAT_SAY_NOTHING: &str = "more clients than it can serve have connected and say nothing, or stop in the middle of a message";
/// What:
///  The state where the server has no open file left.
///  Its sibling is the state name for stuck work above.
/// Why:
///  The error names the exact state from the decision record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_OPEN_FILE_IS_LEFT = 'it has no open file left';
/// ```
pub(crate) const NO_OPEN_FILE_IS_LEFT: &str = "it has no open file left";
/// What:
///  The state where the system gives the server no further thread.
///  Its sibling is the state name for open files above.
/// Why:
///  The error names the exact state from the decision record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_FURTHER_THREAD = 'the system gives it no further thread';
/// ```
pub(crate) const NO_FURTHER_THREAD: &str = "the system gives it no further thread";
/// What:
///  The state where the server has just started and is not ready for work yet.
///  Its sibling is the ending state name below.
/// Why:
///  The error names the exact state from the decision record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JUST_STARTED = 'it has just started, and is not ready for work yet';
/// ```
pub(crate) const JUST_STARTED: &str = "it has just started, and is not ready for work yet";
/// What:
///  The state where the server is ending and still waits for work it began.
///  Its sibling is the just-started state name above.
/// Why:
///  The error names the exact state from the decision record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDING_AND_WAITING = 'it is ending, and still waits for work it began';
/// ```
pub(crate) const ENDING_AND_WAITING: &str = "it is ending, and still waits for work it began";

/// What:
///  The soft open-file limit used in the no-open-file state.
///  Its siblings are the default system limit and the thread limit of one.
/// Why:
///  Measured on this package's small server,
///  start-up and its own files use five descriptors,
///  so thirty-two leaves room for a small real server while its clients fill the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPEN_FILE_LIMIT = 32;
/// ```
const OPEN_FILE_LIMIT: u64 = 32;
/// What:
///  The soft process and thread limit used in the no-further-thread state.
///  Its siblings are the default system limit and the open-file limit above.
/// Why:
///  One task is this server itself,
///  so every thread start it makes is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THREAD_LIMIT = 1;
/// ```
const THREAD_LIMIT: u64 = 1;
/// What:
///  How many silent clients the saying-nothing state opens before probing.
///  Its siblings are the partial-message client count below and the open-file count.
/// Why:
///  Sixteen is more than a small server serves at once while keeping the test light.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SILENT_CLIENTS = 16;
/// ```
const SILENT_CLIENTS: usize = 16;
/// What:
///  How many partial-message clients the saying-nothing state opens before probing.
///  Its sibling is the silent client count above.
/// Why:
///  A server that reads whole messages must not block on the clients that stopped mid-message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTIAL_MESSAGE_CLIENTS = 16;
/// ```
const PARTIAL_MESSAGE_CLIENTS: usize = 16;

/// What:
///  The all-work-stuck state check.
///  Its siblings are the other five state checks below.
/// Why:
///  Work made stuck must not stop the server from answering or saying it is full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkAllWorkIsStuck(server, boundMs) {
///   runState(server, boundMs, Limits.system, (s, b) => s.makeWorkStick(b));
/// }
/// ```
pub(crate) fn check_all_work_is_stuck(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> Result<(), String> {
    return check_one_state(server, bound, Limits::SystemDefault, bring_into_stuck_work);
}

/// What:
///  The clients-that-say-nothing state check.
///  Its siblings are the other five state checks above and below.
/// Why:
///  Silent and half-sent clients must not stop the server from answering a new client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkClientsThatSayNothing(server, boundMs) {
///   runState(server, boundMs, Limits.system, (s, b) => {
///     const held = [];
///     for (let i = 0; i < 16; i++) held.push(connectBefore(s, deadline));
///     const half = s.firstWords.slice(0, s.firstWords.length >> 1);
///     for (let i = 0; i < 16; i++) {
///       const c = connectBefore(s, deadline);
///       try { c.write(half); } catch {}
///       held.push(c);
///     }
///     return held;
///   });
/// }
/// ```
pub(crate) fn check_clients_that_say_nothing(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> Result<(), String> {
    return check_one_state(
        server,
        bound,
        Limits::SystemDefault,
        bring_into_silent_clients,
    );
}

/// What:
///  The no-open-file-left state check.
///  Its siblings are the other five state checks above and below.
/// Why:
///  A full file table must not stop the server from answering or saying it is full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkNoOpenFileIsLeft(server, boundMs) {
///   runState(server, boundMs, Limits.openFiles(32), (s, b) => {
///     const held = [];
///     for (let i = 0; i < 32; i++) held.push(connectBefore(s, deadline));
///     return held;
///   });
/// }
/// ```
pub(crate) fn check_no_open_file_is_left(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> Result<(), String> {
    return check_one_state(
        server,
        bound,
        Limits::OpenFiles {
            limit: OPEN_FILE_LIMIT,
        },
        bring_into_no_open_file,
    );
}

/// What:
///  The no-further-thread state check.
///  Its siblings are the other five state checks above and below.
/// Why:
///  A server refused a new thread must still take a new client and say something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkNoFurtherThread(server, boundMs) {
///   runState(server, boundMs, Limits.threads(1), () => null);
/// }
/// ```
pub(crate) fn check_no_further_thread(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> Result<(), String> {
    return check_one_state(
        server,
        bound,
        Limits::Threads {
            limit: THREAD_LIMIT,
        },
        bring_into_no_setup,
    );
}

/// What:
///  The just-started state check.
///  Its siblings are the other five state checks above and below.
/// Why:
///  A server not ready for work yet must still answer a new client within the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkJustStarted(server, boundMs) {
///   runState(server, boundMs, Limits.system, () => null);
/// }
/// ```
pub(crate) fn check_just_started(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> Result<(), String> {
    return check_one_state(server, bound, Limits::SystemDefault, bring_into_no_setup);
}

/// What:
///  The ending-and-waiting state check.
///  Its siblings are the other five state checks above.
/// Why:
///  A server ending with work still in progress must answer the next client or say it is ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkEndingAndWaiting(server, boundMs) {
///   runState(server, boundMs, Limits.system, async (s, b) => {
///     const work = await s.makeWorkStick(b);
///     await s.askToEnd(b);
///     return work;
///   });
/// }
/// ```
pub(crate) fn check_ending_and_waiting(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> Result<(), String> {
    return check_one_state(server, bound, Limits::SystemDefault, bring_into_ending);
}

/// What:
///  Starts one fresh server,
///  brings it into a state,
///  and probes one new client.
///  Its siblings are the six state checks that call it.
/// Why:
///  The server process guard lives through the probe and is dropped on success or failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOneState(server, boundMs, limits, bringIntoState): string | undefined {
///   const running = startServer(server.start(), limits);
///   try {
///     const held = bringIntoState(server, boundMs);
///     probeNewClient(server, boundMs);
///     held; // dropped with the state
///     return undefined;
///   } catch (error) {
///     return error.message;
///   } finally {
///     running.kill();
///   }
/// }
/// ```
fn check_one_state(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
    limits: Limits,
    bring_into_state: impl FnOnce(&ServerUnderCheck<'_>, Duration) -> io::Result<Box<dyn Any>>,
) -> Result<(), String> {
    let command = (server.start)();
    let running = start_server(command, limits).map_err(start_error)?;
    let held: Box<dyn Any> = bring_into_state(server, bound).map_err(setup_error)?;
    probe_new_client(server, bound)?;
    drop(held);
    drop(running);
    return Ok(());
}

/// Runs the caller's step that makes all the server's work stick.
fn bring_into_stuck_work(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> io::Result<Box<dyn Any>> {
    return (server.make_work_stick)(bound);
}

/// Opens silent clients and partial-message clients and holds them until the state ends.
fn bring_into_silent_clients(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> io::Result<Box<dyn Any>> {
    let deadline: Instant = Instant::now() + bound;
    let mut held: Vec<Box<dyn ServerConnection>> = Vec::new();
    for _ in 0..SILENT_CLIENTS {
        held.push(connect_before(server, deadline)?);
    }
    let prefix_length: usize = server.first_words.len() / 2;
    let prefix: &[u8] = &server.first_words[..prefix_length];
    for _ in 0..PARTIAL_MESSAGE_CLIENTS {
        let mut connection: Box<dyn ServerConnection> = connect_before(server, deadline)?;
        let remaining: Duration = remaining_before(deadline)?;
        connection.set_write_timeout(remaining)?;
        let _ = connection.write_all(prefix);
        held.push(connection);
    }
    return Ok(Box::new(held) as Box<dyn Any>);
}

/// Opens as many clients as the open-file limit and holds them until the state ends.
fn bring_into_no_open_file(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> io::Result<Box<dyn Any>> {
    let deadline: Instant = Instant::now() + bound;
    let mut held: Vec<Box<dyn ServerConnection>> = Vec::new();
    let clients: usize = usize::try_from(OPEN_FILE_LIMIT)
        .expect("the open-file limit is a small non-negative count");
    for _ in 0..clients {
        held.push(connect_before(server, deadline)?);
    }
    return Ok(Box::new(held) as Box<dyn Any>);
}

/// Holds nothing for the states whose condition comes from the process limit or just its start.
fn bring_into_no_setup(
    _server: &ServerUnderCheck<'_>,
    _bound: Duration,
) -> io::Result<Box<dyn Any>> {
    return Ok(Box::new(()) as Box<dyn Any>);
}

/// Makes work stick,
/// asks the server to end,
/// and keeps the work guard until the state ends.
fn bring_into_ending(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> io::Result<Box<dyn Any>> {
    let held: Box<dyn Any> = (server.make_work_stick)(bound)?;
    (server.ask_to_end)(bound)?;
    return Ok(held);
}

/// Turns a failed start into the state's failure text.
fn start_error(error: io::Error) -> String {
    return format!("could not start the server: {error}");
}

/// Turns a failed setup into the state's failure text.
fn setup_error(error: io::Error) -> String {
    return format!("could not bring the server into this state: {error}");
}
