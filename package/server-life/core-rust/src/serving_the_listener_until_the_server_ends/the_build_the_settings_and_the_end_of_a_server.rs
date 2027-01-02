//! What:
//!  The words a client and a server say first,
//!  the settings a caller hands the server,
//!  what counts as work in flight,
//!  the three ways a server ends,
//!  and the handle a caller keeps to ask a running server to end.
//! Why:
//!  The server call and the clients of its tests share one encoding of the build and its answer,
//!  and one vocabulary for what the caller gives and receives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // types.ts: Build, BuildAnswer, ServerSettings, WorkInFlight, ServerEnd, RunningServer, and the codec functions.
//! ```

/// The connection library's handle that closes a listening socket and one connection to wake a blocked handshake.
/// What:
///     `Stop` is a cloneable handle whose `stop_and_wait` closes the listener from another thread,
///     and `Connection` is one accepted connection whose `finish` wakes a read that is waiting.
/// Why:
///     Ending must wake the accepting thread and every thread still reading a first message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection, Stop } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    Stop,
};
/// The bounded message format of the connection library.
/// What:
///     `read_message` reads one list of byte fields and `write_message` writes one.
///     Both bound the field count and the total bytes.
/// Why:
///     The build and its answer are two such messages,
///     so a peer cannot make either side wait for an endless one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::{
    read_message,
    write_message,
};
/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure,
///     `Read` is anything bytes come from and `Write` is anything bytes go to.
/// Why:
///     The two codecs take any reader or writer,
///     so a test can use them over memory as well as over a socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    self,
    Read,
    Write,
};
/// A value several threads share.
/// What:
///     `Arc` is a reference count around one value;
/// the value is freed after the last clone goes.
///     Its sibling `Rc` cannot cross threads.
/// Why:
///     The watchdog,
///     the dispatch thread,
///     the handshake threads and the handle a caller keeps all read the same server state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// A value one thread at a time may change.
/// What:
///     `Mutex` guards a value and hands a guard to one holder at a time.
///     Its sibling `RefCell` checks the same rule on one thread only.
/// Why:
///     The ending reason,
///     the idle clock and the two counts are changed by several threads.
///     The guard is never held while caller's code runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread on a value.
/// ```
use std::sync::Mutex;
/// A span of time.
/// What:
///     `Duration` is a length of time with its unit in the type,
///     such as the idle limit or one handshake's limit.
/// Why:
///     The caller hands in every limit as this type,
/// so none is read in the wrong unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds, as with setTimeout.
/// ```
use std::time::Duration;
/// One moment on a clock that only moves forward.
/// What:
///     `Instant` is a moment on the monotonic clock;
///     its sibling `SystemTime` follows the wall clock and can jump.
/// Why:
///     Idle time is measured from the last activity,
///     which a changed wall clock must not move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::Instant;

/// What:
///     The fixed first field of a client's first message.
/// Why:
///     The format is fixed for good,
///     so the word is written here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_WORD = new TextEncoder().encode('build');
/// ```
const BUILD_WORD: &[u8] = b"build";

/// What:
///     The fixed first field of the server's answer.
/// Why:
///     The answer is told from any other message by this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_WORD = new TextEncoder().encode('answer');
/// ```
const ANSWER_WORD: &[u8] = b"answer";

/// What:
///     The second field of an answer that says the server has the same build.
/// Why:
///     The word is fixed for good beside `GIVE_WAY_WORD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAME_WORD = new TextEncoder().encode('same');
/// ```
const SAME_WORD: &[u8] = b"same";

/// What:
///     The second field of an answer that says the server gives way.
/// Why:
///     A client that reads it goes to another server instead of sending its request here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIVE_WAY_WORD = new TextEncoder().encode('give-way');
/// ```
const GIVE_WAY_WORD: &[u8] = b"give-way";

/// What:
///     The build a client announces in its first message:
///     a protocol number and an identity of arbitrary bytes.
///     `u32` is a 32-bit unsigned number,
///     the sibling of `u64`,
///     `usize` and `i32`;
///     `Vec<u8>` is an owned growable byte list,
///     the sibling of `&[u8]` and `String`.
/// Why:
///     The server compares both with its own build:
///     `u32` for the protocol,
///     whose size is the same everywhere,
///     and owned bytes for the identity,
///     which may be a hash or any text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Build = { protocol: number; identity: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Build {
    /// What:
    ///     The number of the message protocol the client speaks.
    /// Why:
    ///     It is the first half of what makes two builds different.
    pub protocol: u32,
    /// What:
    ///     Bytes the build chose to name itself,
    ///     such as a source hash.
    /// Why:
    ///     Two programs of one protocol still give way unless their identity bytes are equal.
    pub identity: Vec<u8>,
}

