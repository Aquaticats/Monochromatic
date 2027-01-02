//! What:
//!  Says who asked for one command:
//!  the caller's words,
//!  environment,
//!  working folder,
//!  home,
//!  where standard output and standard error go,
//!  and whether the caller wants the command to end.
//! Why:
//!  A server answers many commands at once,
//!  and each command has an asker of its own;
//!  reading this process's environment,
//!  folder,
//!  home,
//!  signals or streams inside a command would mix the commands together.
//!  `WhoAsked` holds those facts once and knows nothing else,
//!  so every program that has a client and a server can use it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type WhoAsked = { words: readonly string[]; env: ReadonlyMap<string, string>; cwd: string; home?: string; stdout: Writable; stderr: Writable; ending: AskedToEnd };
//! ```
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `who_asked_tests.rs`:
//!   controls for the values made from parts and from this process.

/// Gives this library's test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the boxed writer trait object that holds standard output or standard error.
/// What:
///     `Write` is the standard library's trait for writing bytes,
///     and `Write + Send` lets such a writer cross into a reader thread.
///     Its sibling `BufRead` reads bytes instead of writing them.
/// Why:
///     A server sends one command's output to a socket and another's to a terminal,
///     so the destination is a trait object rather than this process's standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node's Writable stream.
/// ```
use std::io::Write;

/// Import the reader trait for a caller's open standard input.
/// What:
///     `Read` is the standard library's trait for reading bytes,
///     and `Read + Send` lets such a reader cross into a command's thread.
///     Its sibling `Write` sends bytes instead of reading them.
/// Why:
///     A command that forwards standard input reads it from who asked,
///     never from the server process's own input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node's Readable stream.
/// ```
use std::io::Read;

/// Import the mutex that guards one output destination written from several threads.
/// What:
///     `Mutex` lets only one thread write to its destination at a time.
///     Its sibling `RwLock` allows many readers but was made for shared reads.
/// Why:
///     A command's output reader thread and its answer writer may both write to the same stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node writes to a stream from many async callbacks without a lock; Rust's writer is not synchronized.
/// ```
use std::sync::Mutex;

/// Import the atomic integer that records an ending signal.
/// What:
///     `AtomicI32` is a signed 32-bit integer that several threads and signal handlers read and write without a lock.
///     Its sibling `AtomicBool` answers only whether a signal arrived and loses its number.
/// Why:
///     A signal handler may only make a signal-safe change such as this store,
///     and the command reads the signal number to end the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.on('SIGINT', () => { signal = 2; });
/// ```
use std::sync::atomic::{
    AtomicI32,
    Ordering,
};

/// Import the reference-counted pointer shared by cloned values and reader threads.
/// What:
///     `Arc` keeps one value alive for every holder and frees it when the last holder ends.
///     Its sibling `Rc` counts too but only inside one thread.
/// Why:
///     Cloning a `WhoAsked` into a reader thread must not copy its environment or writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Reference sharing is built into JS objects.
/// ```
use std::sync::Arc;

/// Import the owned operating-system string type of words and environment values.
/// What:
///     `OsString` owns a word or value exactly as the operating system gives it,
///     including bytes that are not UTF-8.
///     Its sibling `String` holds only UTF-8 text.
/// Why:
///     A caller's argument and environment value may be any bytes on Unix,
///     and a server passes them on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string, or Buffer for raw bytes.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// Import the hash map that holds one environment's variables.
/// What:
///     `HashMap` maps each variable name to its value.
///     Its sibling `BTreeMap` keeps names sorted and reads them in order,
/// which nothing here needs.
/// Why:
///     A lookup by name needs one answer without walking every variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env is a plain object keyed by variable name.
/// ```
use std::collections::HashMap;

/// Import the owned and borrowed path types of the working folder and home.
/// What:
///     `PathBuf` owns a filesystem path and `Path` borrows one.
///     Their sibling `String` cannot hold path separators and non-UTF-8 bytes portably.
/// Why:
///     A caller's working folder and home are paths that commands and child programs read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the terminal width reader and its width type.
/// What:
///     `terminal_size_of` asks one output stream for its terminal's columns and rows,
///     and `Width` wraps the column count.
///     Its sibling `terminal_size` checks standard output,
/// error and input in turn.
/// Why:
///     A listing pads its name column to the width of the output the caller sees,
///     which is not always this process's standard output in a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stdout.columns
/// ```
use terminal_size::{
    Width,
    terminal_size_of,
};

