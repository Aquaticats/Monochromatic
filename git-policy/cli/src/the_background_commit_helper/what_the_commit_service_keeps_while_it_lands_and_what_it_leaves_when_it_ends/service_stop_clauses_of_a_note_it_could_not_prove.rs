//! What:
//!  The clauses a `service stop` prints for a note it could not act on,
//!  and the one choice the ending's own cause makes.
//! Why:
//!  Every one of them is a sentence a person acts on,
//!  and the fourth pass found one clause printed for four different states
//!  (`doc/second-pass-read-of-0.6.1-alpha.63-of-2026-12-06-the-removal-and-what-ends-processes.md`'s finding L8,
//!  and the round that held `f18f994941` on 2026-12-06):
//!  the ending's step is the only place that can tell a note of another boot from one of this boot whose start time,
//!  handle or signal refused it,
//!  so it carries the cause and the sentence reads it.
//!  They live beside `management_service_stop.rs` rather than in it,
//!  because that file is at the line bound the repository linter enforces (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const NO_NOTE = '...';
//! export const NOT_PROVEN_AT_THE_BOOT = '...';
//! export const theClauseOf = (cause) => ...;
//! ```

/// Which cause an ending that proved nothing carries.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_ended_through_a_pinned_handle::CauseOfAnUnprovenNote;

/// What:
///  The clause a stop's failure uses when the note it read names a process that is not there any more.
/// Why:
///  A person acts on which of the four states they are in:
///  this one needs nothing of them,
///  a note this release cannot prove is one to look at,
///  a note of another boot is what a reboot left,
///  and an address with no note at all is one this command cannot end.
///  This clause is used only where a note was read,
///  so it never says a note names no process on an address that holds no note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_LIVING_PROCESS = 'names no process that is still running';
/// ```
pub(crate) const NO_LIVING_PROCESS: &str = "names no process that is still running";

/// What:
///  The clause for an address this command found no note beside,
///  or a note whose text it could not read as one this program writes.
/// Why:
///  A service at an abstract name writes no note,
///  because an abstract name has no folder a note can sit in
///  (`service_server_pid_note_of_an_instance.rs`),
///  and a file of another shape is no note either.
///  Saying that such a note "names no process that is still running" would name a note the person cannot find,
///  so the cause names what stands instead:
///  no note,
///  and the reason a service can leave none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NOTE = 'is not there or holds no note this command can read, so nothing names the process that serves that address: a service at an abstract name writes no note at all';
/// ```
pub(crate) const NO_NOTE: &str = "is not there or holds no note this command can read, so nothing names the process that serves that address: a service at an abstract name writes no note at all";

/// What:
///  The clause for a note whose boot this host cannot match:
///  a note an earlier release wrote,
///  and one a host that cannot read its own boot identity wrote.
/// Why:
///  Every such note was true of the old words in all four states,
///  because the general claim ("this command could not prove the note's process") holds wherever the ending proved
///  nothing.
///  What the sentence may not do is name this cause for the states the ending met after the boot was proved this
///  host's:
///  a start time the note does not spell,
///  and a descriptor or a signal the kernel refused.
///  So the cause travels with the answer,
///  and each clause names the one it was given
///  (the round that held `f18f994941`,
///  2026-12-06).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_BOOT = 'is a note whose process this command could not prove, because it carries no boot identity this host can match: what a note an earlier release wrote, and what a note of a host whose own boot identity cannot be read, look like';
/// ```
const NOT_PROVEN_AT_THE_BOOT: &str = "is a note whose process this command could not prove, because it carries no boot identity this host can match: what a note an earlier release wrote, and what a note of a host whose own boot identity cannot be read, look like";

/// What:
///  The clause for a note of this boot whose identity holds no start time the kernel wrote.
/// Why:
///  The boot part was proved this host's,
///  and the number the note names no longer spells the process's birth,
///  so there is no member to prove and nothing to signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_START_TIME = 'is a note of this boot whose process this command could not prove, because the start time its identity holds is not the number the kernel writes';
/// ```
const NOT_PROVEN_AT_THE_START_TIME: &str = "is a note of this boot whose process this command could not prove, because the start time its identity holds is not the number the kernel writes";

