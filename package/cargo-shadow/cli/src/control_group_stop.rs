//! What:
//! Stops the delegated control group of one run and waits for the kernel to say it is empty,
//! and reads the `populated` line and the `pids.peak` count of any group.
//! Why:
//! The stop is the one proof the contract needs,
//! that every writer a command started has stopped,
//! so it is read on its own:
//! `cgroup.kill` first,
//! then `SIGKILL` through a pidfd for each listed process,
//! then `populated 0` or a verified absence,
//! all inside the caller's bound,
//! and then,
//! only when the wait was spent,
//! a listing of every member that was left,
//! inside the listing's own bound.
//! `control_group.rs` keeps the type and the launcher that start a run in the group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // control-group-stop.ts
//! ControlGroup.prototype.stop = (boundMs: number): boolean
//! export function populatedAt(directory: string): boolean
//! export function pidsPeakAt(directory: string): number
//! ```

/// What:
/// `use std::fs;` imports the file system calls.
/// Why:
/// `write_text` opens a control file,
/// and the reads here open `cgroup.events` and read a directory's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::io::{self, Write};` imports the input/output error type and the write trait.
/// Why:
/// The stop answers an `io::Result`,
/// and a control file's command is written with `write_all`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Write } from 'std/io';
/// ```
use std::io::{
    self,
    Write,
};
/// What:
/// `use std::os::fd::OwnedFd;` imports the owning wrapper of an open file descriptor.
/// Why:
/// A pidfd opened for every listed process must be closed when it goes out of scope,
/// and `OwnedFd` is what closes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no equivalent: a number is a descriptor and nothing closes it for you.
/// ```
use std::os::fd::OwnedFd;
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
/// `use std::path::Path;` imports the borrowed view of a path (its sibling `PathBuf` owns one).
/// Why:
/// A group's directory is lent to the reads here and never stored;
/// the walk that keeps owned paths lives in `control_group_stop_listing.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path } from 'std/path';
/// ```
use std::path::Path;
/// What:
/// `use std::time::{Duration, Instant};` imports a length of time and a point on the monotonic clock.
/// Why:
/// The stop's bound is a `Duration` and its deadline is an `Instant`,
/// so a slow host cannot stretch the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and a millisecond count do the same job.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The wait on `cgroup.events` is no longer imported here:
/// it moved to `control_group_stop_reading.rs` with the rest of what the stop reads from the world,
/// so a control can hand in a wait that spends no real time.
/// Why:
/// The stop's loop asks the interface and never the system call,
/// which is what lets one test drive it without sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the wait is a method of the reading the stop was handed
/// ```
/// What:
/// `use rustix::io::Errno;` imports the error code of a removed group.
/// Why:
/// A removed group reads as unpopulated (`ENODEV`),
/// which is what `populated_through` answers for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Errno } from 'rustix/io';
/// ```
use rustix::io::Errno;
/// What:
/// `use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};` imports the pidfd route to signalling one process.
/// Why:
/// A process id read from a list can be reused,
/// so the signal is sent through a descriptor that cannot name another process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pidfdOpen, pidfdSendSignal, Pid, PidfdFlags, Signal } from 'rustix/process';
/// ```
use rustix::process::{
    Pid,
    PidfdFlags,
    Signal,
    pidfd_open,
    pidfd_send_signal,
};

/// What:
/// `mod listing;` declares the listing a stop makes when its bound passed:
/// the members of the scope's own group and of every group below it.
/// Why:
/// The walk and its two reads are a subject of their own,
/// and a file that held both the stop and the walk would pass the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the listing of the members, beside the stop
/// ```
#[path = "control_group_stop_listing.rs"]
pub(crate) mod listing;
/// What:
/// `mod report;` declares what a stop reports:
/// how long it waited,
/// whether the kernel still reported the scope populated,
/// and the members it listed with the state of their threads.
/// Why:
/// The report is built from the stop's own reading and handed to the refusal of the command,
/// so it lives beside the stop;
/// `#[path]` keeps its file beside this one and named for what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StopReport, standingOf } from './control_group_stop_report.ts';
/// ```
#[path = "control_group_stop_report.rs"]
pub(crate) mod report;

