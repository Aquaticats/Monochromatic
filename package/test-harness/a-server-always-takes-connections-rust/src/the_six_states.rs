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
///  The started server process and its process id.
///  Its sibling is the command that starts it.
/// Why:
///  The open-file and thread states change limits on the running process id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const running = startServer(command);
/// ```
use crate::a_server_process_the_check_starts::RunningServer;
/// What:
///  Starting the server command.
///  Its sibling is the guard it answers,
///  which kills the server when dropped.
/// Why:
///  Every state starts its own fresh real program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const running = startServer(command);
/// ```
use crate::a_server_process_the_check_starts::start_server;
/// What:
///  Lowering the running server's thread limit so it can start none.
///  Its sibling is the open-file limit above.
/// Why:
///  The thread state must fail when the server is an administrator's and not bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // forbidFurtherThreads(running.pid());
/// ```
use crate::limits_of_the_running_server::forbid_further_threads;
/// What:
///  Lowering the running server's open-file limit to a few descriptor numbers above its highest open one.
///  Its sibling is the thread limit below.
/// Why:
///  The open-file state must start from the running server's own descriptor numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // limitOpenFilesToAFewAboveTheHighestOpen(running.pid());
/// ```
use crate::limits_of_the_running_server::limit_open_files_to_a_few_free_places;
/// What:
///  Counting the descriptors below the running server's open-file limit and reading that limit.
///  Its sibling is the open-file limit setter above.
/// Why:
///  The check proves every descriptor number below the limit is held before it judges the state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // openFilesBelowTheLimit(running.pid());
/// ```
use crate::limits_of_the_running_server::open_files_below_the_limit;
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
pub const NO_OPEN_FILE_IS_LEFT: &str = "it has no open file left";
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
///  Every state name the check knows,
///  in the order the check runs them.
///  Its siblings are the six name constants above.
/// Why:
///  Refusing an unknown left-out name needs the complete list,
///  and refusing to leave out every state counts against that same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_STATE_NAMES = [ALL_WORK_IS_STUCK, CLIENTS_THAT_SAY_NOTHING, NO_OPEN_FILE_IS_LEFT, NO_FURTHER_THREAD, JUST_STARTED, ENDING_AND_WAITING];
/// ```
pub(crate) const ALL_STATE_NAMES: [&str; 6] = [
    ALL_WORK_IS_STUCK,
    CLIENTS_THAT_SAY_NOTHING,
    NO_OPEN_FILE_IS_LEFT,
    NO_FURTHER_THREAD,
    JUST_STARTED,
    ENDING_AND_WAITING,
];

