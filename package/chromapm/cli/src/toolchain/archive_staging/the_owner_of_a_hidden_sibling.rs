//! What:
//! Which process made a hidden sibling,
//! as the four facts that no reuse of a number can repeat:
//! the boot,
//! the process namespace,
//! the process id,
//! and the moment that process started.
//! Why:
//! A later install asks whether the installer that left a hidden directory still runs,
//! and a process id alone answers wrongly:
//! the system hands those numbers out again,
//! so a dead installer's number can belong to a program that has nothing to do with this tool,
//! and reading that program as the installer leaves a copy of a finished install on disk for ever.
//! The kernel reports a moment at which a process started,
//! and no second process with the same number carries the same moment within one boot,
//! so the pair is the fact a leftover is judged by.
//! That moment is counted from the start of the boot,
//! so the same number and the same moment can come back after a reboot;
//! the boot's own identifier separates one boot from the next.
//! A process id is an answer only inside the process namespace that gave it out,
//! so the namespace's identifier separates one namespace from the next.
//!
//! The kernel documents both facts for a process without privileges:
//! `/proc/sys/kernel/random/boot_id` holds a UUID generated at boot and unvarying after that
//! (`Documentation/admin-guide/sysctl/kernel.rst`,
//! "random"),
//! and the content of `/proc/<pid>/ns/pid` is the process namespace's inode number,
//! which two processes in one namespace share
//! (`namespaces(7)`,
//! "The /proc/pid/ns/ directory").
//! Reading one's own entries needs no capability,
//! and a process's own record and namespace are the only ones this module reads of itself.
//!
//! The answer has three values,
//! and only one of them allows anything to be removed:
//! the installer still runs,
//! it has ended,
//! or the system did not say.
//! A read that fails for any reason but "no such process" is the third,
//! because an unreadable record is not a dead process,
//! and treating it as one would let this tool delete a running install's own directory.
//! A name from another boot names an installer that certainly ended,
//! because no process survives a reboot.
//! A name from another process namespace names an installer this reader cannot see,
//! so it is never judged and never removed.
//! A name that carries no boot and no namespace was written by an earlier build
//! and is not judged either.
//!
//! When `/proc/<pid>/stat` says "no such file",
//! the kernel's own `pidfd_open` still answers whether the number belongs to any process
//! (`pidfd_open(2)`:
//! `ESRCH` means it does not).
//! A process the reader can see but whose record `/proc` hides
//! (a `hidepid` mount) is therefore not read as ended.
//! Nothing is asked of the process itself:
//! only its `/proc/<pid>/stat` record and the existence of its number are read,
//! never its command line,
//! its environment or a descriptor.
//!
//! The third answer carries the reason it was given,
//! because the line that tells a person which run removes the copy cannot say the same thing about a name no run
//! ever removes and a name a run in another process namespace removes:
//! one sentence covering both promises a removal no run makes
//! (M1 of the second-pass read of `0.2.7-alpha.32`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-owner-of-a-hidden-sibling.ts
//! type Owner = { pid: number; started: number; boot: string | undefined; namespace: number | undefined };
//! type Liveness = 'running' | 'gone' | { unknown: WhyItCannotBeJudged };
//! function here(): Owner;
//! function liveness(owner: Owner): Liveness;
//! ```

/// Imports the owned path type this module answers with.
use std::path::PathBuf;

/// Imports the directory this run reads as this account's process table,
/// and whether a build made for controls named one.
/// Why:
/// A start is one path below that table,
/// so a run whose table is a control's own reads the record the control wrote rather than a number of this machine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aTableAControlNamed, theProcessTable } from '../the-process-table-this-run-reads.ts';
/// ```
use super::super::the_process_table_this_run_reads::{
    a_table_a_control_named,
    the_process_table,
};

/// Imports the Linux call that asks the kernel whether a process number belongs to any process.
/// What:
///     `Pid`,
/// `PidfdFlags` and `pidfd_open` are `rustix`'s Linux process descriptor call.
/// Why:
///     Only Linux's `pidfd_open(2)` answers whether a hidden `/proc` number belongs to a process;
///     macOS has no `/proc` or `pidfd_open`,
/// so its arm answers `Unknown` below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pidfd_open } from 'rustix/process'; // Rust only; TS has no equivalent
/// ```
#[cfg(target_os = "linux")]
use rustix::process::{
    Pid,
    PidfdFlags,
    pidfd_open,
};

