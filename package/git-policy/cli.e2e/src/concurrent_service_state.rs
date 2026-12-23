//! What:
//!  Shared state records for one scenario service's processes,
//!  logs and exit notices.
//! Why:
//!  The lifecycle module keeps one process,
//!  log marker,
//!  exit flag and disposable flag behind a lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const current = { child, log: '', ended: Promise.resolve(), disposed: false };
//! ```

/// Import the shared output capture type.
/// What:
///     `Capture` holds a child's standard error in anonymous files.
/// Why:
///     One process record keeps its marker and capture until the service is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.stderr text appended to the shared log string
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;

/// Import the pidfd pin and signal-delivery answer.
/// What:
///     `Pinned` holds a pidfd or its reason and `Delivered` reports whether a signal was sent.
/// Why:
///     State transitions signal only the process pinned at its launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, 'SIGTERM');
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    Pinned,
};

/// Import shared ownership and atomic state.
/// What:
///     `Arc` shares a process record across tasks and `AtomicBool` stores the ended flag.
/// Why:
///     Sync reads and background waits see the same exit notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let ended = false;
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Import an owned path buffer.
/// What:
///     `PathBuf` owns the socket path chosen by bind (siblings `Path` borrowed and `String` UTF-8).
/// Why:
///     The state keeps the chosen socket across launches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const served = { instance: '', socket: '' };
/// ```
use std::path::PathBuf;

/// Import the watch channel used to broadcast the exit event.
/// What:
///     `watch::Sender<bool>` stores the ended value and wakes subscribers.
/// Why:
///     `restartAfterExit` and stop await one exit notice without polling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = once(child, 'exit');
/// ```
use tokio::sync::watch;

/// What:
///  One launched process's marker and standard-error capture.
/// Why:
///  The service log concatenates a marker line and stderr text for every process in launch order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// current.log += `--- service process ${started.pid} ---\n` + stderrText;
/// ```
pub(crate) struct ProcessLog {
    /// The process number printed in the marker line.
    pub pid: u32,
    /// The anonymous-file capture of that process's standard error.
    pub capture: Arc<Capture>,
}

/// What:
///  The exit notice of one launched process.
/// Why:
///  Sync `hasExited` needs a flag while async stop and restartAfterExit need an event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = once(child, 'exit');
/// ```
pub(crate) struct ProcessExit {
    /// Whether the process has ended.
    ended: AtomicBool,
    /// The broadcast that wakes waiters once the process ended.
    notify: watch::Sender<bool>,
}

/// Methods over one process's exit notice.
impl ProcessExit {
    /// What:
    ///  Create a not-yet-ended exit notice.
    /// Why:
    ///  The background waiter stores the sender and later waiters subscribe to the same notice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ended = deferred<void>();
    /// ```
    pub fn new() -> Self {
        // What: `watch::channel(false)` returns the sender and one initial receiver, dropped here.
        // Why:  Keeping the sender in the shared exit record keeps the channel alive for later subscribers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [notify, _] = watchChannel(false);
        // ```
        let (notify, _initial): (watch::Sender<bool>, watch::Receiver<bool>) =
            watch::channel(false);
        return Self {
            ended: AtomicBool::new(false),
            notify,
        };
    }

    /// What:
    ///  Whether the process has ended.
    /// Why:
    ///  `has_exited` reads this flag without blocking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode !== null || signalCode !== null
    /// ```
    pub fn is_ended(&self) -> bool {
        return self.ended.load(Ordering::SeqCst);
    }

    /// What:
    ///  Mark the process ended and wake every waiter.
    /// Why:
    ///  Stop and restartAfterExit resume only after this process is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolve();
    /// ```
    pub fn finish(&self) {
        self.ended.store(true, Ordering::SeqCst);
        // What: `send_replace(true)` stores the value and wakes all receivers without failing when none listen.
        // Why:  A waiter that subscribes after the finish must read the already-true value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // notify(true);
        // ```
        let _replaced: bool = self.notify.send_replace(true);
    }

    /// What:
    ///  Wait until the process has ended.
    /// Why:
    ///  Both the stop deadline and restartAfterExit need an awaitable event rather than polling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await current.ended;
    /// ```
    pub async fn wait_until_ended(&self) {
        let mut receiver: watch::Receiver<bool> = self.notify.subscribe();
        if *receiver.borrow() {
            return;
        }
        loop {
            // What: `receiver.changed().await` resolves when the sender stores a new value or is dropped.
            // Why:  A dropped sender cannot report another exit state, so the wait ends safely.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await promise;
            // ```
            if receiver.changed().await.is_err() {
                return;
            }
            if *receiver.borrow() {
                return;
            }
        }
    }
}

/// What:
///  One running process's pid,
///  pin and exit notice.
/// Why:
///  Every lifecycle method reads one consistent record and never signals a different process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { child, pid, ended }
/// ```
pub(crate) struct RunningService {
    /// The process number of this launch.
    pub pid: u32,
    /// The pidfd pin taken while the child was this process's own unreaped child.
    pub pin: Pinned,
    /// This launch's exit notice.
    pub exit: Arc<ProcessExit>,
}

/// What:
///  The mutable lifecycle state shared by every scenario service call.
/// Why:
///  Public methods take `&self`,
///  so the current process,
///  log parts and disposal flag live behind a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const served = { instance: '', socket: '' };
/// const current = { child, log, ended, disposed: false };
/// ```
pub(crate) struct ServiceState {
    /// The instance name chosen by `bind`.
    pub instance: String,
    /// The socket path chosen by `bind`.
    pub socket: Option<PathBuf>,
    /// The current process,
    /// absent before the first launch.
    pub current: Option<Arc<RunningService>>,
    /// Every launched process's log marker and capture in launch order.
    pub log_parts: Vec<Arc<ProcessLog>>,
    /// Whether the scenario disposed the service.
    pub disposed: bool,
}

/// What:
///  Send one signal through a running process's pidfd pin.
/// Why:
///  A signal by number could reach a process that reused the number;
///  the pin names this child for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, signal);
/// ```
pub(crate) fn send_signal_to(
    running: &RunningService,
    signal: i32,
) -> Delivered {
    // What: `match &running.pin` borrows the pin and chooses the held member or its unproven reason.
    // Why:  Only a held pidfd may be signalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pin.kind === 'held') return pin.member.signal(signal);
    // return pin.kind;
    // ```
    return match &running.pin {
        Pinned::Held(member) => member.signal(signal),
        Pinned::Gone => Delivered::Gone,
        Pinned::Unproven => Delivered::Unproven,
    };
}