/// What:
///     The two words a server may answer with.
///     The sibling `bool` would hide which word is which at every use.
/// Why:
///     A client reads exactly one of them and knows whether to send its work here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildAnswer = 'same' | 'give-way';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildAnswer {
    /// The server has the same build and will take the client's work.
    Same,
    /// The server ends and takes nobody new;
    /// the client goes to another server.
    GiveWay,
}

/// What:
///     Writes one client's first message,
///     the fixed shape of three fields:
///     `build`,
///     the decimal protocol number,
///     the identity bytes.
/// Why:
///     Both a client and the tests send the one shape an older server understands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeMessage(writer, [BUILD_WORD, Buffer.from(String(build.protocol)), build.identity]);
/// ```
pub fn send_build(
    writer: &mut impl Write,
    build: &Build,
) -> io::Result<()> {
    // `to_string()` makes the decimal text of the protocol number; `.as_bytes()` views it as bytes.
    let protocol = build.protocol.to_string();
    return write_message(writer, &[BUILD_WORD, protocol.as_bytes(), &build.identity]);
}

/// What:
///     Reads a client's first message and returns its build,
///     or `None` when the other side closed before sending anything.
/// Why:
///     The server needs the build before deciding whether to take the client,
///     and a closed connection is not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = readMessage(reader); if (fields === undefined) return undefined;
/// if (fields.length !== 3 || fields[0] !== 'build') throw new Error('...');
/// return { protocol: Number(text(fields[1])), identity: fields[2] };
/// ```
pub(crate) fn receive_build(reader: &mut impl Read) -> io::Result<Option<Build>> {
    // `let Some(fields) = ... else` takes the message out, or returns the closed answer.
    let Some(fields) = read_message(reader)? else {
        return Ok(None);
    };
    if fields.len() != 3 || fields[0].as_slice() != BUILD_WORD {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the first message is not a build",
        ));
    }
    // `from_utf8` refuses bytes that are not text, and a refusal becomes our failure.
    let Ok(protocol_text) = std::str::from_utf8(fields[1].as_slice()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the protocol is not text",
        ));
    };
    let Ok(protocol) = protocol_text.parse::<u32>() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the protocol is not a number",
        ));
    };
    let identity = fields[2].clone();
    return Ok(Some(Build {
        protocol,
        identity,
    }));
}

/// What:
///     Writes the server's answer,
///     the fixed shape of two fields:
///     `answer` and `same` or `give-way`.
/// Why:
///     The client reads this before it sends anything else,
///     and an old client must understand every newer server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeMessage(writer, [ANSWER_WORD, answer === 'same' ? SAME_WORD : GIVE_WAY_WORD]);
/// ```
pub(crate) fn send_answer(
    writer: &mut impl Write,
    answer: BuildAnswer,
) -> io::Result<()> {
    // `match` picks the fixed word for each case.
    let word: &[u8] = match answer {
        BuildAnswer::Same => SAME_WORD,
        BuildAnswer::GiveWay => GIVE_WAY_WORD,
    };
    return write_message(writer, &[ANSWER_WORD, word]);
}

/// What:
///     Reads the server's answer,
///     or `None` when the connection ended before any answer came.
/// Why:
///     A client and the tests decide whether the server took them or gave way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = readMessage(reader); if (fields === undefined) return undefined;
/// if (fields.length !== 2 || fields[0] !== 'answer') throw new Error('...');
/// if (fields[1] === 'same') return 'same'; if (fields[1] === 'give-way') return 'give-way';
/// throw new Error('...');
/// ```
pub fn receive_answer(reader: &mut impl Read) -> io::Result<Option<BuildAnswer>> {
    // A closed connection before the answer is no answer at all.
    let Some(fields) = read_message(reader)? else {
        return Ok(None);
    };
    if fields.len() != 2 || fields[0].as_slice() != ANSWER_WORD {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the message is not a build answer",
        ));
    }
    let word = fields[1].as_slice();
    if word == SAME_WORD {
        return Ok(Some(BuildAnswer::Same));
    }
    if word == GIVE_WAY_WORD {
        return Ok(Some(BuildAnswer::GiveWay));
    }
    return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "the build answer is neither the same nor give-way",
    ));
}