/// What this process can say about the process that made a hidden sibling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Liveness {
    /// The same process is still there:
    /// its number is taken and it started at the recorded moment.
    Running,
    /// The number belongs to no process,
    /// so the installer that made the directory has ended.
    Gone,
    /// The system did not answer,
    /// so nothing may be concluded and nothing may be removed.
    Unknown(
        /// Why no conclusion may be drawn:
        /// no place of its own,
        /// another namespace,
        /// or a later boot.
        WhyItCannotBeJudged,
    ),
}

/// What:
/// Why this reader concluded nothing about the process that made a hidden sibling.
/// Why:
/// The answers differ in which run removes what the name holds:
/// no run ever does for a name that carries no place of its own,
/// a run in another process namespace does for that namespace's name,
/// and a run after a reboot does for a name this boot cannot place.
/// A person told the same sentence for all of them is promised a removal no run makes,
/// and the sentence they need names the run that does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyItCannotBeJudged =
///   | 'this-run-cannot-place-itself'
///   | 'the-name-carries-no-boot-or-namespace'
///   | 'the-name-carries-no-start-time'
///   | 'the-name-is-of-another-process-namespace'
///   | 'the-record-cannot-be-read';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WhyItCannotBeJudged {
    /// This reader cannot read its own boot or its own process namespace,
    /// so it places no name at all,
    /// and a reader that can read both places one.
    ThisRunCannotPlaceItself,
    /// The name carries no boot and no process namespace,
    /// which is the shape a run writes when it cannot read its own,
    /// so no run places the run that wrote it,
    /// not even after a reboot.
    TheNameCarriesNoBootOrNamespace,
    /// The name carries this boot and this process namespace but no start time,
    /// so nothing says which startup of the number wrote it,
    /// and a run after a reboot judges it by the boot alone.
    TheNameCarriesNoStartTime,
    /// The name carries this boot and another process namespace,
    /// so a run in that namespace judges it and this one cannot.
    TheNameIsOfAnotherProcessNamespace,
    /// The process's record could not be read,
    /// so this reader cannot tell an installer that ended from one the system hides,
    /// and a reader whose read answers judges it.
    TheRecordCannotBeRead,
}

/// What:
/// The process that made a hidden sibling.
/// Why:
/// A hidden sibling's name holds these facts,
/// so the record of who made it travels with the directory itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Owner = { pid: number; started: number; boot: string | undefined; namespace: number | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Owner {
    /// The process id the system gave it,
    /// inside the namespace this name records.
    pub(crate) pid: u32,
    /// The moment it started,
    /// in clock ticks since boot,
    /// or `0` where the system reports no such moment.
    pub(crate) started: u64,
    /// The boot's identifier,
    /// or nothing for a name an earlier build wrote.
    pub(crate) boot: Option<String>,
    /// The process namespace's inode number,
    /// or nothing for a name an earlier build wrote.
    pub(crate) namespace: Option<u64>,
}

/// What:
/// The path the table this run reads reports one process's own record at,
/// from the process id alone.
/// Why:
/// The record outlives nothing:
/// it is the table's answer for the number as it is now,
/// which is why the moment it holds is the fact this module judges by,
/// and the table is `/proc` unless a control of the built program named one for its run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statPath = (pid: number) => `${theProcessTable()}/${pid}/stat`;
/// ```
fn stat_path(pid: u32) -> PathBuf {
    return the_process_table().join(pid.to_string()).join("stat");
}

/// What:
/// The two kernel facts that place this reader:
/// the boot and the process namespace.
/// Why:
/// Both are read once per question,
/// so the boot and the namespace a name is compared against cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reader = { boot: string | undefined; namespace: number | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct Reader {
    /// The boot's identifier,
    /// or nothing when it cannot be read.
    boot: Option<String>,
    /// The process namespace's inode number,
    /// or nothing when it cannot be read.
    namespace: Option<u64>,
}

