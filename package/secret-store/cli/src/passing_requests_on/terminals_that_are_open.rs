//! What:
//! Keeps the service there for as long as a terminal with stand-ins is open.
//! Why:
//! Whoever works in a terminal for hours without sending anything still uses the service.
//! It should not have to start anew under them.
//! Bazel's server stays for whoever keeps using it in the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class OpenTerminals { stayFor(program: RunningProgram, work: Work): void }
//! ```

/// What:
/// A list in which nothing is twice.
/// Why:
/// A terminal asks again when the rules change,
/// and it is still one terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Its errors come from asking Linux about a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

/// What:
/// An open file that is closed when the value goes away.
/// Why:
/// Linux gives one for a running program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::os::fd::OwnedFd;

/// What:
/// Sharing one value,
/// and changing it from several threads one after the other.
/// Why:
/// Questions are answered at the same time.
/// The list is held only for as long as adding or removing one entry takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: only one thing runs at a time.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
};

/// What:
/// Asking Linux for a handle to a running program.
/// Why:
/// The handle rings when the program ends,
/// so nobody has to look again and again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in only for own children: `child.once('exit', ...)`.
/// ```
use rustix::{
    io::Errno,
    process::{
        Pid,
        PidfdFlags,
        pidfd_open,
    },
};

/// What:
/// Waiting for a handle to ring,
/// and starting something beside the present work.
/// Why:
/// The answer to the terminal does not wait for its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a promise that nobody awaits.
/// ```
use tokio::{
    io::{
        Interest,
        unix::AsyncFd,
    },
    runtime::Handle,
};

/// What:
/// Writes a line to the log of the service.
/// Why:
/// A terminal that cannot be watched does not count,
/// and somebody should be able to find out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// A program with its number and its start.
/// Why:
/// The number alone goes to another program after a while.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunningProgram } from '../making_stand_ins/programs_that_are_running.ts';
/// ```
use crate::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// Counting what the service is doing.
/// Why:
/// An open terminal counts like an open connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Work } from './how_busy_it_is.ts';
/// ```
use crate::passing_requests_on::how_busy_it_is::{
    Begun,
    Work,
};

/// What:
/// The terminals that got stand-ins and are still open.
/// Why:
/// Each is counted once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpenTerminals { #known = new Set<string>(); }
/// ```
#[derive(Debug, Default)]
pub struct OpenTerminals {
    /// Those that are being watched.
    known: Mutex<HashSet<RunningProgram>>,
}

/// What:
/// Counting a terminal until it is closed.
/// Why:
/// This is all that the rest of the service needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpenTerminals { /* ... */ }
/// ```
impl OpenTerminals {
    /// What:
    /// Keeps the service busy until this program ends.
    /// Doing it again for the same program changes nothing.
    /// Why:
    /// Tests ask questions without a running service,
    /// and nothing has to be kept up there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stayFor(program: RunningProgram, work: Work): void
    /// ```
    pub fn stay_for(
        self: &Arc<OpenTerminals>,
        program: RunningProgram,
        work: &Arc<Work>,
    ) {
        let Ok(runtime) = Handle::try_current() else {
            return;
        };
        if !self.list().insert(program) {
            return;
        }
        let open: Begun = work.begin();
        let terminals: Arc<OpenTerminals> = Arc::clone(self);
        runtime.spawn(async move {
            if let Err(problem) = until_it_ends(program).await {
                remark(&format!(
                    "cannot tell when program {} ends, so the service does not stay for it: {problem}",
                    program.process
                ));
            }
            terminals.list().remove(&program);
            drop(open);
        });
    }

    /// What:
    /// The list,
    /// for as long as the returned value exists.
    /// Why:
    /// A thread that broke off cannot have left the list half changed,
    /// so it is still good.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: `this.#known`.
    /// ```
    fn list(&self) -> MutexGuard<'_, HashSet<RunningProgram>> {
        return self.known.lock().unwrap_or_else(PoisonError::into_inner);
    }
}

/// What:
/// Waits until a program ends.
/// Why:
/// The handle is asked for first and the start is looked at after it.
/// In the other order the number could belong to another program by then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function untilItEnds(program: RunningProgram): Promise<void>
/// ```
async fn until_it_ends(program: RunningProgram) -> io::Result<()> {
    let number: Option<Pid> = Pid::from_raw(program.process.cast_signed());
    let Some(process) = number else {
        return Err(io::Error::other("0 is not the number of a program"));
    };
    let handle: OwnedFd = match pidfd_open(process, PidfdFlags::NONBLOCK) {
        Ok(handle) => handle,
        Err(Errno::SRCH) => return Ok(()),
        Err(problem) => return Err(problem.into()),
    };
    if !program.still_runs()? {
        return Ok(());
    }
    // What:
    // `unsafe` says that a promise is kept which Rust cannot check.
    // Why:
    // The handle must stay open while it is watched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Nothing alike.
    // ```
    //
    // SAFETY: `handle` was opened just now, nobody else has it, and it moves into `bell`,
    // which closes it after it has stopped watching.
    let bell: AsyncFd<OwnedFd> =
        unsafe { AsyncFd::register_with_interest(handle, Interest::READABLE)? };
    bell.readable().await?.retain_ready();
    return Ok(());
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // terminals_that_are_open.unit.test.ts
/// ```
#[cfg(test)]
#[path = "terminals_that_are_open_tests.rs"]
mod tests;