/// Import the result type of one output write.
/// What:
///     `std::io::Result` is either the written unit or the operating system's error.
///     Its sibling `Option` says only whether something exists.
/// Why:
///     A streaming command reports a failed write to its caller,
///     while an info line ignores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A write throws an Error on failure.
/// ```
use std::io;

/// Import the process arguments reader for the process's value.
/// What:
///     `std::env::args_os` walks this process's arguments as operating-system strings.
///     Its sibling `args` panics on an argument that is not UTF-8.
/// Why:
///     Every caller word reaches the command unchanged,
///     including bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv
/// ```
use std::env;

/// Import the open file type a caller's standard input may be.
/// What:
///     `File` owns one open file and reads and writes through it.
///     Its sibling `OwnedFd` is the bare descriptor a file is built from.
/// Why:
///     A server receives its caller's standard input as one open file,
///     and a command that forwards input needs that file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// The process-wide record of an ending signal.
/// What:
///     `PROCESS_ENDING_SIGNAL` starts at zero and holds the first signal number that ended this process's work.
///     Its sibling is each `WhoAsked` made from parts,
/// which holds a signal number of its own.
/// Why:
///     A signal handler cannot hold a reference counted value,
///     so the process's value reads this one global number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let processEndingSignal = 0;
/// ```
static PROCESS_ENDING_SIGNAL: AtomicI32 = AtomicI32::new(0);

/// Remember that an ending signal arrived at this process.
/// What:
///     `note_ending_signal` is the handler the kernel calls for an ending signal.
///     Its sibling is a Rust closure,
/// which the kernel cannot call.
/// Why:
///     The handler runs in the middle of another instruction and may only make a signal-safe change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteEndingSignal(signal: number) { processEndingSignal ||= signal; }
/// ```
#[cfg(unix)]
extern "C" fn note_ending_signal(signal: libc::c_int) {
    // What: store this signal number when no earlier ending signal was recorded.
    // Why:  the first ending signal is the one every wait loop reads and raises again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (processEndingSignal === 0) processEndingSignal = signal;
    // ```
    let _ = PROCESS_ENDING_SIGNAL.compare_exchange(0, signal, Ordering::SeqCst, Ordering::SeqCst);
}

/// Where one command wants its work to end.
/// What:
///     `AskedToEnd` answers whether the asker asked the command to end,
///     and which signal number asked it.
///     Its siblings are the command's own stopping wishes,
/// which this type does not carry.
/// Why:
///     A process ends its command on Ctrl-C,
///     while a server ends only the command whose caller asked,
///     so the wish belongs to who asked and not to the whole process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskedToEnd = { signal: number };
/// ```
#[derive(Clone)]
pub struct AskedToEnd {
    /// Whether this request reads the process's signals or an atomic of its own.
    state: EndingState,
}

/// One ending request's storage.
/// What:
///     `Process` reads the process-wide signal number and `Own` holds one request's own number.
///     Their sibling is no third store:
/// a server and a test use `Own`.
/// Why:
///     `from_parts` needs a request the caller can set without changing this process's signal state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EndingState = { kind: 'process' } | { kind: 'own'; signal: { value: number } };
/// ```
#[derive(Clone)]
enum EndingState {
    /// Read the signal that ended this process.
    Process,
    /// Read a signal number one caller can set.
    Own(
        /// The shared signal number this request reads.
        Arc<AtomicI32>,
    ),
}

/// Make an ending request that nothing has set yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Default construction of the request.
/// ```
/// Make the ending request from parts by default.
/// What:
///     `Default` builds the same own request as `AskedToEnd::new`.
///     Its sibling is `AskedToEnd::of_this_process`,
/// which reads this process's signals.
/// Why:
///     A caller can leave an ending request unset and get one nothing has asked to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Default construction of the request.
/// ```
impl Default for AskedToEnd {
    /// Make the same request as `AskedToEnd::new`.
    fn default() -> Self {
        return AskedToEnd::new();
    }
}

