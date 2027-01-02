//! What:
//!  One call a server's own test makes to check that the server always takes a new client and says something.
//! Why:
//!  A server takes a connection and says something to it within a short time,
//!  whatever else it is doing,
//!  and this check starts the real program fresh for each of the six states that could stop it.
//!  It names no program of ours:
//!  the caller hands in how to start it,
//!  connect to it,
//!  and bring it into the states only that program's protocol can make.
//! Gotcha:
//!  This first version supports a local Unix socket.
//!  A loopback port or a socket passed by `systemd` fits by handing in another connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const result = aServerAlwaysTakesConnections({ start, connect, firstWords, saidSomething, makeWorkStick, askToEnd });
//! ```

// What: The check exists only on Linux.
// Why: The open-file and thread limits are set on the running process with the Linux `prlimit` system call.
#![cfg(target_os = "linux")]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  A borrowed value that can hold any state.
///  Its sibling is a generic type parameter,
///  which would make every caller name the guard type.
/// Why:
///  The check keeps whatever a caller's "make the work stick" returns alive until the state ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `unknown` with no methods, held by the check.
/// ```
use std::any::Any;
/// What:
///  Formatting support for the error's printed text.
///  Its sibling is `Debug`,
///  which the standard error trait also wants.
/// Why:
///  A server's test reads the failed state's name from the error's display text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `${error.message}`.
/// ```
use std::fmt;
/// What:
///  Input and output failures.
///  Its sibling is `fmt::Error`,
///  which is only for formatting.
/// Why:
///  Starting a server,
///  connecting,
///  and reading all answer an `io::Result`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// What:
///  The reading half of a connection.
///  Its sibling is `Write`,
///  the writing half.
/// Why:
///  A caller's "did the server say something" closure reads from a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from 'node:stream';
/// ```
use std::io::Read;
/// What:
///  The writing half of a connection.
///  Its sibling is `Read`,
///  the reading half.
/// Why:
///  The check sends the caller's first words to a new client's connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// What:
///  A program start description.
///  Its sibling is `Child`,
///  a program already started.
/// Why:
///  The caller builds it and the check applies its limits and starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
///  A length of time.
///  His siblings are `Instant`,
///  a point in time,
///  and `SystemTime`,
///  the wall clock.
/// Why:
///  Every wait has a caller-settable bound in these units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// The process start and limits of the check.
mod a_server_process_the_check_starts;
/// The running server's open-file and thread limits,
/// set with `prlimit`.
mod limits_of_the_running_server;
/// The six states and what brings the server into each.
mod the_six_states;
/// One new client's bounded wait for a connection and a word.
mod waiting_for_one_new_client;

/// The default bound a new client waits to connect and get a word:
/// 30 seconds.
/// What:
///  A bound a loaded computer still meets,
/// while a server that answers does so at once.
/// Why:
///  A test calls the check with no bound in the usual case,
///  and the wait ends as soon as the word arrives rather than at the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_BOUND = 30_000;
/// ```
pub const DEFAULT_BOUND: Duration = Duration::from_secs(30);

/// What:
///  One connection from a new client to the server.
///  Its siblings are `UnixStream` and `TcpStream`,
///  which gain these two methods through this trait.
/// Why:
///  The check bounds every connection wait through this trait,
///  whatever kind of socket a caller's server listens on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ServerConnection extends Readable, Writable {
///   setReadTimeout(ms: number): void;
///   setWriteTimeout(ms: number): void;
/// }
/// ```
pub trait ServerConnection: Read + Write {
    /// Bounds how long a read from this connection waits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// socket.setTimeout(timeoutMs);
    /// ```
    fn set_read_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()>;

    /// Bounds how long a write to this connection waits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// socket.setTimeout(timeoutMs);
    /// ```
    fn set_write_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()>;
}

