//! What:
//! The signals a person or a script sends to stop a search,
//! carried through the shadow to the tool it started.
//! Why:
//! Before the cap the searched-on process number was the real tool's own,
//! so `kill <pid>` and `timeout 1 rg ...` ended the search.
//! With the cap that number names the shadow,
//! and a signal left unpassed would stop the shadow while the tool kept running with nobody reading its output.
//! Carrying the signal is what keeps the old behaviour.
//! What was tried first and why it is not here:
//! `prctl(PR_SET_PDEATHSIG)` asks the kernel for a signal when the parent dies,
//! and it does not reach a tool of this crate.
//! Measured 2026-11-30:
//! `strace` shows the call succeeding in the child and `PR_GET_PDEATHSIG` reads 15 back inside a
//! program that exec'd after the call,
//! and in a run of four shapes the tool still ran a second after the shadow was killed in the two whose end is a
//! script or a second `exec`.
//! A script-shaped tool (GNU's `egrep` and `fgrep` are scripts) is exactly that shape,
//! so a rule that holds for some tools and not for others is not one this crate ships.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // carrying-a-stop-signal.ts
//! export function listenForStopSignals(): void { ... }
//! export function takeCarriedSignal(): number | undefined { ... }
//! export function carryToTheTool(child: ChildProcess): void { ... }
//! ```

/// Imports `Child`,
/// the started real tool the signal is carried to.
use std::process::Child;

/// Imports `AtomicI32` (a number two threads or a signal handler and the program can share safely)
/// and `Ordering`,
/// which says how strictly the two sides see each other's writes.
use std::sync::atomic::{
    AtomicI32,
    Ordering,
};

/// What:
/// `const CARRIED_SIGNALS: [libc::c_int; 4]` is the four signals a person or a script sends to stop a search:
/// `SIGINT` (Ctrl-C and `kill -INT`),
/// `SIGTERM` (`kill`,
/// `timeout`),
/// `SIGHUP` (a closed terminal) and `SIGQUIT`.
/// The sibling collection a reader might expect is `Vec<...>`,
/// which would allocate for a list that is baked into the program;
/// an array of four is the simplest thing that holds them.
/// Why:
/// These are the signals whose only sensible meaning for a search is "end",
/// so each is carried to the tool instead of ending the shadow alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARRIED_SIGNALS = ['SIGINT', 'SIGTERM', 'SIGHUP', 'SIGQUIT'];
/// ```
const CARRIED_SIGNALS: [libc::c_int; 4] = [
    libc::SIGINT,
    libc::SIGTERM,
    libc::SIGHUP,
    libc::SIGQUIT,
];

/// What:
/// `static CARRIED: AtomicI32 = AtomicI32::new(0);` is the one slot the signal handler writes the signal number into.
/// Zero means "no signal is waiting",
/// which is the value the constants above never take.
/// Why:
/// A signal handler may only do what the kernel can do without allocating,
/// and storing one number in a place the program already has is such an act;
/// the tool is signalled by the program itself,
/// after the handler returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let carried = 0;
/// ```
static CARRIED: AtomicI32 = AtomicI32::new(0);

/// What:
/// `extern "C" fn note_signal(signal: libc::c_int)` is the handler itself:
/// it records which signal arrived and returns.
/// Why:
/// It runs in the middle of whatever the shadow was doing (usually a read of the tool's pipe),
/// so it must not do more
/// than record;
/// `extern "C"` is the calling convention the kernel enters a handler with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSignal(signal: number): void { carried = signal; }
/// ```
extern "C" fn note_signal(signal: libc::c_int) {
    // What:     `CARRIED.store(signal, Ordering::SeqCst)` writes the signal number where `take_carried_signal` reads it;
    // `SeqCst` is the strictest ordering and needs no reasoning about the other side.
    // Why:      A plain write would be undefined behaviour between a handler and the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // carried = signal;
    // ```
    CARRIED.store(signal, Ordering::SeqCst);
}

