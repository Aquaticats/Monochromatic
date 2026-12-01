//! What:
//! The end of a search a caller's signal stopped:
//! the shadow puts that signal's default action back and raises it on itself,
//! so whoever started the search reads a process a signal ended,
//! exactly as it would without the shadow.
//! Why:
//! The cap makes the search a child of this process,
//! so the shadow is what the caller's shell waits for.
//! Ending with `128 + signal` as an ordinary exit status is not the same thing:
//! a shell,
//! Python's `subprocess`,
//! Node's `child_process`,
//! they all tell a death by a signal apart from an exit with a status,
//! and a bash script stops at a child a `SIGINT` ended while it goes on after one that exited with 130.
//! Measured on this branch's build,
//! 2026-12-01:
//! a script that runs the search and writes one line after it wrote that line through the shadow and did not
//! write it when the same search ran directly.
//! The cap's own stop is not such an end and keeps the status 124
//! (`CAPPED_EXIT_CODE`):
//! there the shadow ended the tool,
//! and no signal of the caller's ended the run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ending-by-the-callers-signal.ts
//! export function endByTheSignal(signal: number): never { ... }
//! ```

/// What:
/// `pub fn end_by_the_signal(signal: libc::c_int) -> !` gives that signal its default action and raises it on
/// this process,
/// which ends the run;
/// it never returns.
/// Why:
/// A parent has to see what `waitpid` reports as a death by a signal,
/// and the only way to be that is to die of it:
/// a status,
/// however chosen,
/// is read as an exit.
/// `!` is the return type of a function that never comes back,
/// so a caller cannot go on as if the search had ended quietly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endByTheSignal(signal: number): never { ... }
/// ```
pub fn end_by_the_signal(signal: libc::c_int) -> ! {
    // What:     `libc::signal(signal, libc::SIG_DFL)` sets that signal's disposition back to the default action,
    // which is what ends a process, and the answer (the disposition it replaced, this shadow's own handler) is
    // dropped because nothing is done with it.
    // Why:      The shadow installed a handler for this signal, and a handler the program holds is reset to the
    // default only by a start, which has already happened; the raise below would otherwise be recorded by the
    // handler and this function would return into a run that is over.
    // Gotcha:   The call is `unsafe` because a wrong action would make the kernel jump to a bad address;
    // `SIG_DFL` is a number, so no address is involved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // signal(signal, SIG_DFL);
    // ```
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
    }
    // What:     `std::mem::zeroed::<libc::sigset_t>()` is a signal set of all zeros, which `sigemptyset` then makes
    // an empty one, and `libc::sigaddset` adds this one signal to it;
    // `libc::pthread_sigmask(libc::SIG_UNBLOCK, &set, std::ptr::null_mut())` takes it out of this thread's mask.
    // Why:      A signal blocked in this process stays pending instead of being delivered, so the raise below would
    // return and the run would end with a status after all: the mask the caller left is the one thing that could
    // turn the death back into a code, and this is the only place it can be unmasked.
    // Gotcha:   A signal already pending is delivered during the unmask itself, so the raise after it may never run;
    // the two together are what make the end certain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const singleSignal = new SignalSet(); singleSignal.add(signal); sigprocmask('SIG_UNBLOCK', singleSignal);
    // ```
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, signal);
        libc::pthread_sigmask(libc::SIG_UNBLOCK, &set, std::ptr::null_mut());
    }
    // What:     `libc::raise(signal)` sends the signal to this very thread, so the kernel runs the default action
    // on the process that asks for it and the run ends here.
    // Why:      The signal arrived at this process, so it is this process that must die of it, and `raise` is the
    // call that cannot name another process by mistake.
    // Gotcha:   The call is `unsafe` because a wrong signal number would end the run some other way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // raise(signal);
    // ```
    unsafe {
        libc::raise(signal);
    }
    // What:     `libc::_exit(128 + signal)` ends the process at once with the code a shell prints for that signal,
    // without flushing a buffer or running a destructor.
    // Why:      A signal that is blocked never reached the handler above, so this line is reachable only if the
    // disposition change or the raise broke its own contract; the run still ends with the code this crate reported
    // before the signal took the place of the code, rather than returning into a run that is over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(128 + signal);
    // ```
    unsafe {
        libc::_exit(128 + signal)
    }
}
