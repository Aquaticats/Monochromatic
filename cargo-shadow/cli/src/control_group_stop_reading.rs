//! What:
//! The group's population and the readings a control can replace.
//! A stop takes the moment it measures itself against,
//! the record of each member it lists,
//! and the wait between two passes,
//! as one interface that a control hands stand-ins through.
//! Why:
//! Issue 6528 and issue 6577 ask what the stop does for a member the kernel is holding,
//! and no control on this machine can put a real process into an uninterruptible disk wait
//! (`doc/troubleshooting/sigkill-does-not-end-a-process-in-uninterruptible-sleep.md`,
//! "Verification":
//! it takes a stalled disk,
//! a dead network file system or a stopped file-system server,
//! and the synthetic load that would make one is banned by `AGENTS.md` rule `NLG`).
//! Nor can a control wait the ceiling out.
//! So the stop takes these three from a value it is handed:
//! the production stop is handed the kernel's own clock and its own reading of `/proc`,
//! and a control is handed a clock that runs fast and a record it writes itself.
//! Both an open events file and a recovery read use the same population parser.
//! Split out of `control_group_stop.rs`,
//! which keeps the stop and the loop that asks,
//! so that file stays under the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // control-group-stop-reading.ts
//! export interface StopReading {
//!   now(): number
//!   standing(pid: number, deadline: number): MemberStanding
//!   wait(events: FileHandle, span: number): void
//! }
//! export const KERNEL_READING: StopReading
//! ```

/// What:
/// `use super::report::members::MemberStanding;` imports what the record of one member says.
/// Why:
/// The interface answers with that one type,
/// so a control writes the same states the kernel's own reading produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MemberStanding } from './control_group_stop_report.ts';
/// ```
use super::report::members::MemberStanding;
/// What:
/// `use super::report::standing_of_within;` imports the kernel reading of one process's threads,
/// which `KernelReading` is built from.
/// Why:
/// The production stop and a control must answer the same interface,
/// so the production answer is the reading that exists rather than a second copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { standingOfWithin } from './control_group_stop_report.ts';
/// ```
use super::report::standing_of_within;
/// What:
/// `use rustix::event::{PollFd, PollFlags, Timespec, poll};` imports the wait on `cgroup.events` for the next change.
/// Why:
/// The production wait sleeps on the kernel's own notification rather than polling in a loop,
/// so it costs nothing while it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { poll, PollFd, PollFlags, Timespec } from 'rustix/event';
/// ```
use rustix::event::{
    PollFd,
    PollFlags,
    Timespec,
    poll,
};
/// What:
/// `use rustix::io::Errno;` imports the error code of an interrupted wait.
/// Why:
/// `EINTR` ends one wait without ending the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Errno } from 'rustix/io';
/// ```
use rustix::io::Errno;
/// What:
/// `use std::fs;` imports the file system module so this file can name `fs::File`.
/// Why:
/// The wait watches one open `cgroup.events` file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
/// `use std::io;` imports the input/output error type.
/// Why:
/// A wait that could not be made is an error of the stop,
/// and the loop answers it to its caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an ordinary thrown Error in TS
/// ```
use std::io;
/// What:
/// `use std::os::unix::fs::FileExt;` imports the positional read that does not move the file's position.
/// Why:
/// `populated_through` re-reads `cgroup.events` from its start on every pass,
/// which is also what arms the file for `poll`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::os::unix::fs::FileExt;
/// What:
/// `use std::time::{Duration, Instant};` imports a span of time and a point on the monotonic clock.
/// Why:
/// Every bound the stop judges is a `Duration` read against an `Instant`,
/// and a control's clock produces points on the same kind of clock so no comparison mixes two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // numbers of milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `pub(crate) trait StopReading` is what the stop of a scope reads from the world while it waits.
/// Why:
/// A trait is the one shape that lets the production stop and a control's stand-in answer the same three questions,
/// and a control states its own clock and its own member records without a global a later test could inherit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface StopReading {
///   now(): number
///   standing(pid: number, deadline: number): MemberStanding
///   wait(events: FileHandle, span: number): void
/// }
/// ```
pub(crate) trait StopReading {
    /// What:
    /// `fn now(&self) -> Instant` is the moment the stop measures its bound,
    /// its looks and its ceiling against.
    /// Why:
    /// One clock for every judgment of the stop,
    /// so a control that runs time faster cannot make one judgment disagree with another.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// now(): number
    /// ```
    fn now(&self) -> Instant;

    /// What:
    /// `fn standing(&self, pid: i32, deadline: Instant) -> MemberStanding` says what one listed member's threads are doing,
    /// or why they could not be read,
    /// or that the bound passed first.
    /// Why:
    /// This is the fact the stop's longer wait rests on,
    /// so it is the fact a control writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standing(pid: number, deadline: number): MemberStanding
    /// ```
    fn standing(
        &self,
        pid: i32,
        deadline: Instant,
    ) -> MemberStanding;