/// What:
/// `pub fn listen_for_stop_signals()` makes this process record the four carried signals instead of dying of them.
/// Why:
/// A recorded signal is one the shadow can pass on and still report;
/// a signal that kills the shadow leaves the tool running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listenForStopSignals(): void {
///   for (const signal of CARRIED_SIGNALS) process.on(signal, () => { carried = signal; });
/// }
/// ```
pub fn listen_for_stop_signals() {
    for signal in CARRIED_SIGNALS {
        // What:     `libc::sigaction` installs a handler for one signal;
        // `std::mem::zeroed()` gives the record the system expects, filled in below.
        // Why:      The call is `unsafe` because a wrong record would make the kernel jump to a bad address.
        // Gotcha:   `sa_flags` must stay zero: with `SA_RESTART` the kernel would restart the read of the tool's pipe,
        // and the shadow would never return to carry the signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sigaction(signal, { handler: noteSignal, flags: 0 });
        // ```
        unsafe {
            // What:     `std::mem::zeroed::<libc::sigaction>()` is a record of all zeros: no handler, an empty signal
            // mask and no flags.
            // Why:      Everything below is then set explicitly, and a field this code forgets stays a zero the kernel
            // reads as "nothing".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const action = { handler: 0, mask: [], flags: 0 };
            // ```
            let mut action: libc::sigaction = std::mem::zeroed();
            // What:     `note_signal as *const () as libc::sighandler_t` is the handler's address as the number the
            // kernel takes;
            // the record has no other way to name a function.
            // Why:      The kernel calls this number when the signal arrives.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // action.handler = addressOf(noteSignal);
            // ```
            action.sa_sigaction = note_signal as *const () as libc::sighandler_t;
            // What:     `libc::sigemptyset(&mut action.sa_mask)` fills the mask with no signals, so a second signal can
            // arrive while the handler runs.
            // Why:      The handler is one atomic write and needs no protection, and blocking a `SIGKILL`-adjacent
            // signal would only delay it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sigemptyset(action.mask);
            // ```
            libc::sigemptyset(&mut action.sa_mask);
            // What:     `libc::sigaction(signal, &action, std::ptr::null_mut())` installs the record for one signal and
            // keeps no copy of the old one;
            // `std::ptr::null_mut()` is "nowhere" for that third argument.
            // Why:      The old disposition is never restored, because the shadow's own end is the end of the run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sigaction(signal, action, null);
            // ```
            libc::sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}

/// What:
/// `pub fn take_carried_signal() -> Option<libc::c_int>` answers the signal a handler recorded since the last call,
/// and clears the slot.
/// Why:
/// A signal is carried once:
/// `swap(0)` reads the number and puts "nothing waiting" back in one step,
/// so two calls cannot carry the same signal twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function takeCarriedSignal(): number | undefined {
///   const signal = carried; carried = 0; return signal === 0 ? undefined : signal;
/// }
/// ```
pub fn take_carried_signal() -> Option<libc::c_int> {
    // What:     `CARRIED.swap(0, Ordering::SeqCst)` exchanges the slot's value for zero and hands back what was there.
    // Why:      Reading and clearing in one operation is what makes each signal carried exactly once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signal = atomicSwap(carried, 0);
    // ```
    let recorded: libc::c_int = CARRIED.swap(0, Ordering::SeqCst);
    if recorded == 0 {
        // What:     `None` is the absent case of `Option`, which says "no signal is waiting" without a number that
        // could be confused with a signal.
        // Why:      The caller must tell "nothing" apart from "signal number zero", which the kernel never sends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     `Some(recorded)` is the present case of `Option`, wrapping the signal's number.
    // Why:      The caller carries that number to the tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return signal;
    // ```
    return Some(recorded);
}

/// What:
/// `pub fn carry_to_the_tool(child: &mut Child)` sends the tool the signal a handler recorded,
/// and does nothing when none is waiting or when the tool has already ended.
/// Why:
/// This is the whole point of the part:
/// `kill <pid>` and `timeout` then end the search as they did before the cap,
/// and the run reports the signal's code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function carryToTheTool(child: ChildProcess): void {
///   const signal = takeCarriedSignal();
///   if (signal === undefined) return;
///   if (!childStillRunning(child)) return;
///   kill(child.pid, signal);
/// }
/// ```
pub fn carry_to_the_tool(child: &mut Child) {
    let Some(signal): Option<libc::c_int> = take_carried_signal() else {
        return;
    };
    // What:     `child.try_wait()` asks whether the tool has ended without waiting for it, and collects it when it has.
    // Why:      A process number may be reused once its process is collected, so a signal may only be sent while this
    // child is unreaped and therefore cannot be another process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (child.tryWait() !== undefined) return;
    // ```
    match child.try_wait() {
        Ok(None) => {}
        Ok(Some(_)) => return,
        Err(_) => return,
    }
    // What:     `libc::kill(child.id() as libc::pid_t, signal)` sends the signal to the tool's process number;
    // `as libc::pid_t` renames the unsigned number the standard library gives as the signed one the kernel takes.
    // Why:      The call is `unsafe` because a wrong number would signal another process;
    // the two steps above prove this one names the tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(child.pid, signal);
    // ```
    unsafe {
        libc::kill(child.id() as libc::pid_t, signal);
    }
}

/// The unit tests of the slot and of the decision to carry.
#[cfg(test)]
#[path = "carrying_a_stop_signal_tests.rs"]
mod tests;