/// One command's request that its asker wants it to end.
/// What:
///     `AskedToEnd` answers and records whether a signal asked this command to end.
///     Its sibling is `EndingState`,
/// which names where that signal number lives.
/// Why:
///     Every wait loop reads its own command's ending request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AskedToEnd { ... }
/// ```
impl AskedToEnd {
    /// Make an ending request that nothing has set yet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const asked = { signal: 0 };
    /// ```
    pub fn new() -> Self {
        // What: one atomic signal number of this request's own, starting at zero.
        // Why:  a server or a test sets this when its own caller asks to end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'own', signal: { value: 0 } };
        // ```
        return AskedToEnd {
            state: EndingState::Own(Arc::new(AtomicI32::new(0))),
        };
    }

    /// Make the ending request of this process's signals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const implied = { kind: 'process' };
    /// ```
    pub fn of_this_process() -> Self {
        // What: the process-wide signal number this process's handlers write.
        // Why:  every process path shares the same Ctrl-C ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'process' };
        // ```
        return AskedToEnd {
            state: EndingState::Process,
        };
    }

    /// Tell whether the asker asked this command to end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return asked.signal !== 0;
    /// ```
    pub fn asked_to_end(&self) -> bool {
        // What: whether a signal number is recorded in this request's storage.
        // Why:  every wait loop asks this question before waiting again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return signalOf(this) !== 0;
        // ```
        return self.ending_signal().is_some();
    }

    /// Answer the ending signal's number,
    /// when one arrived.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return asked.signal === 0 ? undefined : asked.signal;
    /// ```
    pub fn ending_signal(&self) -> Option<i32> {
        // What: the signal number from this request's storage.
        // Why:  zero means no signal asked the command to end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const signal = signalOf(this);
        // ```
        let signal: i32 = match &self.state {
            // The process request reads the handler's global number.
            EndingState::Process => PROCESS_ENDING_SIGNAL.load(Ordering::SeqCst),
            // A request from parts reads its own number.
            EndingState::Own(stored) => stored.load(Ordering::SeqCst),
        };
        if signal == 0 {
            return Option::None;
        }
        return Some(signal);
    }

    /// Record that the asker asked this command to end with one signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (asked.signal === 0) asked.signal = signal;
    /// ```
    pub fn ask_to_end(
        &self,
        signal: i32,
    ) {
        // What: store the first signal into this request's storage.
        // Why:  a later signal leaves the one every cleanup reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareAndExchange(asked.signal, 0, signal);
        // ```
        match &self.state {
            // A process request records into the handler's global number.
            EndingState::Process => {
                let _ = PROCESS_ENDING_SIGNAL.compare_exchange(
                    0,
                    signal,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                );
            }
            // A request from parts records into its own number.
            EndingState::Own(stored) => {
                let _ = stored.compare_exchange(0, signal, Ordering::SeqCst, Ordering::SeqCst);
            }
        }
    }

    /// Install the handlers that record this process's ending signals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, noteEndingSignal);
    /// ```
    pub fn watch(&self) -> Result<(), String> {
        // What: whether this request belongs to this process rather than to one server command.
        // Why:  a server's own signals end the server, not one command's wish.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.kind !== 'process') return;
        // ```
        let is_process: bool = matches!(&self.state, EndingState::Process);
        if !is_process {
            return Ok(());
        }
        return install_process_ending_signals();
    }
}