/// What:
///  The clause for a note of this boot whose process no descriptor could hold:
///  a handle the kernel refused,
///  or a record it would not show.
/// Why:
///  The boot part was proved this host's,
///  so the note names a process of this boot,
///  and what refused the ending is the kernel's own answer about holding it:
///  a descriptor a limit refused,
///  which a real gate test met
///  (`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_HANDLE = 'is a note of this boot whose process this command could not prove, because the kernel refused a handle for it, or the record of it could not be read';
/// ```
const NOT_PROVEN_AT_THE_HANDLE: &str = "is a note of this boot whose process this command could not prove, because the kernel refused a handle for it, or the record of it could not be read";

/// What:
///  The clause for a note of this boot whose signal the kernel refused.
/// Why:
///  The descriptor held the process,
///  and the kernel answered for the signal itself,
///  so nothing was sent and nothing is known about the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_SIGNAL = 'is a note of this boot whose process this command could not prove, because the kernel refused the signal sent through the handle for it';
/// ```
const NOT_PROVEN_AT_THE_SIGNAL: &str = "is a note of this boot whose process this command could not prove, because the kernel refused the signal sent through the handle for it";

/// What:
///  The clause for a platform that gives no descriptor to tie a signal to a process.
/// Why:
///  No build the release ships on Linux reaches it,
///  and a platform without the descriptor still owes a person the cause it met rather than a boot it proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_PLATFORM = 'is a note this command could not prove, because this platform gives no handle to a process';
/// ```
#[cfg(not(target_os = "linux"))]
const NOT_PROVEN_AT_THE_PLATFORM: &str =
    "is a note this command could not prove, because this platform gives no handle to a process";

/// What:
///  The clause for the note this command found but did not start,
///  which is not this command's to end.
/// Why:
///  A service another command started is left alone,
///  and a clause that named a missing boot or a refused handle would name a cause that is not this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_OURS = 'names a process this command did not start, so it is left alone and nothing was sent to it';
/// ```
pub(crate) const NOT_OURS: &str =
    "names a process this command did not start, so it is left alone and nothing was sent to it";

/// What:
///  The clause one ending's own cause prints,
///  in the words a person reads.
/// Why:
///  The ending's step is the only place that can tell the four causes apart,
///  and the sentence's clause is chosen here rather than guessed from the note:
///  a note that carries no boot identity this host can match is one cause,
///  and a note of this boot whose start time,
///  handle or signal refused the ending is each another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theClauseOf = (cause) => ({ 'the-boot-is-not-this-hosts': NOT_PROVEN_AT_THE_BOOT, 'the-note-spells-no-start-time': NOT_PROVEN_AT_THE_START_TIME, 'the-process-could-not-be-held': NOT_PROVEN_AT_THE_HANDLE, 'the-kernel-refused-the-signal': NOT_PROVEN_AT_THE_SIGNAL })[cause];
/// ```
pub(crate) fn the_clause_of(cause: CauseOfAnUnprovenNote) -> &'static str {
    // `match` reads the one cause this ending carried, and each arm answers the clause that names it.
    return match cause {
        CauseOfAnUnprovenNote::BootIsNotThisHosts => NOT_PROVEN_AT_THE_BOOT,
        CauseOfAnUnprovenNote::NoteSpellsNoStartTime => NOT_PROVEN_AT_THE_START_TIME,
        CauseOfAnUnprovenNote::ProcessCouldNotBeHeld => NOT_PROVEN_AT_THE_HANDLE,
        CauseOfAnUnprovenNote::KernelRefusedTheSignal => NOT_PROVEN_AT_THE_SIGNAL,
        #[cfg(not(target_os = "linux"))]
        CauseOfAnUnprovenNote::PlatformGivesNoHandle => NOT_PROVEN_AT_THE_PLATFORM,
    };
}

/// What:
///  The clause for a note that names a boot this machine is not in.
/// Why:
///  A process number and a start tick of an ended boot mean nothing here,
///  so the person is told which fact refused the ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_BOOT = 'names another boot';
/// ```
pub(crate) const ANOTHER_BOOT: &str = "names another boot";
