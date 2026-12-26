//! What:
//!  The production signal backend and process-wide holds of the live-step registry.
//! Why:
//!  Install handlers,
//!  wake a watcher thread through a pipe and stop each recorded process group,
//!  while the pure registry stays free of process state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.on('SIGINT', stopEveryLiveStepAndEndAsTheSignalEnds);
//! ```

/// Import the registry,
/// its backend trait and the three terminating signals the production backend installs handlers for.
use crate::guest_execution_live_steps::{
    InterruptSignal,
    LiveSignalBackend,
    LiveSteps,
};
/// Import the process calls from the `rustix` crate:
/// the watcher thread's own number,
/// the kill call and the process-group kill call.
use rustix::process::{
    Pid,
    Signal,
    getpid,
    kill_process,
    kill_process_group,
};
/// Import the C integer type and the C void pointer type that the hand-written `signal` and `write` declarations use.
use std::ffi::{
    c_int,
    c_void,
};
/// Import the `Read` trait:
/// the watcher thread drains the wake pipe through its `read` method.
use std::io::Read;
/// Import the raw-descriptor conversion needed to hand the pipe's write end to the signal handler's `write` call.
use std::os::fd::AsRawFd;
/// Import the atomic integer,
/// which holds the handler's wake descriptor so the handler reads it without a lock.
use std::sync::atomic::{
    AtomicI32,
    Ordering,
};
/// Import the lock and the one-time cell that keep the process-wide registry and the saved handler actions installed once.
use std::sync::{
    Mutex,
    OnceLock,
};
/// Import the clock and the span type of the standard library.
/// The wait for a starting step needs both.
use std::time::{
    Duration,
    Instant,
};

/// How long a signal waits for a step that is just starting.
/// A start is one `fork` and one `exec`,
/// milliseconds even on a machine that tests six crates at once,
/// where the signal met one on 2026-12-26 (GitHub run 51989568214);
/// the bound only keeps a start stuck on a dead disk from making Ctrl-C useless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longestWaitForAStart = 5_000;
/// ```
pub const LONGEST_WAIT_FOR_A_START: Duration = Duration::from_secs(5);

/// The pause between two looks at a starting step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lookAgainForAStart = 5;
/// ```
const LOOK_AGAIN_FOR_A_START: Duration = Duration::from_millis(5);

unsafe extern "C" {
    /// Install or restore one signal action and answer the previous action.
    #[link_name = "signal"]
    fn c_signal(
        signum: c_int,
        handler: usize,
    ) -> usize;
    /// Write bytes to one descriptor,
    /// as the handler's wake byte.
    #[link_name = "write"]
    fn c_write(
        descriptor: c_int,
        buffer: *const c_void,
        length: usize,
    ) -> isize;
}

/// The pipe write end's number,
/// which the signal handler writes one byte to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let wakeWrite = -1;
/// ```
static PIPE_WRITE_FD: AtomicI32 = AtomicI32::new(-1);

/// The signal number the handler recorded,
/// zero while none has arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let pendingSignal = 0;
/// ```
static PENDING_SIGNAL: AtomicI32 = AtomicI32::new(0);

/// Set once the wake pipe and its watcher thread have started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let pipeStarted = false;
/// ```
static PIPE_STARTED: OnceLock<()> = OnceLock::new();

/// The live pipe writer,
/// kept open for the process's life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wakeWriter = incoming.writer;
/// ```
static PIPE_WRITER: OnceLock<std::io::PipeWriter> = OnceLock::new();

/// The handler that records the signal and wakes the watcher thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on(signal, () => { pending = signal; wake(); });
/// ```
extern "C" fn note_signal(raw: c_int) {
    // Store the first signal number and write one byte to the wake pipe.
    // Why: Only atomics and write are async-signal-safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pending = raw; wakePipe.write(1);
    // ```
    PENDING_SIGNAL.store(raw, Ordering::SeqCst);
    let descriptor: c_int = PIPE_WRITE_FD.load(Ordering::SeqCst);
    if descriptor >= 0 {
        let byte: u8 = 1;
        // SAFETY: `c_write` takes one open descriptor and a valid one-byte pointer for this call; a failed write is ignored.
        unsafe {
            let _written: isize =
                c_write(descriptor, std::ptr::from_ref(&byte).cast::<c_void>(), 1);
        }
    }
}