/// Install this process's ending-signal handlers.
/// What:
///     `install_process_ending_signals` installs `note_ending_signal` for an interrupt,
///     a termination and a closed terminal on Unix.
///     Its sibling is the caller that limits it to the process's request.
/// Why:
///     The existing wait loops poll the recorded flag and need the same three signals recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, noteEndingSignal);
/// ```
#[cfg(unix)]
fn install_process_ending_signals() -> Result<(), String> {
    // What: the three ending signals today's program records.
    // Why:  an interrupt, a termination and a closed terminal all ask the command to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ENDING_SIGNALS = ['SIGINT', 'SIGTERM', 'SIGHUP'];
    // ```
    let ending_signals: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
    for signal in ending_signals {
        // What: one signal action record installed by `sigaction`;
        // the block is `unsafe` because a wrong record makes the kernel jump to a bad address.
        // Why:  the standard library exposes no safe wrapper for these fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sigaction(signal, { handler: noteEndingSignal, flags: SA_RESTART }, null);
        // ```
        let refused = unsafe {
            // What: an all-zero action record, which the kernel fills no fields of by itself.
            // Why:  every field below is set explicitly before it is installed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const action = { handler: 0, mask: [], flags: 0 };
            // ```
            let mut action: libc::sigaction = std::mem::zeroed();
            // What: the handler's address as the number the kernel takes.
            // Why:  the kernel calls this address when the signal arrives.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // action.handler = addressOf(noteEndingSignal);
            // ```
            action.sa_sigaction = note_ending_signal as *const () as libc::sighandler_t;
            // What: an empty mask, so the other ending signals still arrive during the handler.
            // Why:  the handler is one atomic store and needs no blocking.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sigemptyset(action.mask);
            // ```
            libc::sigemptyset(&mut action.sa_mask);
            // What: restart interrupted system calls,
            // which keeps a blocked pipe read from turning a signal into a read error.
            // Why:  the wait loops poll the recorded flag every few milliseconds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // action.flags = SA_RESTART;
            // ```
            action.sa_flags = libc::SA_RESTART;
            // What: install this record and keep no copy of the previous one.
            // Why:  every command shares the same handler.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return sigaction(signal, action, null);
            // ```
            libc::sigaction(signal, &action, std::ptr::null_mut())
        };
        if refused != 0 {
            // What: the operating system's reason the handler was not installed.
            // Why:  the caller reports it instead of ending on a signal with no cleanup.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const error = new Error(os.errorMessage());
            // ```
            let error: std::io::Error = std::io::Error::last_os_error();
            return Err(format!(
                "the handler for ending signal {signal} could not be installed: {error}"
            ));
        }
    }
    return Ok(());
}

/// Install this process's ending-signal handlers on a system without Unix signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Unix signal reaches this platform the same way.
/// ```
#[cfg(not(unix))]
fn install_process_ending_signals() -> Result<(), String> {
    return Ok(());
}

/// Where one command's standard output or standard error goes.
/// What:
///     `OutputDestination` holds the writer and the terminal width that writer sees.
///     Its siblings are the two streams `WhoAsked` keeps,
/// one output and one error.
/// Why:
///     A server sends one command's streams to its caller's open files,
///     and a listing needs the width of the output it writes to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutputDestination = { write(bytes: Buffer): void; columns?: number };
/// ```
struct OutputDestination {
    /// The writer guarded against two threads writing one destination at once.
    writer: Mutex<Box<dyn Write + Send>>,
    /// The terminal columns this destination reports,
    /// when it is a terminal.
    terminal_columns: Option<usize>,
}

/// Writing one command's stream and knowing its terminal width.
/// What:
///     `OutputDestination` writes bytes under its lock and reports its terminal columns.
///     Its siblings are the output and error destinations `WhoAsked` keeps.
/// Why:
///     Two threads may write one command's stream and a listing needs its width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OutputDestination { ... }
/// ```
impl OutputDestination {
    /// Write one run of bytes and flush them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// destination.write(bytes); destination.flush();
    /// ```
    fn write(
        &self,
        bytes: &[u8],
    ) -> io::Result<()> {
        // What: the writer, taking the lock when another thread holds it.
        // Why:  two writes must never interleave inside one line or chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writer = destination;
        // ```
        let mut writer = match self.writer.lock() {
            // No other thread is writing, so this thread holds the lock.
            Ok(guard) => guard,
            // A panicking writer poisoned the lock; the bytes are still written.
            Err(poisoned) => poisoned.into_inner(),
        };
        // What: write every byte to the destination.
        // Why:  a partial write would lose part of a command's line or output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writer.write(bytes);
        // ```
        writer.write_all(bytes)?;
        // What: flush the destination and answer its result.
        // Why:  a first line must reach the person before later lines exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return writer.flush();
        // ```
        return writer.flush();
    }
}