/// What:
/// Whether the kernel says a process number belongs to any process.
/// Why:
/// `ESRCH` is the kernel saying the number is free;
/// every other answer is either "it is there" or "I could not say".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Existence = 'there' | 'free' | 'unknown';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
// What: on a host without `pidfd_open`, the unknown answer is the only one the reader returns.
// Why: `There` and `Free` are still matched on Linux and describe the kernel's possible answers.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
enum Existence {
    /// The number belongs to a process.
    There,
    /// The number belongs to no process.
    Free,
    /// The kernel did not answer.
    Unknown,
}

/// What:
/// What the read of a process's record answered.
/// Why:
/// "No such process" and "the record could not be read" are different answers,
/// and only the first says the installer ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartTime = { at: bigint } | 'gone' | 'unreadable';
/// ```
/// It is readable by the rest of `toolchain` because the cleanup of a version directory judges a process it cannot
/// describe by that process's start,
/// which is this same record
/// (`prune_cargo/what_the_running_processes_hold.rs`).
pub(in crate::toolchain) enum StartTime {
    /// The record says when the process started.
    At {
        /// The moment the record names,
        /// in clock ticks since boot.
        moment: u64,
    },
    /// The number belongs to no process.
    Gone,
    /// The record could not be read or could not be understood.
    Unreadable,
}

/// What:
/// The moment one `/proc/<pid>/stat` record reports as the process's start,
/// in clock ticks since boot,
/// or nothing when the bytes are not that record.
/// Why:
/// The second field is the program's name in brackets,
/// which may hold spaces,
/// brackets and bytes that are not text,
/// so the record is read as bytes and every field is counted from after the last closing bracket.
/// A record cut short is no record at all,
/// and answering a moment from one would judge a running installer by a made-up number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function momentIn(record: Buffer): bigint | undefined;
/// ```
pub(in crate::toolchain) fn moment_in(record: &[u8]) -> Option<u64> {
    let closing: usize = record.iter().rposition(|byte| return *byte == b')')?;
    let tail: &[u8] = record.get(closing + 1..)?;
    // The record's third field is the state, so the twenty-second is the nineteenth after the name.
    let field: &[u8] = tail
        .split(|byte| return byte.is_ascii_whitespace())
        .filter(|part| return !part.is_empty())
        .nth(19)?;
    return std::str::from_utf8(field).ok()?.parse().ok();
}

/// What:
/// Whether `text` is a boot identifier in the UUID form the kernel writes.
/// Why:
/// The boot field of a name is compared as text with the kernel's own answer,
/// so a name whose field is not that form is not one this scheme wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBootId(text: string): boolean;
/// ```
pub(crate) fn is_boot_id(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        let separator: bool = matches!(index, 8 | 13 | 18 | 23);
        if separator {
            if *byte != b'-' {
                return false;
            }
            continue;
        }
        if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    return true;
}

/// What:
/// The kernel's answer for this boot's identifier.
/// Why:
/// A name whose boot is another one names a process that no reboot could keep alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisBootId(): string | undefined;
/// ```
fn this_boot_id() -> Option<String> {
    #[cfg(test)]
    if let Some(forced) = read_the_forcing_view(|view| return view.boot.clone()) {
        return forced;
    }
    let text: String = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    let trimmed: &str = text.trim();
    if !is_boot_id(trimmed) {
        return None;
    }
    return Some(trimmed.to_string());
}

/// What:
/// The kernel's answer for this process namespace's inode number.
/// Why:
/// A process id means one thing inside the namespace that gave it out,
/// so a name from another namespace cannot be judged by this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisNamespace(): bigint | undefined;
/// ```
fn this_namespace() -> Option<u64> {
    #[cfg(test)]
    if let Some(forced) = read_the_forcing_view(|view| return view.namespace) {
        return forced;
    }
    let target: PathBuf = std::fs::read_link("/proc/self/ns/pid").ok()?;
    let text: &str = target.to_str()?;
    let inside: &str = text.strip_prefix("pid:[")?.strip_suffix(']')?;
    return inside.parse().ok();
}