/// What:
///     Everything a caller gives a server before it starts serving:
///     its build,
///     how long it may stay idle,
///     how often it looks,
///     how long a client has to send its first message,
///     and how many connections are handled at once.
/// Why:
///     The idle time and every bound are the caller's,
///     so each program picks its own and every test picks small ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerSettings = { idle: number; lookEvery: number; handshakeLimit: number; mostConnections: number; build: Build };
/// ```
#[derive(Clone, Debug)]
pub struct ServerSettings {
    /// What:
    ///     How long no client came and no work ran before the server ends idle.
    /// Why:
    ///     The caller of the server chooses its idle life,
    ///     such as three hours for an account's server.
    pub idle: Duration,
    /// What:
    ///     How long the server sleeps between looks at its idle clock and its work.
    /// Why:
    ///     Both the idle end and the end after work stops need a look without a client,
    ///     and the thread must not spin.
    pub look_every: Duration,
    /// What:
    ///     The longest a client may take to send its first message before its connection is closed.
    /// Why:
    ///     A client that sends nothing or half a message must hold up neither the others nor the end.
    pub handshake_limit: Duration,
    /// What:
    ///     The most connections whose first messages are being read at once.
    /// Why:
    ///     A thread for each connection would grow without a bound under a flood of silent clients.
    pub most_connections: usize,
    /// What:
    ///     The build this server has,
    ///     compared with every client's first message.
    /// Why:
    ///     A client of another build is told the server gives way.
    pub build: Build,
}

/// What:
///     What a caller's server is doing that counts as work in flight.
///     `Sync` names that several threads may lend it at once,
///     which the server's own thread does while the caller keeps it.
/// Why:
///     A run whose client has gone is still work:
///     the server must not end while it runs or count the idle time during it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkInFlight { isRunning(): boolean }
/// ```
pub trait WorkInFlight: Sync {
    /// What:
    ///     Whether the caller still has work running that the server must let finish.
    /// Why:
    ///     The idle end waits while it is true,
    ///     and an end asked for or given way also waits for it.
    fn is_running(&self) -> bool;
}

/// What:
///     The three ways a server ends,
///     and the only three.
///     The siblings are the `Result` and `Option` types,
///     which carry the same idea of exactly one of a few cases.
/// Why:
///     A caller logs why its server ended and a test checks which way it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerEnd = 'idle' | 'gave-way' | 'asked-to-stop';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServerEnd {
    /// Nobody came and no work ran for the idle time.
    Idle,
    /// A client of another build came,
    /// so the server takes nobody new.
    GaveWay,
    /// The caller asked the running server to stop.
    AskedToStop,
}

/// What:
///     The state several threads of one server read and change:
///     why it is ending,
///     when a client last came or work last ran,
///     how many clients were taken and not yet finished,
///     which connections are still reading their first message,
///     and whether serving is over.
/// Why:
///     One short lock holds the facts that decide the idle end and the wait for work,
///     and it is released before any caller's code runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStateOfAServer = { ending: ServerEnd | undefined; lastActivity: number; taken: number; handshakes: [number, Connection][]; nextHandshake: number; closing: boolean };
/// ```
pub(crate) struct TheStateOfAServer {
    /// The reason the server is ending,
    /// once one was set;
    /// the first reason stays.
    pub(crate) ending: Option<ServerEnd>,
    /// The moment a client was last taken or work last seen running.
    pub(crate) last_activity: Instant,
    /// The connections answered "the same" that the handler has not finished yet.
    pub(crate) taken: usize,
    /// The cloned handles of connections still reading their first message,
    /// each under the number that tells it from the others.
    pub(crate) handshakes: Vec<(usize, Connection)>,
    /// The number the next connection reading its first message gets.
    pub(crate) next_handshake: usize,
    /// Whether serving has ended,
    /// so the watchdog and the dispatch thread leave.
    pub(crate) closing: bool,
}