/// What:
///  What a new client met on its connection after sending its first words.
///  Its sibling is the verdict text in the failure message.
/// Why:
///  The check must say whether the connection was silent,
///  closed without a word,
///  or answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerAnswer = 'said something' | 'said nothing' | 'closed without a word';
/// ```
pub enum ServerAnswer {
    /// The server sent at least one byte back.
    SaidSomething,
    /// The server took the connection and stayed silent until the bound ran out.
    SaidNothing,
    /// The server closed the connection before saying a word.
    ClosedWithoutWord,
}

/// What:
///  The bound methods for a local Unix socket connection.
///  Its siblings are the loopback and passed-socket connections a later caller supplies.
/// Why:
///  Every server's test on a local Unix socket gets this bound connection without writing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnixStream implements ServerConnection { ... }
/// ```
impl ServerConnection for std::os::unix::net::UnixStream {
    /// Bounds how long a read from this socket waits.
    fn set_read_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()> {
        return std::os::unix::net::UnixStream::set_read_timeout(self, Some(timeout));
    }

    /// Bounds how long a write to this socket waits.
    fn set_write_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()> {
        return std::os::unix::net::UnixStream::set_write_timeout(self, Some(timeout));
    }
}

/// What:
///  The bound methods for a loopback TCP connection.
///  Its siblings are the local Unix socket above and the passed-socket connections a later caller supplies.
/// Why:
///  A server that listens on a loopback port is checked through the same bounded waits as one on a Unix socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TcpStream implements ServerConnection { ... }
/// ```
impl ServerConnection for std::net::TcpStream {
    /// Bounds how long a read from this socket waits.
    fn set_read_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()> {
        return std::net::TcpStream::set_read_timeout(self, Some(timeout));
    }

    /// Bounds how long a write to this socket waits.
    fn set_write_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()> {
        return std::net::TcpStream::set_write_timeout(self, Some(timeout));
    }
}

