//! Takes the interrupt Android's volume service sends to a process that holds a file of a card being taken out,
//! so the process is asked to close its files instead of being ended.
//!
//! The service (`vold`,
//! `KillProcessesUsingPath`) sends `SIGINT`,
//! waits five seconds,
//! and sends `SIGTERM` only to a process that still holds a file then.
//! An Android app leaves `SIGINT` at its default,
//! which ends the process.
//! The signal can arrive before the app hears the announcement that the volume is leaving.
//!
//! The handler does only what a signal handler may do:
//! it writes one byte into a pipe.
//! A thread of the app waits at the other end and closes the files.

/// Import the integer the system knows an open file by.
/// What:
///     `RawFd` is a plain 32-bit integer.
/// Why:
///     The two ends of the pipe are handed around as these numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a file descriptor is a `number`
/// ```
use std::os::fd::RawFd;
/// Import a value that is set once and read many times.
/// What:
///     `OnceLock` runs its initialiser the first time only,
/// also with two threads asking at once.
/// Why:
///     The handler is put in place once per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: `cached ??= start()`
/// ```
use std::sync::OnceLock;
/// Import a whole number that several threads and a signal handler may read and write.
/// What:
///     `AtomicI32` and `AtomicUsize` are numbers read and written in one step,
///     and `Ordering` says how strictly the steps keep their order.
/// Why:
///     A signal handler may not take a lock,
///     so what it reads has to be of this kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Atomics` on a `SharedArrayBuffer`
/// ```
use std::sync::atomic::{
    AtomicI32,
    AtomicUsize,
    Ordering,
};

/// The end of the pipe the handler writes into;
/// -1 until there is one.
static WRITE_END: AtomicI32 = AtomicI32::new(-1);

/// Whatever handled the signal before,
/// as the system records it:
/// an address,
/// or one of the two words for "default" and "ignore".
static BEFORE: AtomicUsize = AtomicUsize::new(libc::SIG_DFL);

/// The flags that came with [`BEFORE`],
/// which say how it is called.
static BEFORE_FLAGS: AtomicI32 = AtomicI32::new(0);

/// The end of the pipe the waiting thread reads,
/// or nothing when the handler could not be put in place.
static READ_END: OnceLock<Option<RawFd>> = OnceLock::new();

/// Puts the handler in place,
/// once.
/// Answers whether it is there.
pub(crate) fn take_interrupts() -> bool {
    return READ_END.get_or_init(install).is_some();
}

/// Waits until the signal has arrived since the last call.
/// Answers false when no handler is in place or the pipe broke,
/// so the caller stops asking.
pub(crate) fn wait_for_interrupt() -> bool {
    // `let Some(..) = .. else` takes the number out when there is one and leaves otherwise.
    let Some(Some(read_end)) = READ_END.get().copied() else {
        return false;
    };
    let mut byte = [0_u8; 1];
    loop {
        // SAFETY: the number is the pipe's read end, never closed, and the buffer holds the one byte asked for.
        let answer = unsafe { libc::read(read_end, byte.as_mut_ptr().cast(), 1) };
        if answer == 1 {
            return true;
        }
        // A read cut off by another signal is asked again; anything else would only fail again.
        if answer == 0 || std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted
        {
            tracing::warn!("the pipe of the interrupt broke");
            return false;
        }
    }
}

/// Makes the pipe,
/// remembers who handled the signal before and puts [`note_interrupt`] in its place.
fn install() -> Option<RawFd> {
    let mut ends: [RawFd; 2] = [-1; 2];
    // SAFETY: `pipe2` writes two integers into the array, which has room for two.
    if unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        tracing::warn!(cause = %std::io::Error::last_os_error(), "no pipe; the interrupt stays as it was");
        return None;
    }
    let [read_end, write_end] = ends;
    // The handler must never stand still: with the pipe full, a byte is already waiting and another adds nothing.
    // SAFETY: two integers and a flag; no memory of this program.
    unsafe { libc::fcntl(write_end, libc::F_SETFL, libc::O_NONBLOCK) };
    WRITE_END.store(write_end, Ordering::SeqCst);
    // SAFETY: an all-zero `sigaction` is a valid value of this plain C record.
    let mut before: libc::sigaction = unsafe { std::mem::zeroed() };
    // SAFETY: a null new action only asks; `before` has room for the answer.
    if unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut before) } != 0 {
        tracing::warn!(cause = %std::io::Error::last_os_error(), "the interrupt could not be asked about");
        return None;
    }
    // Stored before the handler is in place, so it never reads a half-told story.
    BEFORE_FLAGS.store(before.sa_flags, Ordering::SeqCst);
    BEFORE.store(before.sa_sigaction, Ordering::SeqCst);
    // SAFETY: as above.
    let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
    action.sa_sigaction = note_interrupt
        as extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void)
        as libc::sighandler_t;
    // `SA_RESTART` lets a read or write that the signal fell into go on instead of failing.
    action.sa_flags = libc::SA_SIGINFO | libc::SA_RESTART;
    // SAFETY: `action` is complete (its mask is empty, all zeroes) and the handler has the signature the flag says.
    if unsafe { libc::sigaction(libc::SIGINT, &action, std::ptr::null_mut()) } != 0 {
        tracing::warn!(cause = %std::io::Error::last_os_error(), "the interrupt could not be taken");
        return None;
    }
    return Some(read_end);
}

/// The place of the calling thread's last error number,
/// which Android and Linux name differently.
fn error_number() -> *mut libc::c_int {
    // `#[cfg(..)]` compiles the line below it for that system only.
    #[cfg(target_os = "android")]
    // SAFETY: the call takes nothing and answers the thread's own number.
    return unsafe { libc::__errno() };
    #[cfg(not(target_os = "android"))]
    // SAFETY: as above.
    return unsafe { libc::__errno_location() };
}

/// The handler.
/// Only calls that are safe inside a signal handler:
/// no memory is allocated and no lock is taken.
extern "C" fn note_interrupt(
    signal: libc::c_int,
    info: *mut libc::siginfo_t,
    context: *mut libc::c_void,
) {
    // The interrupted code may be about to read the error number, so it is put back.
    // SAFETY: the address is this thread's own error number.
    let held = unsafe { *error_number() };
    let byte = [1_u8; 1];
    // SAFETY: `write` is allowed in a handler; the buffer holds the one byte. A full pipe fails, which is fine.
    unsafe { libc::write(WRITE_END.load(Ordering::SeqCst), byte.as_ptr().cast(), 1) };
    // SAFETY: as above.
    unsafe { *error_number() = held };
    let before = BEFORE.load(Ordering::SeqCst);
    // Whoever handled the signal before still hears it. The default, ending the process, is what is taken away.
    if before == libc::SIG_DFL || before == libc::SIG_IGN {
        return;
    }
    if BEFORE_FLAGS.load(Ordering::SeqCst) & libc::SA_SIGINFO != 0 {
        // SAFETY: the system recorded this address as a handler of the three-argument kind.
        let handler = unsafe {
            std::mem::transmute::<
                usize,
                extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void),
            >(before)
        };
        handler(signal, info, context);
    } else {
        // SAFETY: the system recorded this address as a handler of the one-argument kind.
        let handler = unsafe { std::mem::transmute::<usize, extern "C" fn(libc::c_int)>(before) };
        handler(signal);
    }
}

/// Tests that raise the signal in a process of their own.
#[cfg(test)]
#[path = "interrupt_from_volume_service_tests.rs"]
mod tests;