/// What:
/// Both kernel facts that place this reader,
/// read once.
/// Why:
/// A question compares a name against one boot and one namespace,
/// never two reads that could fall on either side of a change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisReader(): Reader;
/// ```
fn this_reader() -> Reader {
    return Reader {
        boot: this_boot_id(),
        namespace: this_namespace(),
    };
}

/// What:
/// Whether the kernel says the process number belongs to any process,
/// asked without `/proc`.
/// Why:
/// `pidfd_open` answers for a number that `hidepid` hides from `/proc`,
/// so a hidden live installer is not read as ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function existenceOf(pid: number): Existence;
/// ```
#[cfg(target_os = "linux")]
fn existence_of(pid: u32) -> Existence {
    let Ok(number) = i32::try_from(pid) else {
        return Existence::Unknown;
    };
    let Some(process) = Pid::from_raw(number) else {
        return Existence::Unknown;
    };
    return match pidfd_open(process, PidfdFlags::empty()) {
        // What: the number belongs to a process; the descriptor says so and is closed at once.
        // Why: the caller only needs the answer, not a handle to the process.
        Ok(_) => Existence::There,
        // What: the kernel's `ESRCH` is "no process has this number".
        // Why: that is the one answer that lets a directory be removed.
        Err(rustix::io::Errno::SRCH) => Existence::Free,
        // What: an old kernel without the call cannot answer whether a hidden number is held.
        // Why: without that answer a hidden live process and a free number look alike, so nothing may be concluded.
        Err(rustix::io::Errno::NOSYS) => Existence::Unknown,
        // What: any other failure is the kernel not saying.
        // Why: nothing may be concluded, so nothing is removed.
        Err(_) => Existence::Unknown,
    };
}

/// On a host without `pidfd_open`,
/// the existence of a process number is not judged.
/// What:
///     Returns `Unknown`,
/// which keeps every copy the caller might otherwise remove.
/// Why:
///     macOS has no `/proc` or `pidfd_open` here,
/// and a record it cannot read is not evidence of an earlier process ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function existenceOf(pid: number): Existence { return 'unknown'; }
/// ```
#[cfg(not(target_os = "linux"))]
fn existence_of(_pid: u32) -> Existence {
    return Existence::Unknown;
}

/// What:
/// The bytes of one process's `/proc/<pid>/stat` record,
/// or the answer the read gave.
/// Why:
/// The record is the one thing read of another process,
/// so one place names the path it comes from,
/// and one seam can answer as a `/proc` that hides a record does without a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordOf(pid: number): Buffer  // throws
/// ```
fn the_record_of(pid: u32) -> std::io::Result<Vec<u8>> {
    #[cfg(test)]
    if a_proc_that_hides_records() {
        // What: the record is one `/proc` does not hold, which is what a `hidepid` mount leaves for a live process's
        //  record, and the caller then asks the kernel whether the number is held.
        // Why: the arm that tells a hidden live process from a free number is the one this seam has to reach, and no
        //  disposable fixture can hide a record on this machine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw Object.assign(new Error('hidden'), { code: 'ENOENT' });
        // ```
        return Err(std::io::Error::from(std::io::ErrorKind::NotFound));
    }
    // What: the record itself, read from the kernel's own path for that number.
    // Why: it is the only evidence of when the process started, which is the fact a leftover is judged by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.readFileSync(statPath(pid));
    // ```
    return std::fs::read(stat_path(pid));
}