/// What:
/// `mod kill_file_error_tests;` declares the controls of what a stop says when its `cgroup.kill` write answers an error.
/// Why:
/// That line was read on a real build while nothing was signalled,
/// and the states it must be kept for and dropped for are a subject of their own;
/// `#[path]` keeps its file beside this one and named for what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a sidecar test file next to the module it tests
/// ```
#[cfg(test)]
#[path = "control_group_stop_kill_file_error_tests.rs"]
mod kill_file_error_tests;
/// What:
/// `#[cfg(test)] mod leftover_tests;` declares the controls of the leftovers a stop of a scope can report.
/// Why:
/// Each of them reaches the decision `refusal_of_scope` makes,
/// which the controls of the words beside it do not,
/// and `#[path]` keeps its file beside this one and named for what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a sidecar test file next to the module it tests
/// ```
#[cfg(test)]
#[path = "control_group_stop_leftover_tests.rs"]
mod leftover_tests;
/// What:
/// `#[cfg(test)] mod measure_tests;` declares the measurement behind `LISTING_BOUND`.
/// Why:
/// The figures beside the constant are its only justification,
/// so the control that takes them lives beside it,
/// ignored by default because it starts a scope of thousands of threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a sidecar measurement next to the constant it sizes
/// ```
#[cfg(test)]
#[path = "control_group_stop_listing_measure_tests.rs"]
mod measure_tests;
/// What:
/// `mod report_tests;` declares the controls of what a stop reports (issue 6528).
/// Why:
/// A unit test belongs in a sidecar file,
/// and declaring it here keeps the crate root's list of modules out of the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a sidecar test file next to the module it tests
/// ```
#[cfg(test)]
#[path = "control_group_stop_report_tests.rs"]
mod report_tests;

/// What:
/// `use self::report::{Listing, StopReport};` imports what a stop reports and the listing it found.
/// Why:
/// The stop answers a report,
/// and the report must be able to say whether a member it waited for had exited or was alive;
/// the listing itself is made in `control_group_stop_listing.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Listing, StopReport } from './control_group_stop_report.ts';
/// ```
use self::report::{
    Listing,
    StopReport,
};
/// What:
/// `mod reading;` declares the clock,
/// the member reading and the wait a stop is handed,
/// so that a control states them instead of waiting out a ceiling.
/// Why:
/// Those three are the stop's whole contact with the world outside this process,
/// and `#[path]` keeps their file beside this one and named for what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KernelReading, StopReading } from './control_group_stop_reading.ts';
/// ```
#[path = "control_group_stop_reading.rs"]
pub(crate) mod reading;
/// What:
/// `mod stall;` declares the question the stop asks past its bound and the line it says while it keeps waiting.
/// Why:
/// The decision and its words are a subject of their own,
/// and `#[path]` keeps its file beside this one and named for what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { membersTheKernelAloneCanRelease, theWaitGoesOn } from './control_group_stop_stall.ts';
/// ```
#[path = "control_group_stop_stall.rs"]
pub(crate) mod stall;
/// What:
/// `use self::reading::{KernelReading, StopReading};` imports the interface a stop reads the world through and its ordinary
/// answer.
/// Why:
/// `stop` hands the ordinary answer to `stop_reading`,
/// and a control hands its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KernelReading, StopReading } from './control_group_stop_reading.ts';
/// ```
use self::reading::{
    KernelReading,
    StopReading,
};
/// What:
/// `use self::stall::{members_the_kernel_alone_can_release, the_wait_goes_on};` imports the question the stop asks past its
/// bound and the line it says while it goes on waiting.
/// Why:
/// Both are used inside the stop's own loop,
/// and both answer whether the wait may go on and what a person is told about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { membersTheKernelAloneCanRelease, theWaitGoesOn } from './control_group_stop_stall.ts';
/// ```
use self::stall::{
    members_the_kernel_alone_can_release,
    the_wait_goes_on,
};
/// What:
/// `use crate::constants::WARNING_LEAD;` imports the text every warning this crate prints begins with.
/// Why:
/// The line printed when `cgroup.kill` cannot be written begins with the one lead,
/// so the words are read here and not typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WARNING_LEAD } from 'crate/constants';
/// ```
use crate::constants::WARNING_LEAD;
/// What:
/// `use crate::control_group::ControlGroup;` imports the scope this stop acts on.
/// Why:
/// `stop`,
/// `signal_members` and `absence_is_verified` are methods of that one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ControlGroup } from 'crate/control_group';
/// ```
use crate::control_group::ControlGroup;
/// What:
/// `use crate::control_group_route_discovery::{STRAGGLER_INTERVAL, View, namespace_id, view_of};` imports how long one wait lasts and how a directory is seen.
/// Why:
/// A wait is at most `STRAGGLER_INTERVAL` long,
/// and the absence of a scope counts only in the `View` (mount and inode) and the `namespace_id` it was planned in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STRAGGLER_INTERVAL, View, namespaceId, viewOf } from 'crate/control_group_route_discovery';
/// ```
use crate::control_group_route_discovery::{
    STRAGGLER_INTERVAL,
    View,
    namespace_id,
    view_of,
};