/// The parts a server or a test gives to make who asked.
/// What:
///     `WhoAskedParts` holds the caller's words,
///     environment,
///     working folder,
///     home,
///     two writers,
///     output terminal width and ending request.
///     Its sibling is `WhoAsked`,
/// which owns these behind shared references.
/// Why:
///     A server builds one from a client's request,
///     and a test builds one to run two commands with different environs in one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhoAskedParts = { words: string[]; environment: Map<string, string>; workingFolder?: string; home?: string; output: Writable; error: Writable; outputColumns?: number; ending: AskedToEnd };
/// ```
pub struct WhoAskedParts {
    /// The caller's arguments after the program's own name.
    pub words: Vec<OsString>,
    /// Every environment variable the command sees.
    pub environment: HashMap<OsString, OsString>,
    /// The folder the command resolves relative paths against,
    /// or nothing when none is known.
    pub working_folder: Option<PathBuf>,
    /// The caller's home folder,
    /// or nothing when it has none.
    pub home: Option<PathBuf>,
    /// Where the command's standard output goes.
    pub output: Box<dyn Write + Send>,
    /// Where the command's standard error goes.
    pub error: Box<dyn Write + Send>,
    /// The terminal columns the output destination reports,
    /// or nothing when it is not a terminal.
    pub output_columns: Option<usize>,
    /// The request that ends this command.
    pub ending: AskedToEnd,
}

/// Who asked for one command.
/// What:
///     `WhoAsked` holds the caller's words,
///     environment,
///     working folder,
///     home,
///     output and error destinations,
///     and wish to end.
///     Its sibling is `WhoAskedParts`,
/// the loose pieces one server or test hands in.
/// Why:
///     Every command reads who asked here instead of this process's own environment,
///     folder,
///     home,
///     signals and streams,
///     so many commands in one server keep their own answers apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WhoAsked { constructor(private parts: WhoAskedParts) {} }
/// ```
#[derive(Clone)]
pub struct WhoAsked {
    /// The caller's arguments after the program's own name.
    words: Vec<OsString>,
    /// Every environment variable the command sees,
    /// shared by every clone.
    environment: Arc<HashMap<OsString, OsString>>,
    /// The folder the command resolves relative paths against.
    working_folder: Option<PathBuf>,
    /// The caller's home folder.
    home: Option<PathBuf>,
    /// Where the command's standard output goes.
    output: Arc<OutputDestination>,
    /// Where the command's standard error goes.
    error: Arc<OutputDestination>,
    /// Where the command reads its standard input.
    input: Option<Arc<Mutex<Box<dyn Read + Send>>>>,
    /// The open file of the caller's standard input,
    /// when the input came as one.
    input_file: Option<Arc<File>>,
    /// Whether the caller asked this command to end.
    ending: AskedToEnd,
}

/// The whole answer to who asked for one command.
/// What:
///     `WhoAsked` answers the caller's words,
/// environment,
/// folder,
/// home,
/// streams and ending request.
///     Its sibling is `WhoAskedParts`,
/// the loose pieces a server or test gives.
/// Why:
///     Every command reads its caller's facts from this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WhoAsked { ... }
/// ```
impl WhoAsked {
    /// Make who asked from this process.
    /// What:
    ///     `of_this_process` names this process's arguments,
    ///     environment,
    ///     working folder,
    ///     home,
    ///     standard output,
    ///     standard error and signals.
    ///     Its sibling is `from_parts`,
    /// which a server and a test use.
    /// Why:
    ///     A program makes its process value once in `main` and hands it on,
    ///     and a compatibility path still reading process facts reads the environment as it stands at that call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function ofThisProcess() { return { words: process.argv.slice(2), env: process.env, cwd: process.cwd(), home: os.homedir(), stdout: process.stdout, stderr: process.stderr }; }
    /// ```
    pub fn of_this_process() -> Self {
        // What: a value built now from this process's current facts.
        // Why:  a test or a compatibility path that set an environment variable reads the change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return build();
        // ```
        return build_who_asked_of_this_process();
    }

    /// Make who asked from the pieces a server or a test gives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromParts(parts: WhoAskedParts): WhoAsked { return new WhoAsked(parts); }
    /// ```
    pub fn from_parts(parts: WhoAskedParts) -> Self {
        // What: the output destination with its writer and terminal width.
        // Why:  the command writes its standard output there and reads its columns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = { writer: parts.output, columns: parts.outputColumns };
        // ```
        let output: OutputDestination = OutputDestination {
            writer: Mutex::new(parts.output),
            terminal_columns: parts.output_columns,
        };
        // What: the error destination with its writer and no terminal width.
        // Why:  a listing measures standard output alone, and errors still have a place to go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = { writer: parts.error, columns: undefined };
        // ```
        let error: OutputDestination = OutputDestination {
            writer: Mutex::new(parts.error),
            terminal_columns: Option::None,
        };
        // What: the command's asker with its environment shared behind one reference.
        // Why:  a clone handed to a reader thread copies no variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { words: parts.words, env: parts.environment, cwd: parts.workingFolder, home: parts.home, output, error, ending: parts.ending };
        // ```
        return WhoAsked {
            words: parts.words,
            environment: Arc::new(parts.environment),
            working_folder: parts.working_folder,
            home: parts.home,
            output: Arc::new(output),
            error: Arc::new(error),
            input: Option::None,
            input_file: Option::None,
            ending: parts.ending,
        };
    }

