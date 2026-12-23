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
    AtomicI32,
    Ordering,
};
/// Import the lock and one-time cell that keep the watch state and the started pipe installed once.
use std::sync::{
    Mutex,
    OnceLock,
};

/// Import the process calls that end the process by the signal that arrived.
use rustix::process::{
    getpid,
    kill_process,
};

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
use crate::remote_machine_interrupt_notice::interrupt_notice_line;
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
struct Notice {
    /// The guest name the notice tells the person to delete.
    name: String,
    /// The backend whose provider name and delete words the notice spells.
    backend: GuestBackend,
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
impl RemoteGateWatch for MachineInterruptWatch {}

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

/// What:
///  `fn handle_interrupt` restores the replaced actions,
///  prints the standing machine's notice and ends the process by the signal.
/// Why:
///  the notice tells the person how to delete the machine a signal left standing,
///  and the exit status names the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleInterrupt(signal: InterruptSignal): void { restore(state); console.error(interruptNoticeLine(...)); process.kill(process.pid, signal); process.exit(128 + raw); }
/// ```
fn handle_interrupt(signal: InterruptSignal) {
    let state = watch_state();
    let (taken_notice, previous) = match state.lock() {
        Ok(mut guard) => (guard.notice.take(), std::mem::take(&mut guard.previous)),
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            (guard.notice.take(), std::mem::take(&mut guard.previous))
        }
    };
    let Some(notice) = taken_notice else {
        return;
    };
    for (raw, action) in previous.into_iter().rev() {
        // SAFETY: `action` was the previous action read for this signal.
        let _restored: usize = unsafe { c_signal(raw, action) };
    }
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
    let _sent = kill_process(getpid(), signal.signal());
    std::process::exit(128 + signal.raw());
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