/// How long reading the members of a scope that was left may take.
/// Why:
/// The listing runs after the stop's own bound,
/// so it is the one wait a refusal adds;
/// without a bound of its own a scope with many threads would hold the refusal for as long as the reads take.
/// What it covers,
/// and what it does not:
/// the deadline is looked at between reads,
/// at the top of each group and before each member of it,
/// and never inside one;
/// a single read (`cgroup.procs`,
/// a group's directory,
/// `/proc/<pid>/task`,
/// one thread's `stat`)
/// is a plain blocking call with no bound of its own,
/// and no read of them has been measured to block.
/// What the value rests on (measured 2026-11-27 on this host,
/// the release test build,
/// a delegated scope of its own for each count,
/// one member of `N` sleeping threads,
/// `control_group_stop::measure_tests::the_listing_of_a_scope_with_this_many_threads_takes`,
/// three rounds of one listing each,
/// the middle one quoted):
/// 37.7 µs with no thread beside the program (34.1 µs to 75.0 µs),
/// 11.6 ms with 1000 (9.8 ms to 12.6 ms),
/// 29.4 ms with 3000 (29.3 ms to 34.3 ms).
/// Read linearly from the 3000-thread round,
/// 500 ms covers a scope of about 51000 threads,
/// which is above every thread count this package's own fixtures start (the largest is the 3000 that measurement asks
/// for),
/// and it still bounds what a refusal adds after its own bound.
pub(crate) const LISTING_BOUND: Duration = Duration::from_millis(500);

/// The methods that stop the scope,
/// and the reads they wait on.
impl ControlGroup {
    /// What:
    /// `fn signal_members(&self) -> io::Result<()>` sends `SIGKILL` to every listed process through a pidfd that was checked
    /// against the listing a second time.
    /// Why:
    /// `cgroup.kill` leaves a thread group alive when its leader already exited (measured on Linux 7.2.15),
    /// and a signal to the process ends it.
    /// A process id read from a list can be reused,
    /// so the pidfd is opened first and the process must still be listed after that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signalMembers(): void
    /// ```
    fn signal_members(&self) -> io::Result<()> {
        let mut held: Vec<(i32, OwnedFd)> = Vec::new();
        for pid in self.members()? {
            let Some(found) = Pid::from_raw(pid) else {
                continue;
            };
            // A process that ended between the listing and now is simply not signalled.
            if let Ok(descriptor) = pidfd_open(found, PidfdFlags::empty()) {
                held.push((pid, descriptor));
            }
        }
        let still_listed: Vec<i32> = self.members()?;
        for (pid, descriptor) in &held {
            if still_listed.contains(pid) {
                let _ = pidfd_send_signal(descriptor, Signal::KILL);
            }
        }
        return Ok(());
    }

    /// What:
    /// `pub(crate) fn absence_is_verified(&self) -> io::Result<()>` checks that the absence of the scope can be read as emptiness.
    /// Why:
    /// The manager removes a scope only when it is empty or after stopping its members (probed),
    /// so a scope that is absent from the directory that held it had no member.
    /// That holds only when the directory is seen as it was when the scope was planned (contract assumption c),
    /// and the end of a run reads an absence the same way the stop does.
    /// The unreadable view a test build plants is answered here,
    /// and in the run's last look too
    /// (`control_group_retire.rs`,
    /// `collected_or_unproven`):
    /// the two steps ask one question,
    /// so a control that stages the state a process in another view is in stages it for both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// absenceIsVerified(): void  // throws when the view differs
    /// ```
    pub(crate) fn absence_is_verified(&self) -> io::Result<()> {
        // A test makes a scope's absence unreadable without changing this process's cgroup view, which no run can do.
        #[cfg(test)]
        if crate::failpoints::fires(crate::failpoints::Point::AbsenceUnverifiable) {
            return Err(io::Error::other(
                "injected: the absence of the scope cannot be verified",
            ));
        }
        let namespace: u64 = namespace_id()?;
        if namespace != self.namespace {
            return Err(io::Error::other(
                "this process is in another cgroup namespace than the one the scope was made in",
            ));
        }
        let seen: View = view_of(&self.parent)?;
        if seen != self.parent_view {
            return Err(io::Error::other(format!(
                "{} is seen as {seen} now and was {} when the scope was planned",
                self.parent.display(),
                self.parent_view
            )));
        }
        return Ok(());
    }