/// What:
///  Everything a server's test hands the check.
///  Its sibling is a single generic callback set,
///  which would blur what each callback does.
/// Why:
///  The library knows no program of ours,
///  so every program-specific step is a field the caller fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerUnderCheck = {
///   start: () => Command;
///   connect: (timeLeftMs: number) => ServerConnection;
///   firstWords: Uint8Array;
///   saidSomething: (connection: ServerConnection) => ServerAnswer;
///   makeWorkStick: (boundMs: number) => unknown;
///   askToEnd: (boundMs: number) => void;
///   servesAtOnce: number;
///   boundMs?: number;
/// };
/// ```
pub struct ServerUnderCheck<'a> {
    /// What:
    ///  Builds a fresh command that starts the server program.
    ///  Its sibling is an already started child process.
    /// Why:
    ///  The check starts a new program for each state,
    ///  applies its process limits,
    ///  and kills the process group when the state ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // start: () => new Command(program, args);
    /// ```
    pub start: &'a dyn Fn() -> Command,
    /// What:
    ///  Opens one new client connection to where the server listens.
    ///  Its sibling is a preconnected socket.
    /// Why:
    ///  The server's address path is known only to the caller,
    ///  and the argument is the time left so a loopback connect can bound itself too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // connect: (timeLeft) => TcpStream.connectTimeout(path, timeLeft);
    /// ```
    pub connect: &'a dyn Fn(Duration) -> io::Result<Box<dyn ServerConnection>>,
    /// What:
    ///  The bytes a new client sends first.
    ///  Its siblings are the partial prefix the check sends for a stopped message,
    ///  and no bytes for a silent client.
    /// Why:
    ///  Only the caller knows the server's protocol greeting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // firstWords: new TextEncoder().encode('hello\n');
    /// ```
    pub first_words: &'a [u8],
    /// What:
    ///  Reads from a connection and says whether the server said something.
    ///  Its sibling is the check's "did not say a word" result.
    /// Why:
    ///  Only the caller knows what word or status means the server answered.
    /// Gotcha:
    ///  The check has already set the connection's read timeout to the time left,
    ///  so reading inside the closure cannot wait past the bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // saidSomething: (connection) => connection.readByte().then(() => 'said something', 'said nothing');
    /// ```
    pub said_something: &'a dyn Fn(&mut dyn ServerConnection) -> ServerAnswer,
    /// What:
    ///  Makes all the server's work stick,
    ///  and returns a guard the check holds until the state ends.
    ///  Its sibling is the ending request,
    ///  which occupies the server with work it began.
    /// Why:
    ///  Only the caller knows a request whose handling never finishes in that server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // makeWorkStick: (bound) => { connect(); send('work'); return heldConnections; };
    /// ```
    pub make_work_stick: &'a dyn Fn(Duration) -> io::Result<Box<dyn Any>>,
    /// What:
    ///  Asks the server to end and returns only after the request was taken.
    ///  Its sibling is a connection that merely closes.
    /// Why:
    ///  The ending state replaces the work only after the server has begun ending,
    ///  so the next new client meets a server that is ending.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // askToEnd: (bound) => { connect(); send('end'); await readAckWithin(bound); };
    /// ```
    pub ask_to_end: &'a dyn Fn(Duration) -> io::Result<()>,
    /// What:
    ///  How many clients the server serves at once.
    ///  Its siblings are the silent and partial-message client counts the check derives from it.
    /// Why:
    ///  The saying-nothing state holds that many silent clients,
    ///  that many clients that stop mid-message,
    ///  and a few more.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // servesAtOnce: 4;
    /// ```
    pub serves_at_once: usize,
    /// What:
    ///  The caller's bound for each new client and setup wait,
    ///  or `None` for `DEFAULT_BOUND`.
    ///  Its sibling is `Some`,
    ///  which overrides it.
    /// Why:
    ///  A loaded computer meets the default,
    ///  while a test of a faulty server can pick a shorter wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // boundMs?: number;
    /// ```
    pub bound: Option<Duration>,
    /// What:
    ///  States left out by name,
    ///  each with the written reason it is left out.
    ///  Its sibling is `bound`,
    ///  which shortens waits instead of leaving a state out.
    /// Why:
    ///  This is for a state the runtime itself answers,
    ///  never for one that is hard.
    ///  The check prints each reason and runs every other state;
    ///  an empty reason or leaving out every state is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // leftOutStates?: ReadonlyArray<readonly [stateName: string, reason: string]>;
    /// ```
    pub left_out_states: &'a [(&'static str, &'a str)],
}

/// What:
///  Why the check failed:
///  one or more states where a new client got no connection or no word,
///  or an option the check refused.
///  Its sibling is the per-failure reason string it holds.
/// Why:
///  A failing server test must read exactly which state the server took nobody in,
///  or why its options were refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ServerTookNobody extends Error { readonly failures: StateFailure[]; }
/// ```
#[derive(Debug)]
pub struct ServerTookNobody {
    /// What:
    ///  Each state that failed and the reason it failed.
    ///  Its sibling is an empty list,
    ///  which is the success case and is not this error.
    /// Why:
    ///  The display text names every failed state so a test shows all that broke at once.
    failures: Vec<StateFailure>,
}

/// What:
///  One state's name and the reason the check recorded for it.
///  Its sibling is `ServerTookNobody`,
///  which holds several of these.
/// Why:
///  A setup that could not reach the state,
///  a new client that got no word,
///  and a refused option share the same named report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StateFailure = { state: string; reason: string };
/// ```
#[derive(Debug)]
struct StateFailure {
    /// The exact name of the state from the decision record.
    state: &'static str,
    /// Why the state failed or the option was refused:
    /// no connection or word,
    /// the setup itself failed,
    /// or a left-out state had no usable reason.
    reason: String,
}

