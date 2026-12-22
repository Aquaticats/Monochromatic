//! What:
//!  The captured child result and the one-shot state that publishes it to waiting callers.
//! Why:
//!  The runner settles after the leader exits and both output streams close,
//!  and every `outcome()` call must observe the same captured bytes and duration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = (async function settle(): Promise<ProcessOutcome> { ... })();
//! ```

/// Import the shared settled-process record the report ledger already defines.
/// What:
///     `ProcessOutcome` holds the exit code,
///     optional signal name,
///     streams and rounded duration.
/// Why:
///     Attempt and auxiliary records consume this exact record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;

/// Import the atomic flag read by marker waits and callers.
/// What:
///     `AtomicBool` publishes whether settlement has happened.
/// Why:
///     `isSettled()` is synchronous while the settlement task runs on the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { settled: false };
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Import the reference counter and lock that share the captured result across callers.
/// What:
///     `Arc` keeps one captured result alive and `Mutex` guards the watch receiver.
/// Why:
///     Several `outcome()` calls and one background task read the one result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let settledValue: ProcessOutcome | undefined;
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// Import the watch channel that tells waiters when the result is present.
/// What:
///     `watch::Sender` publishes the one captured value and `watch::Receiver` waits for it.
/// Why:
///     A waiter that arrives after settlement still reads the stored value without a lost wake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await promise;
/// ```
use tokio::sync::watch;

/// Import the signal constants that name a terminating signal as Node does.
/// What:
///     `Signal::from_named_raw` turns the raw number into a named signal value.
/// Why:
///     Node reports `signalCode` as words like `SIGTERM` and `SIGKILL`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.signalCode // 'SIGTERM' | 'SIGKILL' | null
/// ```
use rustix::process::Signal;

/// What:
///  The exact bytes and exit facts one child produced.
/// Why:
///  `runBytes` needs raw standard output bytes while `ProcessOutcome` carries lossy text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode: number; signal?: string; stdout: Buffer; stderr: Buffer; durationMs: number }
/// ```
pub(crate) struct CapturedProcess {
    /// Exit status code,
    /// or `-1` when a signal ended the leader.
    pub(crate) exit_code: i32,
    /// Node signal name when a signal ended the leader.
    pub(crate) signal: Option<String>,
    /// Exact captured standard output bytes.
    pub(crate) stdout: Vec<u8>,
    /// Exact captured standard error bytes.
    pub(crate) stderr: Vec<u8>,
    /// Rounded milliseconds from start to settlement.
    pub(crate) duration_ms: f64,
}

/// Methods for turning captured bytes into the shared outcome record.
impl CapturedProcess {
    /// What:
    ///  Decode both streams as lossy UTF-8 and build the ledger outcome.
    /// Why:
    ///  `runProcess` and `RunningProcess::outcome` return the same record as TypeScript's `ProcessOutcome`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { exitCode, ...(signal ? { signal } : {}), stdout: stdoutBytes.toString('utf8'), stderr: stderrBytes.toString('utf8'), durationMs }
    /// ```
    pub(crate) fn process_outcome(&self) -> ProcessOutcome {
        return ProcessOutcome {
            exit_code: f64::from(self.exit_code),
            signal: self.signal.clone(),
            stdout: String::from_utf8_lossy(self.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(self.stderr.as_slice()).into_owned(),
            duration_ms: self.duration_ms,
        };
    }
}

/// What:
///  The settlement flag and stored result shared by a running process and its waiters.
/// Why:
///  `isSettled()` is synchronous and `outcome()` may be awaited any number of times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { settled: false };
/// const outcome = promise;
/// ```
pub(crate) struct SettlementState {
    /// The watch receiver kept so every waiter clones its own receiver before awaiting.
    receiver: Mutex<watch::Receiver<Option<Arc<CapturedProcess>>>>,
    /// Whether the settlement task has finished and published its result.
    settled: AtomicBool,
}

/// What:
///  The task-side publisher of one settlement state.
/// Why:
///  Only the settlement task owns the sender and publishes the result exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let resolveOutcome: (value: ProcessOutcome) => void;
/// ```
pub(crate) struct SettlementPublisher {
    /// The state whose flag and stored value this publisher sets.
    state: Arc<SettlementState>,
    /// The watch sender that wakes every waiting receiver.
    sender: watch::Sender<Option<Arc<CapturedProcess>>>,
}

/// What:
///  Create one empty settlement state and its single publisher.
/// Why:
///  The running handle keeps the state and the background task keeps the publisher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { promise, resolve } = Promise.withResolvers<ProcessOutcome>();
/// ```
pub(crate) fn new_settlement() -> (Arc<SettlementState>, SettlementPublisher) {
    let (sender, receiver) = watch::channel::<Option<Arc<CapturedProcess>>>(None);
    let state = Arc::new(SettlementState {
        receiver: Mutex::new(receiver),
        settled: AtomicBool::new(false),
    });
    return (
        Arc::clone(&state),
        SettlementPublisher {
            state,
            sender,
        },
    );
}

/// Methods for publishing the one captured result.
impl SettlementPublisher {
    /// What:
    ///  Mark the state settled and send its captured result to every waiter.
    /// Why:
    ///  A marker wait that sees the settled flag must no longer wait for the process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state.settled = true;
    /// resolve(captured);
    /// ```
    pub(crate) fn publish(
        &self,
        captured: CapturedProcess,
    ) {
        self.state.settled.store(true, Ordering::SeqCst);
        // The state keeps a receiver for its whole life, so a send can fail only after the state itself is gone.
        match self.sender.send(Some(Arc::new(captured))) {
            Ok(()) => {}
            Err(_no_waiters) => {}
        }
    }
}

/// Methods for reading and awaiting one settlement state.
impl SettlementState {
    /// What:
    ///  Report whether the process has settled.
    /// Why:
    ///  `waitForMarker` polls this without awaiting the outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state.settled
    /// ```
    pub(crate) fn is_settled(&self) -> bool {
        return self.settled.load(Ordering::SeqCst);
    }