/// What:
/// The moment `/proc/<pid>/stat` reports as the process's start,
/// in clock ticks since boot.
/// Why:
/// "No such file" is the system saying the process ended,
/// which is an answer;
/// any other failure is the system saying nothing,
/// which is not.
/// A number whose record `/proc` hides is still a process,
/// which `pidfd_open` can tell apart from a free number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTimeOf(pid: number): bigint | 'gone' | 'unreadable';
/// ```
pub(in crate::toolchain) fn start_time_of(pid: u32) -> StartTime {
    #[cfg(test)]
    if let Some(forced) = read_the_forcing_view(|view| return view.start) {
        return match forced {
            ForcedStart::At {
                moment,
            } => StartTime::At {
                moment,
            },
            ForcedStart::Gone => StartTime::Gone,
            ForcedStart::Unreadable => StartTime::Unreadable,
        };
    }
    let record: Vec<u8> = match the_record_of(pid) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // What: whether this run's table is one a control of the built program named rather than this machine's own.
            // Why: a table a control wrote lists the entries it wants read, so an entry whose record is not there is a
            //  record this run cannot read and not a number of this machine that was freed, and the two answers differ
            //  in what they keep: a freed number holds nothing, and a record nobody wrote keeps every version.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (aTableAControlNamed() !== undefined) return 'unreadable';
            // ```
            if a_table_a_control_named().is_some() {
                return StartTime::Unreadable;
            }
            // What: the record is absent; the kernel's own answer for the number decides whether that means ended.
            // Why: a `hidepid` mount hides a live process's record, and reading that as ended would remove its work.
            return match existence_of(pid) {
                Existence::There => StartTime::Unreadable,
                Existence::Free => StartTime::Gone,
                Existence::Unknown => StartTime::Unreadable,
            };
        }
        Err(_) => return StartTime::Unreadable,
    };
    return match moment_in(&record) {
        Some(moment) => StartTime::At {
            moment,
        },
        None => StartTime::Unreadable,
    };
}

/// What:
/// The moment a process the system reports started at,
/// or nothing when it reports none,
/// for a control that builds the pair of a process it can see.
/// Why:
/// A control has no use for the difference between a number no process holds and a record it cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTimeOfAProcess(pid: number): bigint | undefined;
/// ```
#[cfg(test)]
pub(crate) fn start_time_of_a_process(pid: u32) -> Option<u64> {
    return match start_time_of(pid) {
        StartTime::At {
            moment,
        } => Some(moment),
        StartTime::Gone | StartTime::Unreadable => None,
    };
}

/// What:
/// An answer a control makes the reader give instead of asking the kernel.
/// Why:
/// The environments this module guards against are not reproducible on this host
/// (another boot,
/// another process namespace,
/// a `hidepid` mount),
/// so a control needs a seam of the code's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForcedStart = { at: bigint } | 'gone' | 'unreadable';
/// ```
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ForcedStart {
    /// The record reports this moment.
    At {
        /// The moment,
        /// in clock ticks since boot.
        moment: u64,
    },
    /// The record is absent.
    Gone,
    /// The record could not be read or understood.
    Unreadable,
}

/// What:
/// The kernel facts and the record answer a control forces,
/// field by field.
/// Why:
/// A test can put the reader in another boot or namespace,
/// or hide a record,
/// without changing anything on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReaderView = { boot?: string | undefined; namespace?: bigint | undefined; start?: ForcedStart };
/// ```
#[cfg(test)]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ReaderView {
    /// When present,
    /// the boot answer the reader gives,
    /// including "no answer" as an inner `None`.
    pub(crate) boot: Option<Option<String>>,
    /// When present,
    /// the namespace answer the reader gives,
    /// including "no answer" as an inner `None`.
    pub(crate) namespace: Option<Option<u64>>,
    /// When present,
    /// the answer for every process record.
    pub(crate) start: Option<ForcedStart>,
}

// What:
// The one forcing view a test thread holds.
// Why:
// Tests in one binary may run at the same time,
// so each thread gets its own answer and no test changes another's.
//
// In TS you'd write (pseudocode):
// ```ts
// const readerView: ReaderView = {};
// ```
#[cfg(test)]
thread_local! {
    // The forcing view of the thread reading now.
    static THE_FORCING_VIEW: std::cell::RefCell<ReaderView> =
        const { std::cell::RefCell::new(ReaderView { boot: None, namespace: None, start: None }) };
}

/// What:
/// Reads one field of the forcing view,
/// or nothing when no view is armed.
/// Why:
/// Every kernel read goes through this,
/// so a control's answer reaches exactly the question it was made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheForcingView<T>(pick: (view: ReaderView) => T | undefined): T | undefined;
/// ```
#[cfg(test)]
fn read_the_forcing_view<T>(pick: impl FnOnce(&ReaderView) -> Option<T>) -> Option<T> {
    return THE_FORCING_VIEW.with(|view| return pick(&view.borrow()));
}