    /// What:
    /// `fn wait(&self, events: &fs::File, span: Duration) -> io::Result<()>` passes up to `span` of the world's time,
    /// or less when the scope changes.
    /// Why:
    /// The stop's own loop must not sleep past its bound or its ceiling,
    /// and a control must not sleep at all,
    /// so the wait is one of the three things handed in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait(events: FileHandle, span: number): void
    /// ```
    fn wait(
        &self,
        events: &fs::File,
        span: Duration,
    ) -> io::Result<()>;
}

/// The reading a real stop is given:
/// the kernel's clock and the kernel's own record of each member.
pub(crate) struct KernelReading;

/// What:
/// `impl StopReading for KernelReading` answers the three questions from this machine.
/// Why:
/// The production path must not carry a special case for a test,
/// so the ordinary answers live behind the same interface a control uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an object literal with three methods
/// ```
impl StopReading for KernelReading {
    /// What:
    /// `fn now(&self) -> Instant` is the monotonic clock of this process.
    /// Why:
    /// The bound and the ceiling are real waits of a real run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// now() { return performance.now() }
    /// ```
    fn now(&self) -> Instant {
        return Instant::now();
    }

    /// What:
    /// `fn standing(&self, pid: i32, deadline: Instant) -> MemberStanding` is the reading of `/proc` for that member.
    /// Why:
    /// It is the one place the state letter and the pending-signal masks of a member are read,
    /// so the production answer and the refusal's words cannot disagree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standing(pid, deadline) { return standingOfWithin(pid, deadline) }
    /// ```
    fn standing(
        &self,
        pid: i32,
        deadline: Instant,
    ) -> MemberStanding {
        return standing_of_within(pid, deadline);
    }

    /// What:
    /// `fn wait(&self, events: &fs::File, span: Duration) -> io::Result<()>` watches `cgroup.events` for the next change
    /// and gives up after `span`.
    /// Why:
    /// The kernel tells the stop the moment the scope empties,
    /// so a wait that ends early costs nothing and a wait that ends at `span` is the next pass's turn.
    /// An interrupted wait is not an error:
    /// the loop asks the kernel again at its top.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait(events, span) { poll([events], span) }
    /// ```
    fn wait(
        &self,
        events: &fs::File,
        span: Duration,
    ) -> io::Result<()> {
        let timeout: Timespec = Timespec {
            tv_sec: i64::try_from(span.as_secs()).unwrap_or(0),
            tv_nsec: i64::from(span.subsec_nanos()),
        };
        let mut watched = [PollFd::new(events, PollFlags::PRI)];
        // What:     `return match ...` hands the wait's answer back: nothing for a change or an interrupted wait, and the
        //           error itself for any other refusal.
        // Why:      An interrupted wait is not a failure, and every other error is one the stop's loop must answer to its caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { poll([events], timeout) } catch (error) { if (error.code !== 'EINTR') throw error }
        // ```
        return match poll(&mut watched, Some(&timeout)) {
            Ok(_) | Err(Errno::INTR) => Ok(()),
            Err(error) => Err(io::Error::from(error)),
        };
    }
}

/// What:
/// `fn parse_populated(text: &str) -> io::Result<bool>` reads the `populated` line of `cgroup.events`.
/// Why:
/// Anything but `populated 0` or `populated 1` is an error,
/// never "empty".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePopulated(text: string): boolean
/// ```
pub(super) fn parse_populated(text: &str) -> io::Result<bool> {
    for line in text.lines() {
        match line.trim() {
            "populated 1" => return Ok(true),
            "populated 0" => return Ok(false),
            _ => {}
        }
    }
    return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!("cgroup.events has no populated line: {text:?}"),
    ));
}

/// What:
/// `fn populated_through(events: &fs::File) -> io::Result<bool>` re-reads an open `cgroup.events` from its start.
/// Why:
/// The read also arms the file so that a later `poll` wakes on the next change.
/// A removed group reads as unpopulated (`ENODEV`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function populatedThrough(events: FileHandle): boolean
/// ```
pub(super) fn populated_through(events: &fs::File) -> io::Result<bool> {
    let mut buffer: [u8; 128] = [0; 128];
    let count: usize = match events.read_at(&mut buffer, 0) {
        Ok(found) => found,
        Err(error) if error.raw_os_error() == Some(Errno::NODEV.raw_os_error()) => {
            return Ok(false);
        }
        Err(error) => return Err(error),
    };
    return parse_populated(&String::from_utf8_lossy(&buffer[..count]));
}