    /// What:
    ///  Wait until the settlement task publishes the captured result and return it.
    /// Why:
    ///  Every outcome caller awaits this one state and reads the same result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await running.outcome
    /// ```
    pub(crate) async fn wait(&self) -> Arc<CapturedProcess> {
        let mut receiver: watch::Receiver<Option<Arc<CapturedProcess>>> = match self.receiver.lock()
        {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        loop {
            if let Some(found) = receiver.borrow_and_update().clone() {
                return found;
            }
            if receiver.changed().await.is_err() {
                let empty: CapturedProcess = CapturedProcess {
                    exit_code: -1,
                    signal: None,
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    duration_ms: 0.0,
                };
                return Arc::new(empty);
            }
        }
    }
}

/// What:
///  Name one terminating signal as Node reports `signalCode`.
/// Why:
///  The captured process outcomes store words such as `SIGTERM`,
///  while Unix exit statuses hold signal numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.constants.signals.SIGTERM === 15; // reverse lookup gives 'SIGTERM'
/// ```
pub(crate) fn signal_name(signal_number: i32) -> Option<String> {
    let signal: Signal = Signal::from_named_raw(signal_number)?;
    let name: &'static str = match signal {
        Signal::HUP => "SIGHUP",
        Signal::INT => "SIGINT",
        Signal::QUIT => "SIGQUIT",
        Signal::ILL => "SIGILL",
        Signal::TRAP => "SIGTRAP",
        Signal::ABORT => "SIGABRT",
        Signal::BUS => "SIGBUS",
        Signal::FPE => "SIGFPE",
        Signal::KILL => "SIGKILL",
        Signal::USR1 => "SIGUSR1",
        Signal::SEGV => "SIGSEGV",
        Signal::USR2 => "SIGUSR2",
        Signal::PIPE => "SIGPIPE",
        Signal::ALARM => "SIGALRM",
        Signal::TERM => "SIGTERM",
        Signal::CHILD => "SIGCHLD",
        Signal::CONT => "SIGCONT",
        Signal::STOP => "SIGSTOP",
        Signal::TSTP => "SIGTSTP",
        Signal::TTIN => "SIGTTIN",
        Signal::TTOU => "SIGTTOU",
        Signal::URG => "SIGURG",
        Signal::XCPU => "SIGXCPU",
        Signal::XFSZ => "SIGXFSZ",
        Signal::VTALARM => "SIGVTALRM",
        Signal::PROF => "SIGPROF",
        Signal::WINCH => "SIGWINCH",
        Signal::IO => "SIGIO",
        Signal::POWER => "SIGPWR",
        Signal::SYS => "SIGSYS",
        _ => return None,
    };
    return Some(String::from(name));
}