    /// Answer the caller's arguments after the program's own name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.words;
    /// ```
    pub fn words(&self) -> &[OsString] {
        return self.words.as_slice();
    }

    /// Answer every environment variable the command sees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.environment;
    /// ```
    pub fn environment_entries(&self) -> &HashMap<OsString, OsString> {
        return self.environment.as_ref();
    }

    /// Answer one environment variable's value as the system gave it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.environment.get(name);
    /// ```
    pub fn environment_variable(
        &self,
        name: &str,
    ) -> Option<&OsStr> {
        // What: the value stored under this variable name, or nothing when it is unset.
        // Why:  a program naming another tool by environment reads its exact bytes here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return who.environment.get(name);
        // ```
        return self
            .environment
            .get(OsStr::new(name))
            .map(OsString::as_os_str);
    }

    /// Answer one environment variable's text,
    /// or nothing when it is unset or not UTF-8.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.environment.get(name);
    /// ```
    pub fn environment_text(
        &self,
        name: &str,
    ) -> Option<&str> {
        // What: this variable's value as UTF-8 text when it is valid text.
        // Why:  a setting read as a number or word keeps today's answer for a non-UTF-8 value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return who.environment.get(name);
        // ```
        return self.environment_variable(name).and_then(OsStr::to_str);
    }

    /// Answer a copy of who asked whose environment holds one changed variable.
    /// What:
    ///     `with_environment_text` copies who asked and puts one variable's value in the copy's environment,
    ///     sharing the original's streams and ending request.
    ///     Its sibling is `from_parts`,
    /// which builds the whole value from scratch.
    /// Why:
    ///     A command that adds a placement variable for one provider call
    ///     must not change the process's environment for other commands in the same server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withEnvironmentText(who, name, value) { return { ...who, environment: new Map(who.environment).set(name, value) }; }
    /// ```
    pub fn with_environment_text(
        &self,
        name: &str,
        value: &str,
    ) -> Self {
        // What: a fresh copy of every variable this command sees.
        // Why:  the original asker's map stays unchanged for every other command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = new Map(who.environment);
        // ```
        let mut environment: HashMap<OsString, OsString> = (*self.environment).clone();
        environment.insert(OsString::from(name), OsString::from(value));
        // What: the copied asker with the changed environment.
        // Why:  the caller hands this value to the one provider call that needs the variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ...who, environment };
        // ```
        return WhoAsked {
            words: self.words.clone(),
            environment: Arc::new(environment),
            working_folder: self.working_folder.clone(),
            home: self.home.clone(),
            output: Arc::clone(&self.output),
            error: Arc::clone(&self.error),
            input: self.input.clone(),
            input_file: self.input_file.clone(),
            ending: self.ending.clone(),
        };
    }

    /// Answer the folder the command resolves relative paths against.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.workingFolder;
    /// ```
    pub fn working_folder(&self) -> Option<&Path> {
        return self.working_folder.as_deref();
    }

    /// Answer the caller's home folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.home;
    /// ```
    pub fn home(&self) -> Option<&Path> {
        return self.home.as_deref();
    }

    /// Answer the terminal columns the output destination reports.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.output.columns;
    /// ```
    pub fn output_terminal_columns(&self) -> Option<usize> {
        return self.output.terminal_columns;
    }

    /// Write one run of bytes to the command's standard output and flush.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.output.write(bytes);
    /// ```
    pub fn write_output(
        &self,
        bytes: &[u8],
    ) -> io::Result<()> {
        return self.output.write(bytes);
    }

    /// Write one run of bytes to the command's standard error and flush.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.error.write(bytes);
    /// ```
    pub fn write_error(
        &self,
        bytes: &[u8],
    ) -> io::Result<()> {
        return self.error.write(bytes);
    }