/// Install the watch pipe,
/// its watcher thread and the handlers for the three signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (stepsKept.size === 1) watchForSignals();
/// ```
fn start_the_watch_pipe() {
    // Start the pipe and thread once, and leave the process as it was on failure.
    // Why: A failed pipe cannot stop a step and the caller still waits under its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (watching) return; watching = true; const [reader, writer] = pipe(); spawn(() => watch(reader));
    // ```
    if PIPE_STARTED.get().is_some() {
        return;
    }
    let Ok((mut reader, writer)): Result<
        (std::io::PipeReader, std::io::PipeWriter),
        std::io::Error,
    > = std::io::pipe() else {
        return;
    };
    let descriptor: c_int = writer.as_raw_fd();
    PIPE_WRITE_FD.store(descriptor, Ordering::SeqCst);
    let _kept_writer: Result<(), std::io::PipeWriter> = PIPE_WRITER.set(writer);
    let _started: Result<(), ()> = PIPE_STARTED.set(());
    let spawned_watcher = std::thread::Builder::new()
        .name(String::from("guest-step-signals"))
        .spawn(move || {
            // Read one wake byte per signal and handle the recorded signal.
            // Why: Stopping groups and printing belong outside the signal handler.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (true) { await readByte(reader); handle(pendingSignal); }
            // ```
            let mut byte: [u8; 1] = [0];
            loop {
                match reader.read(&mut byte) {
                    Ok(0) => return,
                    Ok(_read) => {}
                    Err(_unreadable) => return,
                }
                let raw: c_int = PENDING_SIGNAL.swap(0, Ordering::SeqCst);
                let Some(signal) = InterruptSignal::from_raw(raw) else {
                    continue;
                };
                handle_interrupt(signal);
            }
        });
    let _thread: Result<std::thread::JoinHandle<()>, std::io::Error> = match spawned_watcher {
        Ok(handle) => Ok(handle),
        Err(error) => Err(error),
    };
}

/// Stop every recorded step and end the process for one delivered signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopEveryLiveStepAndEndAsTheSignalEnds(signal);
/// ```
fn handle_interrupt(signal: InterruptSignal) {
    // Lock the process-wide live steps and run the stop.
    // Why: The handler only wakes this normal thread, where locking is safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // liveStepsRegistry.stopAndEnd(signal);
    // ```
    let table: &Mutex<LiveSteps<ProcessSignalBackend>> = production_live_steps();
    let began: Instant = Instant::now();
    loop {
        // Let a step that is just starting be recorded first, without holding the lock its record needs.
        // Why: Its process may run already, and only the record names it; ending now would leave it behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (steps.aStepIsStarting() && elapsed() < LONGEST_WAIT_FOR_A_START) await sleep(LOOK_AGAIN_FOR_A_START);
        // ```
        match table.lock() {
            Ok(mut steps) => {
                if !steps.a_step_is_starting() || began.elapsed() >= LONGEST_WAIT_FOR_A_START {
                    steps.stop_every_live_step_and_end_as_the_signal_ends(signal);
                    return;
                }
            }
            Err(_poisoned) => {
                end_as_signal(signal);
                return;
            }
        }
        std::thread::sleep(LOOK_AGAIN_FOR_A_START);
    }
}

/// Restore the default action of one signal and end this process by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopWatching(); process.kill(process.pid, signal);
/// ```
fn end_as_signal(signal: InterruptSignal) {
    // Restore the default action, then send the signal to this process.
    // Why: A shell must report the interrupt as it did before a driver watched it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.removeAllListeners(signal); process.kill(process.pid, signal);
    // ```
    // SAFETY: `c_signal` takes a signal number and one previous action, both integers here.
    let _restored: usize = unsafe { c_signal(signal.raw(), 0) };
    let _sent: Result<(), rustix::io::Errno> = kill_process(getpid(), signal.signal());
    std::process::exit(128 + signal.raw());
}