/// What:
///     All that one running server shares:
///     its settings,
///     its state behind a lock,
///     and the handle that closes its listener.
/// Why:
///     The handle a caller keeps and the server's own threads reach the same records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shared = { build: Build; idle: number; lookEvery: number; handshakeLimit: number; state: Mutex<TheStateOfAServer>; stop: Stop };
/// ```
pub(crate) struct Shared {
    /// The build this server answers as the same.
    pub(crate) build: Build,
    /// How long without a client or work ends the server idle.
    pub(crate) idle: Duration,
    /// How long between the server's own looks.
    pub(crate) look_every: Duration,
    /// How long one client's first message may take.
    pub(crate) handshake_limit: Duration,
    /// The state the threads change,
    /// under one short lock.
    pub(crate) state: Mutex<TheStateOfAServer>,
    /// The handle that closes the listener when an end begins.
    pub(crate) stop: Stop,
}

/// What:
///     What a caller holds while its server runs:
///     the way to ask it to stop,
///     and the way to make it give way.
///     It is lent to the handler of each connection and copied from nowhere else.
/// Why:
///     A program's own stop request reaches the serving call without a signal or a global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningServer { giveWay(): void; stop(): void; }
/// ```
pub struct RunningServer {
    /// The records the server's threads share.
    shared: Arc<Shared>,
}

/// What:
///     The handle a caller keeps while its server runs.
/// Why:
///     Its two methods ask the serving call for either end a caller can ask for.
impl RunningServer {
    /// What:
    ///     Wraps the shared records of one server in the handle its handler receives.
    /// Why:
    ///     The handler of every connection needs the same handle,
    ///     and the serving call makes exactly one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RunningServer(shared);
    /// ```
    pub(crate) fn new(shared: Arc<Shared>) -> Self {
        return Self {
            shared,
        };
    }

    /// What:
    ///     Asks the server to give way:
    ///     it takes nobody new,
    ///     finishes its work and ends with `ServerEnd::GaveWay`.
    /// Why:
    ///     A program that knows a newer build is ready asks its old server this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askEnd(shared, 'gave-way');
    /// ```
    pub fn give_way(&self) {
        ask_end(&self.shared, ServerEnd::GaveWay);
    }

    /// What:
    ///     Asks the server to stop:
    ///     it takes nobody new,
    ///     finishes its work and ends with `ServerEnd::AskedToStop`.
    /// Why:
    ///     A program's own stop request,
    ///     such as a typed shutdown,
    ///     ends its server this way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askEnd(shared, 'asked-to-stop');
    /// ```
    pub fn stop(&self) {
        ask_end(&self.shared, ServerEnd::AskedToStop);
    }
}

/// What:
///     Ends every connection still reading its first message,
///     so no silent or half-spoken client keeps the server from ending.
/// Why:
///     The connection library waits for its handler threads when it stops,
///     and a read of a first message would otherwise wait out its whole limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wakeHandshakes(shared: Shared): void {
///   const held = shared.state.handshakes; shared.state.handshakes = [];
///   for (const [, connection] of held) connection.finish();
/// }
/// ```
pub(crate) fn wake_handshakes(shared: &Arc<Shared>) {
    // What: `drain(..)` takes every stored handle out under the short lock.
    // Why:  `finish` is a syscall and must not run while another thread waits for the lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = [];
    // { const s = lock(); held.push(...s.handshakes); s.handshakes = []; }
    // ```
    let held: Vec<Connection> = {
        let mut state = shared.state.lock().expect("the server state lock");
        state
            .handshakes
            .drain(..)
            .map(|(_number, connection)| return connection)
            .collect()
    };
    for connection in held {
        connection.finish();
    }
}

/// What:
///     Records the first reason for the end,
///     wakes every handshake still reading,
///     and closes the listening socket once.
/// Why:
///     No end may be taken back,
///     no silent first-message client keeps the end waiting,
///     and a server of a newer build takes the address as soon as the socket is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = lock(() => { if (state.ending) return false; state.ending = reason; return true; });
/// if (ours) { wakeHandshakes(shared); stop.stopAndWait(); }
/// ```
fn ask_end(
    shared: &Arc<Shared>,
    reason: ServerEnd,
) {
    // What: the lock is held only to read and set the reason, then dropped.
    // Why:  the caller's handler is not a lock holder while it does its work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ours = false; { const s = lock(); if (s.ending === undefined) { s.ending = reason; ours = true; } }
    // ```
    let ours = {
        let mut state = shared.state.lock().expect("the server state lock");
        if state.ending.is_some() {
            false
        } else {
            state.ending = Some(reason);
            true
        }
    };
    if ours {
        wake_handshakes(shared);
        shared.stop.stop_and_wait();
    }
}