    /// Install the handlers that record the asker's ending signals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.ending.watch();
    /// ```
    pub fn watch_for_ending(&self) -> Result<(), String> {
        return self.ending.watch();
    }

    /// Tell whether the asker asked this command to end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.ending.signal !== 0;
    /// ```
    pub fn asked_to_end(&self) -> bool {
        return self.ending.asked_to_end();
    }

    /// Answer the signal number that asked this command to end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.ending.signal;
    /// ```
    pub fn ending_signal(&self) -> Option<i32> {
        return self.ending.ending_signal();
    }

    /// Record that the asker asked this command to end with one signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.ending.set(signal);
    /// ```
    pub fn ask_to_end(
        &self,
        signal: i32,
    ) {
        return self.ending.ask_to_end(signal);
    }
}

/// Read the column count out of one terminal size.
/// What:
///     `columns_of_terminal_size` unpacks the width and height `terminal_size_of` answers.
///     Its sibling is `terminal_size_of`,
/// which reads the terminal.
/// Why:
///     A closure would only rename the width,
/// so a named helper does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const columnsOfTerminalSize = ([width, height]) => width;
/// ```
fn columns_of_terminal_size(size: (Width, terminal_size::Height)) -> usize {
    // What: the width and height of the terminal.
    // Why:  only the width decides the listing's name column.
    let (Width(columns), _height) = size;
    return usize::from(columns);
}

/// Build who asked from this process's facts.
/// What:
///     `build_who_asked_of_this_process` copies the process's arguments,
///     environment,
///     working folder,
///     home,
///     standard output and standard error into one value.
///     Its sibling `WhoAsked::from_parts` takes the same pieces as arguments.
/// Why:
///     A compatibility path still reading process facts reads this process's current facts at its call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildOfThisProcess() { ... }
/// ```
fn build_who_asked_of_this_process() -> WhoAsked {
    // What: every environment variable this process holds, paired name and value.
    // Why:  each command reads its environment from this one copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map(Object.entries(process.env));
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    // What: each name and value this process's environment holds.
    // Why:  the map is built now, so an environment change since the last call shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of Object.entries(process.env)) environment.set(name, value);
    // ```
    for (name, value) in env::vars_os() {
        environment.insert(name, value);
    }
    // What: the home folder this process's environment names, when it is set and not empty.
    // Why:  a command's data folders stand under this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homeText = environment.get('HOME'); const home = homeText === undefined || homeText === '' ? undefined : homeText;
    // ```
    let home: Option<PathBuf> = match environment.get(OsStr::new("HOME")) {
        // An empty or absent HOME names no folder.
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        // A missing or empty HOME names no home folder.
        _ => Option::None,
    };
    // What: the folder this process stands in, when the system answers one.
    // Why:  relative caller paths resolve against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingFolder = process.cwd();
    // ```
    let working_folder: Option<PathBuf> = match env::current_dir() {
        // The system named this process's folder.
        Ok(folder) => Some(folder),
        // No folder could be read, so none is known.
        Err(_) => Option::None,
    };
    // What: this process's arguments after its own name.
    // Why:  the command line reads these words unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let mut words: Vec<OsString> = Vec::new();
    for argument in env::args_os().skip(1) {
        words.push(argument);
    }
    // What: the width standard output reports when it is a terminal.
    // Why:  a listing pads its names to this width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const columns = process.stdout.columns;
    // ```
    let output_columns: Option<usize> =
        terminal_size_of(std::io::stdout()).map(columns_of_terminal_size);
    // What: the command's asker with its two process streams and process signals.
    // Why:  this is the value every process-wide command uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { words, environment, workingFolder, home, output: process.stdout, error: process.stderr, outputColumns: columns, ending: { kind: 'process' } };
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words,
        environment,
        working_folder,
        home,
        output: Box::new(std::io::stdout()),
        error: Box::new(std::io::stderr()),
        output_columns,
        ending: AskedToEnd::of_this_process(),
    })
    .with_standard_input(Box::new(std::io::stdin()));
}

/// Declare the input reader and attacher for who asked.
#[path = "who_asked_input.rs"]
mod who_asked_input;

/// Controls for the values made from parts and from this process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