    /// What:
    /// `pub(crate) fn stop(&self, bound: Duration) -> io::Result<StopReport>` kills every member and answers a report whose
    /// `empty` is true once the kernel reports the scope unpopulated or its absence is verified,
    /// and whose `empty` is false when `bound` passes first.
    /// Why:
    /// `cgroup.kill` is recursive and asynchronous,
    /// so the answer is the wait for `populated 0`,
    /// which can only be earned.
    /// A member in an uninterruptible wait cannot be killed and that is a report that is not empty;
    /// the report carries how long the wait was and which members were left,
    /// because a bound that passed on a loaded host and one that passed on a member that cannot be killed look the same
    /// without it (issue 6528).
    /// Every other failure is an error,
    /// and the caller reads both as "not quiescent".
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stop(boundMs: number): StopReport
    /// ```
    pub(crate) fn stop(
        &self,
        bound: Duration,
    ) -> io::Result<StopReport> {
        return self.stop_reading(bound, &KernelReading);
    }

    /// What:
    /// `pub(crate) fn stop_reading(&self, bound: Duration, reading: &dyn StopReading) -> io::Result<StopReport>` is the stop
    /// itself,
    /// with the clock and the reader of each member's record handed in.
    /// Why:
    /// A control cannot put a real process into an uninterruptible disk wait and cannot wait the ceiling out,
    /// so it hands in a clock that runs fast and a record that stands for what it is testing;
    /// the production stop hands in the kernel's own clock and its own reading of `/proc`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopReading(boundMs: number, reading: StopReading): StopReport
    /// ```
    pub(crate) fn stop_reading(
        &self,
        bound: Duration,
        reading: &dyn StopReading,
    ) -> io::Result<StopReport> {
        // What:     `let now = (reading.now)()` reads the clock the stop was handed, and every moment below comes from it.
        // Why:      A control's clock runs faster than the wall clock, and the stop's own bounds must be judged against the one
        //           clock it was given, never against two mixed ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const now = (): number => reading.now();
        // ```
        let started: Instant = reading.now();
        #[cfg(test)]
        {
            if crate::failpoints::fires(crate::failpoints::Point::ContainmentStopError) {
                return Err(io::Error::other("injected failure to stop the scope"));
            }
            if crate::failpoints::fires(crate::failpoints::Point::ContainmentStopStuck) {
                return Ok(self.report_now(started, reading));
            }
        }
        let deadline: Instant = started + bound;
        // What:     `let ceiling: Instant = started + STALL_CEILING` is the point at which the stop refuses even while every
        //           member is held, and `next_look` is the moment it next reads the members' records.
        // Why:      The ceiling is counted from the start of the stop, so the whole wait of one call is bounded;
        //           and each look costs a walk of the scope, so they are spaced out rather than made on every pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ceiling = started + STALL_CEILING;
        // let nextLook = deadline;
        // let lastLine: number | undefined;
        // ```
        let ceiling: Instant = started + crate::bounded_run::STALL_CEILING;
        let mut next_look: Instant = deadline;
        let mut last_line: Option<Instant> = None;
        // A test makes a member survive every signal, so the loop below runs to its deadline as it would for a member in an
        // uninterruptible wait (round 16, V6: an unsuccessful shutdown has a deadline).
        #[cfg(test)]
        let survivor: bool =
            crate::failpoints::fires(crate::failpoints::Point::ContainmentSurvivor);
        #[cfg(not(test))]
        let survivor: bool = false;
        // A test makes the kill and every signal miss the members, so a real member is alive when the bound passes: this is what a
        // member in an uninterruptible wait does on a loaded host (issue 6528).
        #[cfg(test)]
        let unkillable: bool =
            crate::failpoints::fires(crate::failpoints::Point::ContainmentUnkillableMember);
        #[cfg(not(test))]
        let unkillable: bool = false;
        // What:     `let mut unwritten: Option<io::Error> = None` is the error the write into `cgroup.kill` answered, kept until
        //           the stop knows whether it has a member to signal one by one.
        // Why:      The fallback sentence says what the stop did, so it is true only of a pass that signals; a group the manager
        //           has already removed, or one that holds nothing, answers that write with an error of its own (`ENODEV` on this
        //           host), and the next read then proves the absence or the emptiness instead. Said at the write, the sentence
        //           would announce a fallback that never happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let unwritten: Error | undefined
        // ```
        let mut unwritten: Option<io::Error> = None;
        if !unkillable {
            match write_text(&self.directory.join("cgroup.kill"), "1") {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    self.absence_is_verified()?;
                    #[cfg(test)]
                    crate::bounded_run::trace(format_args!("scope proved absent"));
                    return Ok(StopReport::absent(elapsed_since(reading, started)));
                }
                // What:     `unwritten = Some(error)` keeps the reason the kill file could not be written, without saying it yet.
                // Why:      The signal pass below is what the reason is about, and it may never run.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // unwritten = error
                // ```
                Err(error) => unwritten = Some(error),
            }
        }
        let events = match fs::File::open(self.directory.join("cgroup.events")) {
            Ok(found) => found,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.absence_is_verified()?;
                #[cfg(test)]
                crate::bounded_run::trace(format_args!("scope proved absent"));
                return Ok(StopReport::absent(elapsed_since(reading, started)));
            }
            Err(error) => return Err(error),
        };
        loop {
            let populated: bool = populated_through(&events)?;
            // What:     `if !populated && !survivor` is the kernel's own proof that nothing is left, and `survivor` is the one
            //           failpoint that overrides it, because that member really outlives every signal and the control is about the
            //           deadline the loop then reaches.
            // Why:      `unkillable` no longer overrides it: that failpoint sends no signal at all, so its member is really alive and
            //           the kernel reports it populated, and if something else ends that member the stop can report the truth.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!populated && !survivor) { return emptyReport }
            // ```
            if !populated && !survivor {
                // The authoritative proof: the kernel reports the scope unpopulated after the kill (a test build traces it, so a
                // test sees that a successful stop went through this check and not through a snapshot of the members).
                #[cfg(test)]
                crate::bounded_run::trace(format_args!("scope proved empty"));
                // The scope was proved unpopulated, so a listing of it would name no member; none is made here.
                return Ok(StopReport::new(
                    elapsed_since(reading, started),
                    true,
                    Some(false),
                    Listing::Read(Vec::new()),
                ));
            }
            if !unkillable {
                // What:     `if let Some(error) = unwritten.take()` says the fallback sentence at the one moment it is true: the
                //           kernel reports a member in the scope and the next act is a signal to it.
                // Why:      A stop that proved the scope gone or empty answers a report before this line, so nothing is said about
                //           a fallback that never ran, and every other write failure keeps its warning here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (unwritten !== undefined) { console.error(theFallbackLine(directory, unwritten)); unwritten = undefined }
                // ```
                if let Some(error) = unwritten.take() {
                    let line: String = the_fallback_line(&self.directory, &error);
                    eprintln!("{line}");
                }
                self.signal_members()?;
            }
            let now: Instant = reading.now();
            // What:     `if now >= next_look || now >= ceiling` looks at the members at the next look, and once more at the moment
            //           the ceiling is reached even when the look was not yet due.
            // Why:      The ceiling can fall between two looks, and a pass that reached it must refuse on a reading taken at that
            //           moment rather than wait for a look that would come after it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (now >= nextLook || now >= ceiling) { ... }
            // ```
            if now >= next_look || now >= ceiling {
                // What:     `let waited: Duration = started.elapsed()` is the time the stop has waited so far, and the listing is
                //           the same walk a refusal has always made, read for two things at once.
                // Why:      The question past the bound is asked of the members the kernel still lists, and their records are
                //           the only thing that can tell a member the kernel is holding from one that will act on the stop.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const waited = started.elapsed();
                // const listing = this.listings(reading);
                // const held = membersTheKernelAloneCanRelease(listing);
                // ```
                let waited: Duration = elapsed_since(reading, started);
                let listing: Listing = self.listings(reading);
                let Some(held) = members_the_kernel_alone_can_release(&listing) else {
                    // A member that can act on the stop, a listing that could not read one, and a scope the kernel does not report
                    // empty are refused on the bound that already passed, exactly as before this wait existed.
                    return Ok(StopReport::new(waited, false, Some(populated), listing));
                };
                if now >= ceiling {
                    // The ceiling passed with every member still held: the scope is not shown empty, and the report names the members
                    // the stop waited for and the state it found them in.
                    return Ok(StopReport::new(waited, false, Some(populated), listing));
                }
                // What:     `if last_line.is_none_or(...)` says the line when no line was said yet or the last one is
                //           `STALL_NOTICE_INTERVAL` old.
                // Why:      The owner's answer asks for a line every few seconds and not for one per look, and a person who is not
                //           reading standard error for a minute still learns, when they look, how long the wait has lasted.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (lastLine === undefined || now - lastLine >= STALL_NOTICE_INTERVAL) {
                //   const line = theWaitGoesOn(this.directory, waited, held);
                //   console.error(line);
                //   lastLine = now;
                // }
                // ```
                if last_line.is_none_or(|said| {
                    return now.duration_since(said) >= crate::bounded_run::STALL_NOTICE_INTERVAL;
                }) {
                    let line: String = the_wait_goes_on(&self.directory, waited, held);
                    // A test build keeps the line in this thread's trace, so a control reads what a person was told.
                    #[cfg(test)]
                    crate::bounded_run::trace_text(format!("notice {line}"));
                    eprintln!("{line}");
                    last_line = Some(now);
                }
                // What:     `next_look = now + STRAGGLER_INTERVAL` spaces the looks of the members by one ordinary wait of this
                //           stop.
                // Why:      A look walks the scope and reads every thread's two records, so it is the one cost of waiting that grows
                //           with the number of members; the kernel's own notification still wakes the loop the moment the scope
                //           empties.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // nextLook = now + STRAGGLER_INTERVAL;
                // ```
                next_look = now + STRAGGLER_INTERVAL;
            }
            // What:     `let mut next: Instant = next_look.min(ceiling)` is the moment this pass waits for, and it is never later
            //           than one straggler interval while the stop is still inside its bound.
            // Why:      The stop's bound and the ceiling are the two moments this loop must not sleep past, and the kernel's own
            //           notification of the scope emptying wakes the wait before either.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let next = Math.min(nextLook, ceiling);
            // if (now < deadline) next = Math.min(next, now + STRAGGLER_INTERVAL);
            // ```
            let mut next: Instant = next_look.min(ceiling);
            if now < deadline {
                next = next.min(now + STRAGGLER_INTERVAL);
            }
            let wait: Duration = next.saturating_duration_since(now);
            // What:     `reading.wait(&events, wait)` passes up to `wait` of the handed clock's time, or less when the scope
            //           changes.
            // Why:      The kernel's own notification wakes the stop the moment the scope empties, and a control's wait spends no
            //           real time at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // reading.wait(events, wait);
            // ```
            reading.wait(&events, wait)?;
        }
    }

    /// What:
    /// `fn report_now(&self, started: Instant) -> StopReport` is the report of a stop that answered without waiting.
    /// Why:
    /// A test makes the stop report that a member could not be stopped (round 16),
    /// and the answer must describe the scope as it really is,
    /// so the refusal that follows carries true facts about what was left.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportNow(started: number, reading: StopReading): StopReport
    /// ```
    #[cfg(test)]
    fn report_now(
        &self,
        started: Instant,
        reading: &dyn StopReading,
    ) -> StopReport {
        // What:     `self.listings(reading)` walks the scope with the clock and the member reading this stop was handed.
        // Why:      A stop that answered at once has no question about a held member to ask, and the walk still reads what is
        //           really in the scope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listing = this.listings(reading);
        // ```
        let listing: Listing = self.listings(reading);
        let waited: Duration = elapsed_since(reading, started);
        return StopReport::new(waited, false, self.population(), listing);
    }

    /// What:
    /// `fn population(&self) -> Option<bool>` is the kernel's `populated` word,
    /// or `None` when the group is gone.
    /// Why:
    /// The sentence must not claim the kernel reported a group that no longer exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// population(): boolean | undefined
    /// ```
    #[cfg(test)]
    fn population(&self) -> Option<bool> {
        return match populated_at(&self.directory) {
            Ok(found) => Some(found),
            Err(_) => None,
        };
    }
}

