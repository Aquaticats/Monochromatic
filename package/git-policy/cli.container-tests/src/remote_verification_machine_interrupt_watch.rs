//! The production interrupt watch of one rented gate call.
//! It installs the three interrupt handlers,
//! prints the standing machine notice through the shared line helper,
//! and ends the process by the signal that arrived.
//! Dropping the watch restores the actions it replaced.

use std::ffi::{
    c_int,
    c_void,
};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicI32,
    Ordering,
};
use std::sync::{
    Mutex,
    OnceLock,
};

use rustix::process::{
    getpid,
    kill_process,
};

use crate::guest_execution_live_steps::InterruptSignal;
use crate::guest_options_backend::{
    GuestBackend,
    machine_provider_name_of,
    provider_records_folder,
};
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_machine_interrupt_notice::interrupt_notice_line;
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

struct Notice {
    name: String,
    backend: GuestBackend,
}

#[derive(Default)]
struct WatchState {
    notice: Option<Notice>,
    previous: Vec<(c_int, usize)>,
}

/// The watch a rented gate call keeps until its work ends.
pub struct MachineInterruptWatch {
    active: bool,
}

impl RemoteGateWatch for MachineInterruptWatch {}

impl Drop for MachineInterruptWatch {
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

fn watch_state() -> &'static Mutex<WatchState> {
    return WATCH_STATE.get_or_init(|| return Mutex::new(WatchState::default()));
}

fn restore(state: &mut WatchState) {
    state.notice = None;
    while let Some((raw, previous)) = state.previous.pop() {
        // SAFETY: `previous` was read by `c_signal` for this same signal.
        let _restored: usize = unsafe { c_signal(raw, previous) };
    }
}

fn provider_folders() -> PathBuf {
    let home: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| return PathBuf::from("/"));
    let override_value: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
    return provider_records_folder(home.as_path(), override_value.as_deref());
}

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
