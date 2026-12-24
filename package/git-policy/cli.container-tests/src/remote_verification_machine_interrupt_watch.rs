//! The production interrupt watch of one rented gate call.
//! It installs the three interrupt handlers,
//! prints the standing machine notice through the shared line helper,
//! and ends the process by the signal that arrived.
//! Dropping the watch restores the actions it replaced.

/// Import the C integer and void pointer types the hand-written `signal` and `write` declarations use.
use std::ffi::{
    c_int,
    c_void,
};
/// Import the `Read` trait:
/// the watcher thread reads wake bytes from the pipe through its `read` method.
use std::io::Read;
/// Import the raw-descriptor conversion that stores the pipe's write end for the signal handler.
use std::os::fd::AsRawFd;
/// Import the owned path type the provider records folder is built as.
use std::path::PathBuf;
/// Import the atomic integer and its ordering for the wake descriptor and the last signal number the handler records.
use std::sync::atomic::{
    AtomicBool,
    AtomicI32,
    AtomicUsize,
    Ordering,
};
/// Import the sleeps and clock of the bounded waits.
/// What:
///  `Duration` is a length of time and `Instant` a clock reading.
/// Why:
///  every wait here has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the lock and one-time cell that keep the watch state and the started pipe installed once.
use std::sync::{
    Mutex,
    OnceLock,
};

/// Import the process calls that end the process by the signal that arrived.
use rustix::process::{
    Pid,
    Signal,
    WaitOptions,
    getpid,
    kill_process,
    kill_process_group,
    waitpid,
};

/// Import the destroy of one machine and its outcomes.
use crate::remote_machine_destroy::{
    MachineDestroyOutcome,
    destroy_one_machine,
};
/// Import the runner the destroy's programs go through.
use crate::remote_machine_program_runner::CliRemoteMachineProgramRunner;
/// Import the bound of a create and of a destroy.
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;

/// Import the signal enum that names the three terminating signals and converts a raw number to one.
use crate::guest_execution_live_steps::InterruptSignal;
/// Import the guest backend record and its helpers that name the standing machine's provider for the notice.
use crate::guest_options_backend::{
    GuestBackend,
    machine_provider_name_of,
    provider_records_folder,
};
/// Import the guest facts record naming the guest the notice names.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the shared line builder that spells the interrupt notice and its delete command.
use crate::remote_machine_interrupt_notice::{
    delete_request_of,
    interrupt_notice_line,
};
/// Import the gate's watch trait that the returned handle implements.
use crate::remote_verdict_machine_operations::RemoteGateWatch;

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

/// The pipe write end,
/// written by the signal handler.
static PIPE_WRITE_FD: AtomicI32 = AtomicI32::new(-1);
/// The last signal number the handler recorded.
static PENDING_SIGNAL: AtomicI32 = AtomicI32::new(0);
/// Set once the wake pipe and its watcher thread have started.
static PIPE_STARTED: OnceLock<()> = OnceLock::new();
/// The live pipe writer,
/// kept open for the process's life.
static PIPE_WRITER: OnceLock<std::io::PipeWriter> = OnceLock::new();
/// The active notice and the actions replacing the signal dispositions.
static WATCH_STATE: OnceLock<Mutex<WatchState>> = OnceLock::new();

/// What:
///  `struct Notice` holds what the interrupt notice prints:
///  the guest's name and the backend that names its provider.
/// Why:
///  the signal handler reads these two values through the process-wide watch state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Notice = { name: string; backend: GuestBackend };
/// ```
/// One checks call an interrupt ends with the gate.
struct ChecksToEnd {
    /// Its machine's name.
    name: String,
    /// Its process group,
    /// which is also its process number.
    process_group: Option<i32>,
}

/// Set by the signal handler itself,
/// so the running call sees at once that it is being ended.
static SIGNALLED: AtomicBool = AtomicBool::new(false);
/// How many creates are running,
/// which an interrupt waits for before it destroys.
static CREATING: AtomicUsize = AtomicUsize::new(0);

/// What:
///  `CreateInFlight` counts one create for as long as the value lives;
///  `impl Drop` below takes it back when it goes out of scope.
/// Why:
///  a destroy that runs before the create ends would leave the machine that appears after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using creating = aCreateInFlight();
/// ```
pub struct CreateInFlight;

impl Drop for CreateInFlight {
    fn drop(&mut self) {
        // `fetch_sub` subtracts from the shared counter in one step no other thread can split.
        let _before: usize = CREATING.fetch_sub(1, Ordering::SeqCst);
        wait_to_be_ended_when_signalled();
    }
}