/// What:
/// Puts this test thread under a forcing view until the guard drops.
/// Why:
/// A test that changes the boot,
/// namespace or record answer must put the reader back even when an assertion fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAs(view: ReaderView): { [Symbol.dispose](): void };
/// ```
#[cfg(test)]
pub(crate) struct ReaderViewGuard;

// What:
// Whether this test thread reads every process record as one `/proc` hides it.
// Why:
// A `hidepid` mount is a state this module guards against and no disposable fixture can make it,
// so a control asks for the answer of such a mount through a seam of the code's own.
//
// In TS you'd write (pseudocode):
// ```ts
// let theRecordIsHidden = false;
// ```
#[cfg(test)]
thread_local! {
    // The hidden-record answer of the thread reading now.
    static THE_RECORD_IS_HIDDEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What:
/// Whether this test thread reads every process record as one `/proc` hides it.
/// Why:
/// The record path is the one place a hidden record is read from,
/// so one question decides it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProcThatHidesRecords(): boolean { return theRecordIsHidden; }
/// ```
#[cfg(test)]
fn a_proc_that_hides_records() -> bool {
    return THE_RECORD_IS_HIDDEN.with(|hidden| return hidden.get());
}

/// What:
/// Puts this test thread under a `/proc` that hides every process's record until the guard drops.
/// Why:
/// A control reaches the arm that asks the kernel whether a number is held only when the record is absent,
/// and the guard takes the answer away when the control leaves,
/// however it left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAsAProcThatHidesRecords(): { [Symbol.dispose](): void };
/// ```
#[cfg(test)]
pub(crate) struct HiddenRecordGuard;

/// Clears the hidden-record answer when the guard leaves.
#[cfg(test)]
impl Drop for HiddenRecordGuard {
    /// Puts the thread's real `/proc` back.
    fn drop(&mut self) {
        THE_RECORD_IS_HIDDEN.with(|hidden| {
            hidden.set(false);
        });
    }
}

/// What:
/// Arms the hidden-record answer for this test thread.
/// Why:
/// The control describes a record `/proc` does not hold,
/// which is what a `hidepid` mount leaves,
/// and the guard takes the description away when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAsAProcThatHidesRecords(): HiddenRecordGuard { theRecordIsHidden = true; return new HiddenRecordGuard(); }
/// ```
#[cfg(test)]
pub(crate) fn read_as_a_proc_that_hides_records() -> HiddenRecordGuard {
    THE_RECORD_IS_HIDDEN.with(|hidden| {
        hidden.set(true);
    });
    return HiddenRecordGuard;
}

/// Clears the forcing view when the guard leaves.
#[cfg(test)]
impl Drop for ReaderViewGuard {
    /// Clears the forcing view this thread holds.
    fn drop(&mut self) {
        THE_FORCING_VIEW.with(|view| {
            *view.borrow_mut() = ReaderView {
                boot: None,
                namespace: None,
                start: None,
            };
        });
    }
}

/// What:
/// Arms the forcing view for this test thread.
/// Why:
/// The control describes what the reader sees,
/// and the guard takes the description away when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAs(view: ReaderView): ReaderViewGuard;
/// ```
#[cfg(test)]
pub(crate) fn read_as(view: ReaderView) -> ReaderViewGuard {
    THE_FORCING_VIEW.with(|held| {
        *held.borrow_mut() = view;
    });
    return ReaderViewGuard;
}

/// The methods of `Owner`.
impl Owner {
    /// What:
    /// The owner of what this process is making now.
    /// Why:
    /// Every hidden sibling this process writes carries these facts,
    /// so a later install can tell whether that process is still there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function here(): Owner { return { pid: process.pid, started: startTimeOf(process.pid) ?? 0, boot: thisBootId(), namespace: thisNamespace() }; }
    /// ```
    pub(crate) fn here() -> Owner {
        let pid: u32 = std::process::id();
        let reader: Reader = this_reader();
        let started: u64 = match start_time_of(pid) {
            StartTime::At {
                moment,
            } => moment,
            StartTime::Gone | StartTime::Unreadable => 0,
        };
        return Owner {
            pid,
            started,
            boot: reader.boot,
            namespace: reader.namespace,
        };
    }

    /// What:
    /// What this process can say about the process that made a hidden sibling.
    /// Why:
    /// Only a process the system reports as ended may lose its directory:
    /// a number now held by another program carries a different start and is that program,
    /// while a record that could not be read says nothing at all.
    /// A name from another boot is an installer that reboot certainly ended.
    /// A name that carries no start time cannot be judged,
    /// because a record this reader cannot read says nothing about the process it belongs to.
    /// A name from another namespace,
    /// or one an earlier build wrote without these facts,
    /// is never judged.
    /// The answer carries which of those it was,
    /// because the line about a copy no run removes and the line about one another namespace removes cannot be the
    /// same sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function liveness(owner: Owner): Liveness {
    ///   const reader = thisReader();
    ///   if (owner.boot === undefined || owner.namespace === undefined) return { unknown: 'the-name-carries-no-boot-or-namespace' };
    ///   if (reader.boot === undefined || reader.namespace === undefined) return { unknown: 'this-run-cannot-place-itself' };
    ///   if (owner.boot !== reader.boot) return 'gone';
    ///   if (owner.started === 0) return { unknown: 'the-name-carries-no-start-time' };
    ///   if (owner.namespace !== reader.namespace) return { unknown: 'the-name-is-of-another-process-namespace' };
    ///   const seen = startTimeOf(owner.pid);
    ///   if (seen === 'gone') return 'gone';
    ///   if (seen === 'unreadable') return { unknown: 'the-record-cannot-be-read' };
    ///   return seen === owner.started ? 'running' : 'gone';
    /// }
    /// ```
    pub(crate) fn liveness(&self) -> Liveness {
        let (Some(named_boot), Some(named_namespace)) = (&self.boot, self.namespace) else {
            return Liveness::Unknown(WhyItCannotBeJudged::TheNameCarriesNoBootOrNamespace);
        };
        let reader: Reader = this_reader();
        let (Some(this_boot), Some(this_namespace)) = (reader.boot, reader.namespace) else {
            return Liveness::Unknown(WhyItCannotBeJudged::ThisRunCannotPlaceItself);
        };
        // What: the boot this name belongs to, which decides before anything the name says about its own process.
        // Why: no process survives a reboot, so a name of another boot is an installer that certainly ended, whatever
        //  its start time field holds; the zero a run writes when it cannot read its own record cannot keep it for ever.
        if *named_boot != this_boot {
            return Liveness::Gone;
        }
        // What: a name of this boot that carries no start time.
        // Why: the record this reader gets is no evidence about which startup wrote the name, so nothing may be
        //  concluded; a record it can read would be compared with a moment no run ever reported.
        if self.started == 0 {
            return Liveness::Unknown(WhyItCannotBeJudged::TheNameCarriesNoStartTime);
        }
        if named_namespace != this_namespace {
            return Liveness::Unknown(WhyItCannotBeJudged::TheNameIsOfAnotherProcessNamespace);
        }
        return match start_time_of(self.pid) {
            StartTime::At {
                moment,
            } if moment == self.started => Liveness::Running,
            StartTime::At {
                moment: _,
            } => Liveness::Gone,
            StartTime::Gone => Liveness::Gone,
            StartTime::Unreadable => Liveness::Unknown(WhyItCannotBeJudged::TheRecordCannotBeRead),
        };
    }

    /// What:
    /// Whether this name carries the identifier of the boot that is running now.
    /// Why:
    /// A name of this boot may belong to an installer that runs now and that this reader cannot see
    /// (another process namespace,
    /// a hidden record),
    /// so a copy another install may have to replace waits for it;
    /// a name with no boot at all was written by an earlier build whose shape carries no such fact,
    /// and nothing ever removes such a name,
    /// so waiting for it would keep that copy aside for ever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function carriesThisBootsIdentifier(owner: Owner): boolean {
    ///   const here = thisReader().boot;
    ///   return owner.boot !== undefined && here !== undefined && owner.boot === here;
    /// }
    /// ```
    pub(crate) fn carries_this_boots_identifier(&self) -> bool {
        let reader: Reader = this_reader();
        return match (self.boot.as_deref(), reader.boot.as_deref()) {
            (Some(named), Some(here)) => named == here,
            (Some(_), None) | (None, Some(_)) | (None, None) => false,
        };
    }
}