/// What:
/// `fn the_fallback_line(directory: &Path, error: &io::Error) -> String` is the sentence a stop prints when it signals the
/// members one by one because `cgroup.kill` could not be written.
/// Why:
/// The sentence names the write's own error,
/// so it is built in one place and printed only where a signal is really sent;
/// a control that reads the line a person reads compares it with this one build of it rather than with a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFallbackLine(directory: string, error: Error): string
/// ```
fn the_fallback_line(
    directory: &Path,
    error: &io::Error,
) -> String {
    // What:     `format!("...")` builds the one line, with the scope's directory and the write's error in it.
    // Why:      A person who reads it needs both: which scope, and what the kernel or the file system answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${WARNING_LEAD}cgroup.kill of ${directory} could not be written (${error}); signalling the members one by one`
    // ```
    return format!(
        "{WARNING_LEAD}cgroup.kill of {} could not be written ({error}); signalling the members one by one",
        directory.display()
    );
}

/// What:
/// `fn write_text(path: &Path, text: &str) -> io::Result<()>` writes `text` to a control file in one `write`.
/// Why:
/// The kernel reads a control file's command from a single write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeText(path: string, text: string): void
/// ```
fn write_text(
    path: &Path,
    text: &str,
) -> io::Result<()> {
    // Make only the kill write fail. The stop still has to read cgroup.events
    // or prove the group's absence through the original cgroup view.
    #[cfg(test)]
    if crate::failpoints::fires(crate::failpoints::Point::KillFileNoDevice) {
        return Err(io::Error::from_raw_os_error(Errno::NODEV.raw_os_error()));
    }
    let mut file = fs::OpenOptions::new().write(true).open(path)?;
    return file.write_all(text.as_bytes());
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
fn parse_populated(text: &str) -> io::Result<bool> {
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
fn populated_through(events: &fs::File) -> io::Result<bool> {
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

/// What:
/// `fn populated_at(directory: &Path) -> io::Result<bool>` reads `cgroup.events` of a group directory once.
/// Why:
/// A recovery has no open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function populatedAt(directory: string): boolean
/// ```
pub(crate) fn populated_at(directory: &Path) -> io::Result<bool> {
    return parse_populated(&fs::read_to_string(directory.join("cgroup.events"))?);
}

/// What:
/// `pub(crate) fn pids_peak_at(directory: &Path) -> io::Result<u64>` reads how many processes have ever been counted in a
/// group,
/// from the `pids.peak` file of its pids controller.
/// Why:
/// The manager watches a unit's `cgroup.events` from the moment it realizes the group,
/// and ends the unit on the empty change
/// (`unit_watch_cgroup` at `src/core/cgroup.c:2011` and `scope_notify_cgroup_empty_event` at `src/core/scope.c:566` of
/// systemd 262.2,
/// the version on this host),
/// so a group that has held a process has already told the manager that it emptied.
/// A group that has held none never changed its `populated` line,
/// which is the state issue 6578 leaves behind;
/// and this is the one kernel statement that tells the two apart without starting a program.
/// The kernel documents the file as "the maximum value that the number of processes in the cgroup and its descendants has
/// ever reached"
/// (`Documentation/admin-guide/cgroup-v2.rst`,
/// "pids.peak"),
/// and it read 1 for a scope whose program ran and 0 for a scope the manager attached an already exiting process to
/// (probed 2026-11-27,
/// kernel 7.3.5-2-cachyos).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pidsPeakAt(directory: string): number
/// ```
pub(crate) fn pids_peak_at(directory: &Path) -> io::Result<u64> {
    let text: String = fs::read_to_string(directory.join("pids.peak"))?;
    return text.trim().parse::<u64>().map_err(|error| {
        return io::Error::new(
            io::ErrorKind::InvalidData,
            format!("pids.peak holds {text:?} ({error})"),
        );
    });
}

/// What:
/// `fn elapsed_since(reading: &dyn StopReading, started: Instant) -> Duration` is how much of the handed clock's time has passed
/// since the stop began.
/// Why:
/// The stop's own clock is the one it was given,
/// so the time it reports is measured on the same clock its bound and its ceiling are,
/// and a control's clock can make five seconds pass without waiting five seconds.
/// `saturating_duration_since` answers zero where the clock reads earlier than the start,
/// which a monotonic clock never does,
/// so no subtraction here can panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elapsedSince(reading: StopReading, started: number): number {
///   return Math.max(0, reading.now() - started);
/// }
/// ```
fn elapsed_since(
    reading: &dyn StopReading,
    started: Instant,
) -> Duration {
    return reading.now().saturating_duration_since(started);
}