/// Count one create,
/// and start none once an interrupt is being handled.
pub fn a_create_in_flight() -> CreateInFlight {
    let _before: usize = CREATING.fetch_add(1, Ordering::SeqCst);
    if SIGNALLED.load(Ordering::SeqCst) {
        let _taken_back: usize = CREATING.fetch_sub(1, Ordering::SeqCst);
        wait_to_be_ended_when_signalled();
    }
    return CreateInFlight;
}

/// Whether an interrupt is ending this call.
pub fn an_interrupt_is_ending_this_call() -> bool {
    return SIGNALLED.load(Ordering::SeqCst);
}

/// The interrupt's own thread ends the process,
/// so the running call goes no further.
fn wait_to_be_ended_when_signalled() {
    // `while` with `park` sleeps this thread until the process ends.
    while SIGNALLED.load(Ordering::SeqCst) {
        std::thread::park_timeout(Duration::from_secs(1));
    }
}

struct Notice {
    /// The guest name the notice tells the person to delete.
    name: String,
    /// The backend whose provider name and delete words the notice spells.
    backend: GuestBackend,
    /// The log folder of the call,
    /// which a destroy writes its step log into.
    log_dir: String,
    /// Whether an interrupt destroys the machine,
    /// and then whether the call keeps it.
    destroys: Option<bool>,
    /// The checks call that runs beside this one.
    checks: Option<ChecksToEnd>,
}

/// What:
///  `struct WatchState` holds the active notice and the signal actions the watch replaced,
///  behind one process-wide lock.
/// Why:
///  the handler and the dropping guard both read and rewrite the same state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchState = { notice: Notice | null; previous: [number, number][] };
/// ```
#[derive(Default)]
struct WatchState {
    /// The notice the next signal prints,
    /// absent when no machine stands announced.
    notice: Option<Notice>,
    /// Each signal number and the action that was in place before the watch installed its handler.
    previous: Vec<(c_int, usize)>,
}

/// The watch a rented gate call keeps until its work ends.
pub struct MachineInterruptWatch {
    /// Whether the watch installed its handlers,
    /// so a second drop removes nothing.
    active: bool,
}

/// Marks the production watch as a gate watch handle;
/// the trait has no methods of its own.
impl RemoteGateWatch for MachineInterruptWatch {
    fn destroy_on_interrupt(&self, keep_machine: bool) {
        with_the_notice(|notice| notice.destroys = Some(keep_machine));
    }

    fn end_the_checks_on_interrupt(&self, checks_machine: &str, process_group: Option<i32>) {
        with_the_notice(|notice| {
            notice.checks = Some(ChecksToEnd {
                name: checks_machine.to_string(),
                process_group,
            });
        });
    }
}

/// Lend the standing notice to one change.
/// `impl FnOnce(&mut Notice)` is a callback run once with the record to change.
fn with_the_notice(change: impl FnOnce(&mut Notice)) {
    let mut guard = match watch_state().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(notice) = guard.notice.as_mut() {
        change(notice);
    }
}

/// Restores the replaced signal actions and clears the notice when the gate call's watch drops.
impl Drop for MachineInterruptWatch {
    /// What:
    ///  `fn drop` clears the notice and puts every replaced signal action back when the wave is still active.
    /// Why:
    ///  a later signal must take the process's default action,
    ///  not this call's notice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { restore(watchState()); }
    /// ```
    fn drop(&mut self) {
        // An interrupt being handled ends the process itself,
        // after the destroys this call would otherwise cut short.
        wait_to_be_ended_when_signalled();
        if !self.active {
            return;
        }
        self.active = false;
        let state = watch_state();
        match state.lock() {
            Ok(mut guard) => restore(&mut guard),
            Err(poisoned) => restore(&mut poisoned.into_inner()),
        }
    }
}

/// What:
///  `fn watch_state` answers the process-wide watch state,
///  creating it on first use.
/// Why:
///  the handler,
///  the installer and the dropping guard all share one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let watchState: WatchState | undefined; function getWatchState() { return watchState ??= { notice: null, previous: [] }; }
/// ```
fn watch_state() -> &'static Mutex<WatchState> {
    return WATCH_STATE.get_or_init(|| return Mutex::new(WatchState::default()));
}

/// What:
///  `fn restore` clears the notice and puts every replaced signal action back through `c_signal`.
/// Why:
///  a watch's removal must leave the process's signal dispositions exactly as it found them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restore(state: WatchState): void { state.notice = null; while (state.previous.length) { const [raw, previous] = state.previous.pop()!; signal(raw, previous); } }
/// ```
fn restore(state: &mut WatchState) {
    state.notice = None;
    while let Some((raw, previous)) = state.previous.pop() {
        // SAFETY: `previous` was read by `c_signal` for this same signal.
        let _restored: usize = unsafe { c_signal(raw, previous) };
    }
}