/// What:
///  Prints the check's failure as the failed state names and their reasons.
///  Its sibling is `Debug`,
///  which shows the struct's field names.
/// Why:
///  A server's test reads the state name from this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string { return `a new client got no connection or no word in: ${...}`; }
/// ```
impl fmt::Display for ServerTookNobody {
    /// Writes one bullet for each failed state.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(
            formatter,
            "the server must always take connections, but the check failed:"
        )?;
        for failure in &self.failures {
            write!(formatter, "\n- {}: {}", failure.state, failure.reason)?;
        }
        return Ok(());
    }
}

/// What:
///  Says this error is a standard error type.
///  Its sibling is a plain struct,
///  which cannot be returned with `?` as an error.
/// Why:
///  A server's test may return `Result<(), Box<dyn Error>>` or print the check's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ServerTookNobody extends Error {}
/// ```
impl std::error::Error for ServerTookNobody {}

/// What:
///  The one call a server's test makes.
///  Its sibling is checking one state by hand,
///  which would let a new state be forgotten.
/// Why:
///  It starts the real program fresh for each state the caller did not leave out with a reason,
///  brings it into the state,
///  and fails naming the state when a new client gets no connection or no word within the bound.
///  The caller may leave out a state only when the runtime itself answers it,
///  never because the state is hard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aServerAlwaysTakesConnections(server: ServerUnderCheck): void {
///   for (const [state, check] of theSixStates) {
///     const error = check(server, bound);
///     if (error) failures.push({ state, reason: error });
///   }
///   if (failures.length) throw new Error(failures...);
/// }
/// ```
pub fn a_server_always_takes_connections(
    server: ServerUnderCheck<'_>
) -> Result<(), ServerTookNobody> {
    /// What:
    ///  Ignores one state's outcome for a caller that asked for no report.
    /// Why:
    ///  The observer-taking function needs a callback even when the check's result alone is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function observeNothing(state: string, outcome: Result<number, string>): void {}
    /// ```
    fn observe_nothing(
        _state: &'static str,
        _outcome: &Result<Duration, String>,
    ) {
    }
    let mut observer: fn(&'static str, &Result<Duration, String>) = observe_nothing;
    return a_server_always_takes_connections_with_observer(server, &mut observer);
}

/// What:
///  The state name text for a server that has no open file left.
///  Its siblings are the five other state names inside the private states module.
/// Why:
///  A test that leaves this state out names it the same way the check does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { NO_OPEN_FILE_IS_LEFT } from './the_six_states.ts';
/// ```
pub use the_six_states::NO_OPEN_FILE_IS_LEFT;

/// What:
///  The one call a server's test makes when it also reports what a new client met in each state and how long it took.
///  Its sibling is `a_server_always_takes_connections`,
///  which runs the same check and reports nothing.
/// Why:
///  A server's test that must state what a new client hears and after how long reads the outcome of every state here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aServerAlwaysTakesConnectionsWithObserver(server: ServerUnderCheck, observe: (state: string, outcome: Result<number, string>) => void): void
/// ```
pub fn a_server_always_takes_connections_with_observer(
    server: ServerUnderCheck<'_>,
    observe: &mut dyn FnMut(&'static str, &Result<Duration, String>),
) -> Result<(), ServerTookNobody> {
    let bound: Duration = server.bound.unwrap_or(DEFAULT_BOUND);
    if let Some(reason) = refused_left_out_reason(server.left_out_states) {
        return Err(ServerTookNobody {
            failures: vec![StateFailure {
                state: "the check's own options",
                reason,
            }],
        });
    }
    for &(state, reason) in server.left_out_states {
        println!("leaving out the state \"{state}\" because: {reason}");
    }
    let mut failures: Vec<StateFailure> = Vec::new();
    if !is_left_out(server.left_out_states, the_six_states::ALL_WORK_IS_STUCK) {
        record_state(
            &mut failures,
            the_six_states::ALL_WORK_IS_STUCK,
            the_six_states::check_all_work_is_stuck(&server, bound),
            observe,
        );
    }
    if !is_left_out(
        server.left_out_states,
        the_six_states::CLIENTS_THAT_SAY_NOTHING,
    ) {
        record_state(
            &mut failures,
            the_six_states::CLIENTS_THAT_SAY_NOTHING,
            the_six_states::check_clients_that_say_nothing(&server, bound),
            observe,
        );
    }
    if !is_left_out(server.left_out_states, the_six_states::NO_OPEN_FILE_IS_LEFT) {
        record_state(
            &mut failures,
            the_six_states::NO_OPEN_FILE_IS_LEFT,
            the_six_states::check_no_open_file_is_left(&server, bound),
            observe,
        );
    }
    if !is_left_out(server.left_out_states, the_six_states::NO_FURTHER_THREAD) {
        record_state(
            &mut failures,
            the_six_states::NO_FURTHER_THREAD,
            the_six_states::check_no_further_thread(&server, bound),
            observe,
        );
    }
    if !is_left_out(server.left_out_states, the_six_states::JUST_STARTED) {
        record_state(
            &mut failures,
            the_six_states::JUST_STARTED,
            the_six_states::check_just_started(&server, bound),
            observe,
        );
    }
    if !is_left_out(server.left_out_states, the_six_states::ENDING_AND_WAITING) {
        record_state(
            &mut failures,
            the_six_states::ENDING_AND_WAITING,
            the_six_states::check_ending_and_waiting(&server, bound),
            observe,
        );
    }
    if failures.is_empty() {
        return Ok(());
    }
    return Err(ServerTookNobody {
        failures,
    });
}

/// What:
///  Says whether one state name stands in the caller's left-out list.
///  Its sibling is `refused_left_out_reason` below,
///  which checks the list's reasons and count first.
/// Why:
///  Each state runs only when its name is not left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLeftOut(leftOutStates, state) { return leftOutStates.some(([name]) => name === state); }
/// ```
fn is_left_out(
    left_out_states: &[(&'static str, &str)],
    state: &str,
) -> bool {
    for &(left_out_state, _reason) in left_out_states {
        if left_out_state == state {
            return true;
        }
    }
    return false;
}

/// What:
///  The refusal reason when the left-out states name an unknown state,
///  give an empty reason,
///  or leave out every state.
///  Its sibling is `record_state` below,
///  which reports a state that failed rather than an option refused.
/// Why:
///  A typo in a state name would silently skip nothing,
///  an empty reason says nothing,
///  and a run with every state left out checks nothing.
fn refused_left_out_reason(left_out_states: &[(&'static str, &str)]) -> Option<String> {
    for &(state, reason) in left_out_states {
        if !the_six_states::ALL_STATE_NAMES.contains(&state) {
            return Some(format!(
                "the state named {state:?} is not one of the six states the check knows"
            ));
        }
        if reason.trim().is_empty() {
            return Some(format!(
                "the state {state:?} was left out with an empty reason; write why the runtime itself answers it"
            ));
        }
    }
    let mut left_out_count: usize = 0;
    for state in the_six_states::ALL_STATE_NAMES {
        if is_left_out(left_out_states, state) {
            left_out_count += 1;
        }
    }
    if left_out_count == the_six_states::ALL_STATE_NAMES.len() {
        return Some(String::from(
            "every state was left out; the check must run at least one state",
        ));
    }
    return None;
}

/// What:
///  Reports one state's outcome to the caller's observer and adds its error to the failure list when it failed.
///  Its sibling is discarding a successful check,
///  which this function also does.
/// Why:
///  The six calls stay one line each while every failed state is kept and every state's result is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordState(failures, state, outcome, observe) {
///   observe(state, outcome);
///   if (outcome.isErr()) failures.push({ state, reason: outcome.error });
/// }
/// ```
fn record_state(
    failures: &mut Vec<StateFailure>,
    state: &'static str,
    outcome: Result<Duration, String>,
    observe: &mut dyn FnMut(&'static str, &Result<Duration, String>),
) {
    observe(state, &outcome);
    if let Err(reason) = outcome {
        failures.push(StateFailure {
            state,
            reason,
        });
    }
}