/// The real backend over the process's own signal handlers and standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processBackend = { watch: watchForSignals, unwatch: stopWatching, stopGroup: stopProcessGroup, ... };
/// ```
#[derive(Default)]
pub struct ProcessSignalBackend {
    /// The actions that were in place before this watch installed its handlers.
    previous: Vec<(c_int, usize)>,
}

/// Holds the handler actions that were in place before the first watch,
/// so removal can put the caller's actions back.
impl ProcessSignalBackend {
    /// A backend that has installed no handlers yet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ProcessSignalBackend();
    /// ```
    pub fn new() -> Self {
        // Start with no saved actions.
        // Why: The first watch reads and keeps the process's current actions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { previous: [] };
        // ```
        return Self {
            previous: Vec::new(),
        };
    }
}

/// Installs the three handlers and the wake pipe on the first watch and stops each recorded process group when a signal arrives.
impl LiveSignalBackend for ProcessSignalBackend {
    /// Install the watch pipe and the handlers for the three signals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchForSignals();
    /// ```
    fn watch(&mut self) {
        // Start the pipe and install each handler, recording the old action.
        // Why: Removal must put the caller's actions back unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const signal of watched) process.on(signal, handler);
        // ```
        if !self.previous.is_empty() {
            return;
        }
        start_the_watch_pipe();
        for signal in InterruptSignal::watched() {
            // Install `note_signal` and keep the action it replaced.
            // Why: The handler only records and wakes; the watcher thread stops steps.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const previous = process.on(signal, handler);
            // ```
            let handler: usize = note_signal as *const () as usize;
            // SAFETY: `c_signal` takes a signal number and one action value; the handler is this module's extern C function.
            let previous: usize = unsafe { c_signal(signal.raw(), handler) };
            self.previous.push((signal.raw(), previous));
        }
    }

    /// Put back every action replaced by the last watch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopWatching();
    /// ```
    fn unwatch(&mut self) {
        // Restore each saved action in reverse installation order.
        // Why: The next signal must have the action the caller had before the watch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [signal, previous] of saved.reverse()) signal(signal, previous);
        // ```
        while let Some((raw, previous)) = self.previous.pop() {
            // SAFETY: `previous` was read by `c_signal` for this same signal; restoring it touches no memory.
            let _restored: usize = unsafe { c_signal(raw, previous) };
        }
    }

    /// Kill one started step's process group.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopProcessGroup({ child });
    /// ```
    fn stop_group(
        &mut self,
        pid: u32,
    ) {
        // Send SIGKILL to the group whose leader has this process number.
        // Why: A step's helpers share its group and must stop with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { process.kill(-pid, 'SIGKILL'); } catch (error) { if (code !== 'ESRCH') throw error; child.kill('SIGKILL'); }
        // ```
        let Ok(raw_pid) = i32::try_from(pid) else {
            return;
        };
        let Some(process_id) = Pid::from_raw(raw_pid) else {
            return;
        };
        let _killed: Result<(), rustix::io::Errno> = kill_process_group(process_id, Signal::KILL);
    }

    /// Print one line and a newline to standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(line);
    /// ```
    fn write_line(
        &mut self,
        line: &str,
    ) {
        // Write the line with one newline, ignoring a closed standard error.
        // Why: The interrupt line is the last output a dying driver gives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write(`${line}\n`);
        // ```
        /// Import the `Write` trait:
        /// the interrupt line is written to standard error through its `write_all` method.
        use std::io::Write;
        let mut stderr = std::io::stderr();
        let _written = stderr.write_all(line.as_bytes());
        let _ending = stderr.write_all(b"\n");
    }

    /// End this process by the signal's default action.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.kill(process.pid, signal);
    /// ```
    fn end_as(
        &mut self,
        signal: InterruptSignal,
    ) {
        // Delegate to the shared end function.
        // Why: The watcher's poisoned fallback uses the same ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // endAsSignal(signal);
        // ```
        end_as_signal(signal);
    }
}

/// The process-wide live steps over the real signal backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let productionRegistry;
/// ```
static PRODUCTION: OnceLock<Mutex<LiveSteps<ProcessSignalBackend>>> = OnceLock::new();