/// What:
///  `fn provider_folders` answers the folder the virtual-provider records are read from,
///  honouring the override variable over the home folder.
/// Why:
///  the notice names the provider of a virtual machine from the record found there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providerRecordsFolder(home, process.env.MVM_PROVIDER_RECORDS_DIR);
/// ```
fn provider_folders() -> PathBuf {
    let home: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| return PathBuf::from("/"));
    let override_value: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
    return provider_records_folder(home.as_path(), override_value.as_deref());
}

/// What:
///  `fn note_signal` records the signal number and writes one wake byte to the pipe.
/// Why:
///  a signal handler may only set an atomic and write a byte,
///  so the watcher thread does the printing and ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSignal(raw: number) { pendingSignal = raw; fs.writeSync(pipeWriteFd, Buffer.from([1])); }
/// ```
extern "C" fn note_signal(raw: c_int) {
    PENDING_SIGNAL.store(raw, Ordering::SeqCst);
    SIGNALLED.store(true, Ordering::SeqCst);
    let descriptor: c_int = PIPE_WRITE_FD.load(Ordering::SeqCst);
    if descriptor >= 0 {
        let byte: u8 = 1;
        // SAFETY: `c_write` takes one open descriptor and a valid byte pointer.
        unsafe {
            let _written: isize = c_write(
                descriptor,
                std::ptr::from_ref(&byte).cast::<c_void>(),
                1,
            );
        }
    }
}

/// What:
///  `fn start_the_watch_pipe` creates the wake pipe and its watcher thread once per process and answers at once when already started.
/// Why:
///  the handler needs an open descriptor to write,
///  and the watcher thread turns each wake byte into the notice and exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!pipeStarted) { const [reader, writer] = makePipe(); spawn(() => { for (;;) { read(reader); handleInterrupt(...); } }); }
/// ```
fn start_the_watch_pipe() {
    if PIPE_STARTED.get().is_some() {
        return;
    }
    let Ok((mut reader, writer)): Result<(std::io::PipeReader, std::io::PipeWriter), std::io::Error> =
        std::io::pipe()
    else {
        return;
    };
    PIPE_WRITE_FD.store(writer.as_raw_fd(), Ordering::SeqCst);
    let _kept: Result<(), std::io::PipeWriter> = PIPE_WRITER.set(writer);
    let _started: Result<(), ()> = PIPE_STARTED.set(());
    let _spawned = std::thread::Builder::new()
        .name(String::from("remote-gate-signals"))
        .spawn(move || {
            let mut byte: [u8; 1] = [0];
            loop {
                match reader.read(&mut byte) {
                    Ok(0) => return,
                    Ok(_read) => {}
                    Err(_unreadable) => return,
                }
                let raw: c_int = PENDING_SIGNAL.swap(0, Ordering::SeqCst);
                if let Some(signal) = InterruptSignal::from_raw(raw) {
                    handle_interrupt(signal);
                }
            }
        });
}

/// Handle one signal:
/// end what the notice names,
/// say so,
/// and end this process by the same signal.
fn handle_interrupt(signal: InterruptSignal) {
    let state = watch_state();
    // `take()` moves the notice out,
    // so a second signal finds none and cuts nothing short.
    let taken_notice: Option<Notice> = match state.lock() {
        Ok(mut guard) => guard.notice.take(),
        Err(poisoned) => poisoned.into_inner().notice.take(),
    };
    let Some(notice) = taken_notice else {
        return;
    };
    match notice.destroys {
        None => {
            let provider: String = machine_provider_name_of(
                &notice.backend,
                notice.name.as_str(),
                provider_folders().as_path(),
            );
            let line: String = interrupt_notice_line(
                signal.name(),
                notice.name.as_str(),
                provider.as_str(),
                notice.backend.mvm_argument_words.as_slice(),
            );
            eprintln!("{line}");
        }
        Some(keep_machine) => end_the_machines(signal, &notice, keep_machine),
    }
    let previous: Vec<(c_int, usize)> = match state.lock() {
        Ok(mut guard) => std::mem::take(&mut guard.previous),
        Err(poisoned) => std::mem::take(&mut poisoned.into_inner().previous),
    };
    for (raw, action) in previous.into_iter().rev() {
        let _restored: usize = unsafe { c_signal(raw, action) };
    }
    let _sent = kill_process(getpid(), signal.signal());
    std::process::exit(128 + signal.raw());
}