/// What:
///  How many extra clients the saying-nothing state opens after the clients it serves at once.
///  Its siblings are the silent and partial-message client counts it derives from the server's capacity.
/// Why:
///  A few clients beyond the server's capacity make a full door meet the probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MORE_CLIENTS_THAN_IT_SERVES = 3;
/// ```
const MORE_CLIENTS_THAN_IT_SERVES: usize = 3;
/// What:
///  How long the open-file setup waits for the server to hold one more descriptor before offering another client.
///  Its sibling is the caller's bound.
/// Why:
///  A server slow to accept still gets more clients instead of the setup giving up before the state is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_FOR_ONE_MORE_DESCRIPTOR = 250; // ms
/// ```
const WAIT_FOR_ONE_MORE_DESCRIPTOR: Duration = Duration::from_millis(250);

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
) -> Result<Duration, String> {
    return check_one_state(server, bound, false, bring_into_stuck_work);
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
) -> Result<Duration, String> {
    return check_one_state(server, bound, false, bring_into_silent_clients);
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
pub fn check_no_open_file_is_left(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
) -> Result<Duration, String> {
    return check_one_state(server, bound, false, bring_into_no_open_file);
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
) -> Result<Duration, String> {
    return check_one_state(server, bound, false, bring_into_no_further_thread);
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
) -> Result<Duration, String> {
    return check_one_state(server, bound, false, bring_into_no_setup);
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
) -> Result<Duration, String> {
    return check_one_state(server, bound, true, bring_into_ending);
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
    a_closed_door_is_an_answer: bool,
    bring_into_state: impl FnOnce(
        &ServerUnderCheck<'_>,
        &RunningServer,
        Duration,
    ) -> Result<Box<dyn Any>, String>,
) -> Result<Duration, String> {
    let command = (server.start)();
    let running = start_server(command).map_err(start_error)?;
    let held: Box<dyn Any> = bring_into_state(server, &running, bound)?;
    let waited: Duration = probe_new_client(server, bound, a_closed_door_is_an_answer)?;
    drop(held);
    drop(running);
    return Ok(waited);
}

/// Runs the caller's step that makes all the server's work stick.
fn bring_into_stuck_work(
    server: &ServerUnderCheck<'_>,
    _running: &RunningServer,
    bound: Duration,
) -> Result<Box<dyn Any>, String> {
    return (server.make_work_stick)(bound).map_err(setup_error);
}

/// Opens silent clients and partial-message clients and holds them until the state ends.
fn bring_into_silent_clients(
    server: &ServerUnderCheck<'_>,
    _running: &RunningServer,
    bound: Duration,
) -> Result<Box<dyn Any>, String> {
    let deadline: Instant = Instant::now() + bound;
    let mut held: Vec<Box<dyn ServerConnection>> = Vec::new();
    for _ in 0..server.serves_at_once {
        held.push(connect_before(server, deadline).map_err(setup_error)?);
    }
    let prefix_length: usize = server.first_words.len() / 2;
    let prefix: &[u8] = &server.first_words[..prefix_length];
    for _ in 0..server.serves_at_once {
        let mut connection: Box<dyn ServerConnection> =
            connect_before(server, deadline).map_err(setup_error)?;
        let remaining: Duration = remaining_before(deadline).map_err(setup_error)?;
        connection
            .set_write_timeout(remaining)
            .map_err(setup_error)?;
        let _ = connection.write_all(prefix);
        held.push(connection);
    }
    for _ in 0..MORE_CLIENTS_THAN_IT_SERVES {
        held.push(connect_before(server, deadline).map_err(setup_error)?);
    }
    return Ok(Box::new(held) as Box<dyn Any>);
}

/// Waits for a first word,
/// limits the running server's open files,
/// and opens clients until every descriptor number below the limit is held,
/// or all but one is held and the next client found no room to make a second descriptor.
fn bring_into_no_open_file(
    server: &ServerUnderCheck<'_>,
    running: &RunningServer,
    bound: Duration,
) -> Result<Box<dyn Any>, String> {
    let _warm: Duration = probe_new_client(server, bound, false)?;
    let pid: u32 = running.pid();
    let wanted_limit: libc::rlim_t =
        limit_open_files_to_a_few_free_places(pid).map_err(setup_error)?;
    let deadline: Instant = Instant::now() + bound;
    let mut held: Vec<Box<dyn ServerConnection>> = Vec::new();
    loop {
        let (below, limit) = open_files_below_the_limit(pid).map_err(setup_error)?;
        if limit != wanted_limit {
            let changed = io::Error::other(format!(
                "its open-file limit is {limit}, not the {wanted_limit} the check set"
            ));
            return Err(cannot_bring_into_no_open_file(pid, bound, &changed));
        }
        if below >= limit as usize {
            return Ok(Box::new(held) as Box<dyn Any>);
        }
        let only_one_place_left: bool = below + 1 == limit as usize;
        let client: Box<dyn ServerConnection> = match connect_before(server, deadline) {
            Ok(client) => client,
            Err(error) => return Err(cannot_bring_into_no_open_file(pid, bound, &error)),
        };
        held.push(client);
        let settle_until: Instant = (Instant::now() + WAIT_FOR_ONE_MORE_DESCRIPTOR).min(deadline);
        loop {
            let (now_below, now_limit) = open_files_below_the_limit(pid).map_err(setup_error)?;
            if now_limit != wanted_limit {
                let changed = io::Error::other(format!(
                    "its open-file limit is {now_limit}, not the {wanted_limit} the check set"
                ));
                return Err(cannot_bring_into_no_open_file(pid, bound, &changed));
            }
            if now_below >= now_limit as usize {
                return Ok(Box::new(held) as Box<dyn Any>);
            }
            if only_one_place_left {
                if now_below + 1 < now_limit as usize {
                    break;
                }
                if Instant::now() >= settle_until {
                    return Ok(Box::new(held) as Box<dyn Any>);
                }
            } else if now_below > below || Instant::now() >= settle_until {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Names the state the server could not be brought into,
/// with the open-file count and limit it holds and the failure that stopped the setup.
/// Its sibling is `setup_error` below,
/// which names a setup error without reading the server's state again.
fn cannot_bring_into_no_open_file(
    pid: u32,
    bound: Duration,
    error: &io::Error,
) -> String {
    return match open_files_below_the_limit(pid) {
        Ok((below, limit)) => format!(
            "cannot bring the server into this state: after {bound:?} it holds {below} of the {limit} open-file places below its open-file limit ({error})"
        ),
        Err(count_error) => format!(
            "cannot bring the server into this state: after {bound:?} its open-file limit could not be read ({count_error}) ({error})"
        ),
    };
}

/// Waits for a first word,
/// then forbids the running server any further thread.
fn bring_into_no_further_thread(
    server: &ServerUnderCheck<'_>,
    running: &RunningServer,
    bound: Duration,
) -> Result<Box<dyn Any>, String> {
    let _warm: Duration = probe_new_client(server, bound, false)?;
    forbid_further_threads(running.pid()).map_err(setup_error)?;
    return Ok(Box::new(()) as Box<dyn Any>);
}

/// Holds nothing for the just-started state.
fn bring_into_no_setup(
    _server: &ServerUnderCheck<'_>,
    _running: &RunningServer,
    _bound: Duration,
) -> Result<Box<dyn Any>, String> {
    return Ok(Box::new(()) as Box<dyn Any>);
}

/// Makes work stick,
/// asks the server to end,
/// and keeps the work guard until the state ends.
fn bring_into_ending(
    server: &ServerUnderCheck<'_>,
    _running: &RunningServer,
    bound: Duration,
) -> Result<Box<dyn Any>, String> {
    let held: Box<dyn Any> = (server.make_work_stick)(bound).map_err(setup_error)?;
    (server.ask_to_end)(bound).map_err(setup_error)?;
    return Ok(held);
}

/// Turns a failed start into the state's failure text.
fn start_error(error: io::Error) -> String {
    return format!("could not start the server: {error}");
}

/// Turns a failed setup into the state's failure text.
fn setup_error(error: io::Error) -> String {
    return format!("cannot bring the server into this state: {error}");
}