/// The one process-wide live-step registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function productionLiveSteps() { return productionRegistry ??= new LiveSteps(processBackend); }
/// ```
pub fn production_live_steps() -> &'static Mutex<LiveSteps<ProcessSignalBackend>> {
    // Build the registry on first need.
    // Why: A process that runs no step keeps its signal actions untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return productionRegistry ??= new LiveSteps(processBackend);
    // ```
    return PRODUCTION.get_or_init(|| {
        return Mutex::new(LiveSteps::new(ProcessSignalBackend::new()));
    });
}

/// What:
///  The hold that keeps the watch for one step's start or wait.
///  Dropping it releases its token and removes the watch once none is left.
/// Why:
///  Rust has no `using` declaration,
///  so a value's drop is the scope's release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using watching = keepTheWatchWhileAStepStarts();
/// ```
pub struct LiveStepWatch {
    /// The token this hold releases,
    /// absent once dropped.
    token: Option<u64>,
}

/// Releases this watch token from the process-wide registry when the hold leaves its scope.
impl Drop for LiveStepWatch {
    /// Release the watch token once the hold leaves its scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { releaseTheWatch({ kept }); }
    /// ```
    fn drop(&mut self) {
        // Take the token and remove it from the process-wide registry.
        // Why: A dropped hold must not leave a watch or double-release a token.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // releaseTheWatch({ kept: this.kept });
        // ```
        let Some(token) = self.token.take() else {
            return;
        };
        let table: &Mutex<LiveSteps<ProcessSignalBackend>> = production_live_steps();
        match table.lock() {
            Ok(mut steps) => {
                let _released: bool = steps.release_watch(token);
            }
            Err(_poisoned) => {}
        }
    }
}

/// Keep the watch from before a step starts until its hold is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watching = keepTheWatchWhileAStepStarts();
/// ```
pub fn keep_the_watch_while_a_step_starts() -> LiveStepWatch {
    // Add a token through the process-wide registry.
    // Why: A signal during the kernel's start is queued for the watcher thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = Symbol(); keepTheWatch({ kept }); return hold;
    // ```
    let table: &Mutex<LiveSteps<ProcessSignalBackend>> = production_live_steps();
    let token: u64 = match table.lock() {
        Ok(mut steps) => steps.keep_watch_while_a_step_starts(),
        Err(poisoned) => poisoned.into_inner().keep_watch_while_a_step_starts(),
    };
    return LiveStepWatch {
        token: Some(token),
    };
}

/// What:
///  The hold that keeps one started step recorded until its wait answers.
///  Dropping it forgets the step and releases its watch token.
/// Why:
///  A signal after the step's wait answered must neither stop it again nor name a step that has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using held = holdTheLiveStep({ child, step });
/// ```
pub struct LiveStepHeld {
    /// The entry number this hold releases,
    /// absent once dropped.
    entry: Option<u64>,
}

/// Removes this started step from the process-wide registry and releases its watch token when the hold leaves its scope.
impl Drop for LiveStepHeld {
    /// Forget the step and release its token once the hold leaves its scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { if (liveSteps.delete(child)) releaseTheWatch({ kept }); }
    /// ```
    fn drop(&mut self) {
        // Take the entry number, remove it, and release its token.
        // Why: A wait that ended leaves no entry a later signal could stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.release();
        // ```
        let Some(entry) = self.entry.take() else {
            return;
        };
        let table: &Mutex<LiveSteps<ProcessSignalBackend>> = production_live_steps();
        match table.lock() {
            Ok(mut steps) => {
                let _released: bool = steps.release_step(entry);
            }
            Err(_poisoned) => {}
        }
    }
}

/// Record one started step for as long as its wait lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holdTheLiveStep({ child, step });
/// ```
pub fn hold_the_live_step(
    pid: u32,
    step: String,
) -> LiveStepHeld {
    // Insert the step through the process-wide registry.
    // Why: A signal that ends the driver stops this step's group first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // liveSteps.set(child, step); keepTheWatch({ kept }); return hold;
    // ```
    let table: &Mutex<LiveSteps<ProcessSignalBackend>> = production_live_steps();
    let entry: u64 = match table.lock() {
        Ok(mut steps) => steps.hold_live_step(pid, step),
        Err(poisoned) => poisoned.into_inner().hold_live_step(pid, step),
    };
    return LiveStepHeld {
        entry: Some(entry),
    };
}