/// What:
///  `end_the_machines` destroys the call's machine,
///  unless it keeps it,
///  and ends the checks call beside it and its machine.
///  The two go at once,
///  each on a thread of its own.
/// Why:
///  an interrupted call costs no more money,
///  and whoever sent the signal may follow it with a kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all([destroyMachine(), endChecksCall()]);
/// ```
fn end_the_machines(signal: InterruptSignal, notice: &Notice, keep_machine: bool) {
    let remove_words: &[String] = notice.backend.mvm_argument_words.as_slice();
    let kept: &str = if keep_machine {
        "keeps"
    } else {
        "destroys"
    };
    eprintln!(
        "git-policy rented machine: {} ended this call, so it {kept} '{}' before it ends; a machine that still stands afterwards is deleted with: {}",
        signal.name(),
        notice.name,
        delete_request_of(notice.name.as_str(), remove_words)
    );
    // The checks call is told first;
    // it destroys its own machine.
    let group: Option<Pid> = notice
        .checks
        .as_ref()
        .and_then(|checks| return checks.process_group)
        .and_then(Pid::from_raw);
    if let Some(found) = group {
        let _sent = kill_process_group(found, Signal::TERM);
    }
    // `scope` runs threads that may borrow this function's values,
    // and waits for them all before it returns.
    std::thread::scope(|scope| {
        if let Some(checks) = &notice.checks {
            let _checks_ended = scope.spawn(move || {
                if let Some(found) = group {
                    wait_for_the_end_of(found);
                }
                // By name too,
                // for a call that could not destroy its own.
                destroy_and_say(checks.name.as_str(), notice);
            });
        }
        if !keep_machine {
            wait_for_the_creates();
            destroy_and_say(notice.name.as_str(), notice);
        }
    });
}

/// Wait,
/// under the bound of a create,
/// until none is running.
fn wait_for_the_creates() {
    let started: Instant = Instant::now();
    while CREATING.load(Ordering::SeqCst) > 0
        && started.elapsed() < Duration::from_millis(RECIPE_STEP_TIMEOUT_MS.unsigned_abs())
    {
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Wait,
/// under the bound of a destroy,
/// until the child of this number ended.
fn wait_for_the_end_of(child: Pid) {
    let started: Instant = Instant::now();
    while started.elapsed() < Duration::from_millis(RECIPE_STEP_TIMEOUT_MS.unsigned_abs()) {
        // `Ok(None)` is a child still running;
        // an error is a child the call's own thread already reaped.
        match waitpid(Some(child), WaitOptions::NOHANG) {
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            _ended => return,
        }
    }
}

/// Destroy one machine by name and print what became of it.
fn destroy_and_say(name: &str, notice: &Notice) {
    let chosen: GuestFacts = GuestFacts {
        name: name.to_string(),
        log_dir: notice.log_dir.clone(),
    };
    let mut runner: CliRemoteMachineProgramRunner = CliRemoteMachineProgramRunner::new();
    match destroy_one_machine(&mut runner, &chosen, &notice.backend) {
        MachineDestroyOutcome::Destroyed => {
            eprintln!("git-policy rented machine: '{name}' is destroyed and is no longer billed");
        }
        MachineDestroyOutcome::AlreadyGone => {
            eprintln!("git-policy rented machine: '{name}' is already gone, so nothing is billed");
        }
        MachineDestroyOutcome::Failed { reason } => {
            eprintln!(
                "git-policy rented machine: destroying '{name}' failed: {reason}; it may still be billed; delete it with: {}",
                delete_request_of(name, notice.backend.mvm_argument_words.as_slice())
            );
        }
    }
}

/// Install the interrupt watch for one rented gate call.
pub fn install_machine_interrupt_watch(
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> MachineInterruptWatch {
    start_the_watch_pipe();
    let state = watch_state();
    let mut guard = match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    restore(&mut guard);
    guard.notice = Some(Notice {
        name: chosen.name.clone(),
        backend: backend.clone(),
        log_dir: chosen.log_dir.clone(),
        destroys: None,
        checks: None,
    });
    let handler: usize = note_signal as *const () as usize;
    for signal in InterruptSignal::watched() {
        // SAFETY: `c_signal` takes a signal number and one action value.
        let previous: usize = unsafe { c_signal(signal.raw(), handler) };
        guard.previous.push((signal.raw(), previous));
    }
    return MachineInterruptWatch {
        active: true,
    };
}
