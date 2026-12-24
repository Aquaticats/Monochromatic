//! What:
//! The calls into the kernel that a test cannot make against a stand-in process table:
//! a handle on a process,
//! the signal through it,
//! and the user namespaces above a process's own.
//! Why:
//! A test states a table of files and hands in its own answers for these.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export interface Held { end(): void }
//! export interface Kernel { hold(pid: number): Held; userNamespacesAbove(procRoot: string, pid: number): string[] }
//! ```

/// What:
///     `File` is an open file,
///     closed when it is dropped.
/// Why:
///     A namespace is asked for its parent through an open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FileHandle, open } from 'node:fs/promises'
/// ```
use std::fs::File;
/// What:
///     `AsRawFd` lends a file's descriptor number,
///     `FromRawFd` takes ownership of one,
///     and `OwnedFd` is a descriptor that is closed when dropped.
/// Why:
///     The parent namespace comes back as a new descriptor number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a file handle has an `fd` number.
/// ```
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
/// What:
///     `Path` is a borrowed file system path.
/// Why:
///     The table's root is lent to these calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

/// What:
///     `rustix` is a Rust library of safe wrappers around the system calls of Linux.
///     A pidfd is a descriptor that names one process for as long as it is held;
///     `pidfd_open` makes one and `pidfd_send_signal` signals through it.
/// Why:
///     A process number is given to a new process once the old one ended,
///     and a handle is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no pidfd; `process.kill(pid)` takes the reusable number.
/// ```
use rustix::process::{
    Pid,
    PidfdFlags,
    Signal,
    pidfd_open,
    pidfd_send_signal,
};

/// What:
///     `const` is a value fixed when the program is built.
///     This is the most user namespaces the kernel nests (`user_namespaces(7)`).
/// Why:
///     It bounds the walk upward,
///     so the walk cannot go on without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_NESTED_USER_NAMESPACES = 32
/// ```
const MOST_NESTED_USER_NAMESPACES: usize = 32;

/// What:
///     `trait` is an interface.
///     This one is a handle on one process.
/// Why:
///     A test's handle records the signal instead of sending it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Held { end(): void }
/// ```
pub trait Held {
    /// Ends the process the handle was taken on;
    /// one that already ended counts as ended.
    fn end(&self) -> Result<(), String>;
}

/// The two questions a stand-in answers for itself.
pub trait Kernel {
    /// A handle on the process that has this number now.
    fn hold(
        &self,
        pid: i32,
    ) -> Result<Box<dyn Held>, String>;

    /// What:
    ///     the names,
    ///     as `/proc` spells them,
    ///     of every user namespace above the one of process `pid`,
    ///     as far as this account may see.
    /// Why:
    ///     A container that runs in a namespace of its own below a pause process's one keeps that pause process.
    fn user_namespaces_above(
        &self,
        proc_root: &Path,
        pid: i32,
    ) -> std::io::Result<Vec<String>>;
}

/// The kernel of the computer this program runs on.
pub struct RealKernel;

/// A real pidfd.
struct RealHeld {
    /// The descriptor that names the process.
    handle: OwnedFd,
}

/// What:
///     `impl Held for RealHeld` gives `RealHeld` the methods of the interface.
/// Why:
///     The pass signals through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RealHeld implements Held { ... }
/// ```
impl Held for RealHeld {
    /// `SIGKILL` is what Podman itself sends its pause process in `podman system migrate`.
    fn end(&self) -> Result<(), String> {
        // What: `&self.handle` lends the descriptor; `Err(..SRCH)` is "no such process".
        // Why: a process that ended on its own is what was wanted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { send(handle, 'SIGKILL') } catch (e) { if (e.code !== 'ESRCH') throw e }
        // ```
        return match pidfd_send_signal(&self.handle, Signal::KILL) {
            Ok(()) | Err(rustix::io::Errno::SRCH) => Ok(()),
            Err(error) => Err(format!("the signal was not sent ({error})")),
        };
    }
}

/// The real calls.
impl Kernel for RealKernel {
    /// Opens a pidfd.
    fn hold(
        &self,
        pid: i32,
    ) -> Result<Box<dyn Held>, String> {
        // What: `let Some(found) = .. else` takes the value out of an `Option`, or runs the block, which must leave.
        // `Pid::from_raw` answers nothing for zero and below.
        // Why: no handle exists for those numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pid <= 0) throw new Error(...)
        // ```
        let Some(found) = Pid::from_raw(pid) else {
            return Err(format!("{pid} is no process number"));
        };
        return match pidfd_open(found, PidfdFlags::empty()) {
            // What: `Box::new` puts the handle on the heap, so it can stand for the interface.
            // Why: the caller keeps handles of one type.
            Ok(handle) => Ok(Box::new(RealHeld {
                handle,
            })),
            Err(error) => Err(format!("no handle could be opened on it ({error})")),
        };
    }

    /// Walks `NS_GET_PARENT` upward (`ioctl_ns(2)`).
    fn user_namespaces_above(
        &self,
        proc_root: &Path,
        pid: i32,
    ) -> std::io::Result<Vec<String>> {
        // What: `?` returns the error to the caller at once.
        // Why: a namespace that cannot be opened leaves the question unanswered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let current = await open(`${procRoot}/${pid}/ns/user`)
        // ```
        let mut current: File = File::open(proc_root.join(pid.to_string()).join("ns/user"))?;
        // The names found so far, the nearest first.
        let mut above: Vec<String> = Vec::new();
        for _ in 0..MOST_NESTED_USER_NAMESPACES {
            // What: `unsafe` marks a call whose rules the compiler cannot check: a C function, here `ioctl`.
            // `as_raw_fd` lends the descriptor number; `NS_GET_PARENT` takes no further argument.
            // Why: the library offers no wrapper for this question.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parent: number = ioctl(current.fd, NS_GET_PARENT)
            // ```
            let parent: libc::c_int =
                unsafe { libc::ioctl(current.as_raw_fd(), libc::NS_GET_PARENT) };
            if parent < 0 {
                let error: std::io::Error = std::io::Error::last_os_error();
                // `EPERM` says the parent is outside what this account's namespace may see: the top was reached.
                if error.raw_os_error() == Some(libc::EPERM) {
                    return Ok(above);
                }
                return Err(error);
            }
            // What: `from_raw_fd` takes ownership of the new number, so that it is closed with `current`.
            // Why: the kernel made it for this process and nothing else holds it.
            current = File::from(unsafe { OwnedFd::from_raw_fd(parent) });
            let name: std::path::PathBuf =
                std::fs::read_link(format!("/proc/self/fd/{}", current.as_raw_fd()))?;
            above.push(name.to_string_lossy().into_owned());
        }
        return Ok(above);
    }
}
