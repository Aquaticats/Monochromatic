//! What:
//!  Ending a commit service,
//!  through a handle the kernel ties to the one process the note names,
//!  and only for a service this command started.
//! Why:
//!   Reading a process's birth identity and sending its signal are two operations,
//! and the kernel may give the number to another process between them,
//! so a signal by number after a proof still lands on whatever holds the number when the call runs
//! (the review of `567ae37198`,
//!  finding 4).
//!  A pidfd is made while the number is proven to name the note's process,
//! and the signal travels through that descriptor,
//! which the kernel keeps pointed at that process for good;
//! a number that was reused is a number the descriptor never named.
//!  The second question is whose service this is:
//! a manager's fallback,
//!  having seen no greeting,
//!  used to end whichever service the shared note named,
//! which can be another command's service that binds between the two starts
//! (the review of `567ae37198`,
//!  finding 3).
//!  So a caller that ends a service only because it started one says which process it started,
//! and a service the note names that is not that process is left alone.
//!  A caller whose ending is the person's own command or a removed worktree names no process,
//! and ends the service the note proves,
//!  which is the service of that worktree.
//!  The note also carries the boot it was written in,
//!  and this door proves that boot before it makes any handle:
//!  a note a boot that has ended wrote names a process that cannot be the service,
//!  because a process number and a start tick of the old boot can be a process of this boot's,
//!  and a note with no boot part was written by a release that could not tell the two apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ended = endTheService(dir, instance, { only: leader }); // 'sent' | 'gone' | 'unproven' | 'not-ours'
//! ```

/// What:
///  `split_identity` cuts a note's identity into its birth,
///  its boot,
///  its PID namespace and its machine,
///  and `HolderParts` is what that cut gives.
/// Why:
///  The birth part is the start tick the kernel's record of a process is compared with,
///  and the parts after it are proved by the note's own module before this one makes a handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { splitIdentity, type HolderParts } from './process/holder_identity_parts_and_the_readers_own_facts.js';
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    HolderParts,
    split_identity,
};
/// What:
///  `ServerProcess` is the process a note names (its number and its identity),
///  `path` names an instance's note beside its socket,
///  `read` gives the note's answer or nothing,
///  and `the_boot_a_note_names` says which boot the note's identity was written in.
/// Why:
///   The ending reads one note and proves one process,
///  so it asks the note's own module for both,
///  and the boot that note carries is proved there too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { notePath, readNote, ServerProcess, theBootANoteNames } from './service_server_pid_note_of_an_instance.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::{
    ServerProcess,
    TheBootANoteNames,
    path as pid_note,
    read as read_note,
    the_boot_a_note_names,
};
/// What:
///  `Path` is a borrowed filesystem path of raw bytes;
///  its sibling `PathBuf` owns the same bytes.
/// Why:
///  The folder the note sits in is lent by the caller,
///  and the ending keeps nothing of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;

/// What:
///  `PinnedMember` is one process held by a descriptor the kernel made for it,
///  `Pinned` is what making that descriptor came to,
///  and `Delivered` is what a signal sent through it came to.
/// Why:
///  They are `process/member_signalled_through_its_pidfd.rs`'s own answers,
///  and this module adds no second wrapper for them,
///  so the refusals a descriptor meets and the control that arms them stay in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinnedMember, Pinned, Delivered } from './process/member_signalled_through_its_pidfd.js';
/// ```
#[cfg(target_os = "linux")]
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    Pinned,
    PinnedMember,
};
/// What:
///  `TreeMember` is one process as the tree reader names it:
///  its number and the start time the kernel recorded for it.
/// Why:
///  A descriptor is made for a member,
///  and the note's two facts are spelled into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TreeMember } from './process/process_tree.js';
/// ```
#[cfg(target_os = "linux")]
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember;

/// What:
///  What ending one service came to.
/// Why:
///   Five answers must stay apart:
/// the signal was taken;
/// the process was already gone,
///  so nothing was sent;
/// nothing could be proven,
///  so nothing was sent and nothing is known;
/// the note names a boot this machine is not in,
///  so no process it names is here to end;
/// and the service is not the one this command started,
///  so it was left alone.
///  A caller that records a stop records it only for `Sent`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ended = 'sent' | 'gone' | 'unproven' | 'another-boot' | 'not-ours';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Ended {
    /// The kernel took the signal for the process the note names.
    Sent,
    /// No process the note names is there any more,
    /// so nothing was sent.
    Gone,
    /// Nothing was sent,
    /// and nothing is known about the service:
    /// the note could not be proved to name this boot's process,
    /// the kernel refused a handle,
    /// the kernel refused the signal,
    /// or the platform has no handle to give.
    /// The cause travels with the answer:
    /// a sentence that named one of them for all of them would be false in the others
    /// (the second-pass read of `0.6.1-alpha.63`'s finding L8,
    /// and its hold of 2026-12-06).
    Unproven {
        /// Which of them this ending met.
        cause: CauseOfAnUnprovenNote,
    },
    /// What:
    ///  The note names a boot this machine is not in.
    /// Why:
    ///  A process number and a start tick of a boot that has ended mean nothing here,
    ///  and the process that holds that number now is a stranger the note never named,
    ///  so nothing was sent.
    AnotherBoot,
    /// The note names a service this command did not start,
    /// which is left alone.
    NotOurs,
}

/// What:
///  Why an ending could prove nothing about the process its note names.
/// Why:
///  The stop's sentence names the cause a person acts on,
///  and the causes differ in what a person would do next:
///  a note that carries no boot identity this host can match is what an earlier release wrote and what a host that
///  cannot read its own boot identity leaves,
///  a note whose start time is not the number the kernel writes names no process to prove at all,
///  and a descriptor or a signal the kernel refused is this host's own boot with a kernel that said no.
///  The ending's own step is the only place that can tell them apart,
///  so it carries the cause and the sentence reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CauseOfAnUnprovenNote = 'the-boot-is-not-this-hosts' | 'the-note-spells-no-start-time' | 'the-process-could-not-be-held' | 'the-kernel-refused-the-signal';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CauseOfAnUnprovenNote {
    /// The note carries no boot identity this host can match,
    /// or this host cannot read its own.
    BootIsNotThisHosts,
    /// The note's identity holds no start time the kernel wrote.
    NoteSpellsNoStartTime,
    /// The kernel refused a descriptor for the process the note names,
    /// or its record could not be read,
    /// so no descriptor held it and nothing was signalled.
    ProcessCouldNotBeHeld,
    /// The kernel refused the signal sent through that descriptor.
    KernelRefusedTheSignal,
    /// This platform gives no descriptor to tie a signal to the process,
    /// which no build of the release on Linux reaches.
    /// It stands only where the platform has no handle,
    /// so a build that has one reports no unused variant for it.
    #[cfg(not(target_os = "linux"))]
    PlatformGivesNoHandle,
}

/// What:
///  Ends the service the instance's own note names,
///  when `only` is nothing or is that service's number.
/// Why:
///   A service the note proves is the service of that worktree,
/// and a caller that started one itself passes the number it started,
/// so another command's service is never the one ended
/// (the review of `567ae37198`,
///  findings 3 and 4).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endTheService(dir, instance, leader) // 'sent' when the note names leader and the signal is taken
/// ```
pub(crate) fn end_the_service(
    directory: &Path,
    instance: &str,
    only: Option<i32>,
) -> Ended {
    // What: `let Some(service) = ... else { }` reads the present note, and the `else` block answers a service with no note.
    // Why: a note that is not there is a service that ended on its own, which is the answer `Gone`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = readNote(pidNote(directory, instance)); if (!service) return 'gone';
    // ```
    let Some(service) = read_note(pid_note(directory, instance).as_path()) else {
        return Ended::Gone;
    };
    // What: the boot the note's identity names, proved before any handle is made or any signal travels.
    // Why: a note of another boot names a process of that boot, and a note with no boot part cannot be told
    //      from one a reboot left: either way the number the note holds may be a stranger of this boot's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boot = theBootANoteNames(service.identity);
    // const refusal = boot === 'here' ? undefined : boot === 'elsewhere' ? 'another-boot' : 'unproven';
    // if (refusal !== undefined) return refusal;
    // ```
    let boot: TheBootANoteNames = the_boot_a_note_names(service.identity.as_str());
    let refusal: Option<Ended> = match boot {
        TheBootANoteNames::Here => None,
        TheBootANoteNames::Elsewhere => Some(Ended::AnotherBoot),
        TheBootANoteNames::Unreadable => Some(Ended::Unproven {
            cause: CauseOfAnUnprovenNote::BootIsNotThisHosts,
        }),
    };
    if let Some(answered) = refusal {
        return answered;
    }
    // What: `if let Some(mine) = only && mine != service.pid` reads the caller's own number and compares it with the note's.
    // Why: a service another command started is that command's to end, whatever this one's note says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (only !== undefined && only !== service.pid) return 'not-ours';
    // ```
    if let Some(mine) = only
        && mine != service.pid
    {
        return Ended::NotOurs;
    }
    // What: `end_through_a_handle(&service)` is the tail expression, so the ending's own answer is this function's.
    // Why: the note is proven and this caller may end it, so the last step is the kernel's handle for that process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return endThroughAHandle(service);
    // ```
    return end_through_a_handle(&service);
}

/// What:
///  Ends the service the note names,
///  and answers whether no service is left behind.
/// Why:
///   The start asks it after a scope of this session's manager made nothing answer,
///  and the sweep of a removed worktree asks it too;
///  both act on the service of this worktree,
/// and the note's birth identity is what says the service is that one.
///   A person's own stop reads the door's four answers instead (`end_the_service`),
/// because it must tell "it was ended" from "its note names no process that is still running".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endTheServiceTheNoteNames(dir, instance) // true when the service is not there any more
/// ```
pub(crate) fn end_the_service_the_note_names(
    directory: &Path,
    instance: &str,
) -> bool {
    // What: `matches!` asks whether the ending was one of the two answers that leave no service behind.
    // Why: a person's stop and a removed worktree ask one question, and the two answers that say yes are the signal taken
    //      and the process already gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = endTheService(dir, instance); return ended === 'sent' || ended === 'gone';
    // ```
    return matches!(
        end_the_service(directory, instance, None),
        Ended::Sent | Ended::Gone
    );
}

/// What:
///  The process a note names,
///  as the tree reader names a member:
///  its number and the start tick its birth identity holds.
/// Why:
///   The descriptor is made for a member,
///  and the member's start time is the fact the kernel's own record holds,
///  which is why the note's identity is the tick and not a second spelling of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memberOfNote = (note) => ({ pid: note.pid, started: Number(note.identity.slice('linux:'.length)) });
/// ```
#[cfg(target_os = "linux")]
fn member_of_a_note(service: &ServerProcess) -> Option<TreeMember> {
    // What: `strip_prefix` gives the digits behind `linux:`, and `?` gives up on a birth spelled another way.
    // Why: a birth identity this platform cannot read as a start tick names no member, so no descriptor may be made for it;
    //      the birth is the first part of the note's identity, and the parts after it were proved by the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const birth = splitIdentity(note.identity).birth; const tick = birth.startsWith('linux:') ? birth.slice('linux:'.length) : undefined; if (tick === undefined) return undefined;
    // ```
    let parts: HolderParts<'_> = split_identity(service.identity.as_str());
    let tick: &str = parts
        .birth
        .strip_prefix(monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::LINUX_IDENTITY_PREFIX)?;
    // What: `parse().ok()?` reads the tick, or gives up on digits that are not a number; `Some(...)` wraps the member.
    // Why: a descriptor is made for a number and a tick, and a tick that is not one names no process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = Number(tick); if (!Number.isInteger(started)) return undefined; return { pid: note.pid, started };
    // ```
    return Some(TreeMember {
        pid: service.pid,
        started: tick.parse().ok()?,
    });
}

/// What:
///  The signal,
///  sent through the descriptor the kernel made for the note's process.
/// Why:
///   The descriptor is the only handle a number cannot outlive:
///  it names one process,
///  and `pidfd_send_signal` reaches that process or fails
///  (the review of `567ae37198`,
///  finding 4).
///  A descriptor the kernel refused is no reason to signal by number:
///  the proof and the signal would be two operations again,
///  which is the interval a descriptor closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinned = PinnedMember.open(memberOfNote(service)); pinned.kind === 'held' ? pinned.member.signal('SIGKILL') : …
/// ```
#[cfg(target_os = "linux")]
fn end_through_a_handle(service: &ServerProcess) -> Ended {
    // What: `let Some(member) = ... else { }` reads the process the note names, and the `else` answers nothing proven.
    // Why: an identity this platform cannot read as a start tick names no process, so there is nothing to prove or to signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const member = memberOfNote(service); if (!member) return 'unproven';
    // ```
    let Some(member) = member_of_a_note(service) else {
        return Ended::Unproven {
            cause: CauseOfAnUnprovenNote::NoteSpellsNoStartTime,
        };
    };
    // What: `match` reads the three answers of making a descriptor for the member.
    // Why: a member that is gone, one that cannot be proven and one that is held are three different answers,
    //      and only the held one may be signalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pinned = PinnedMember.open(member);
    // ```
    return match PinnedMember::open(&member) {
        // What: `Pinned::Gone` is the number naming no process of that start time.
        // Why: nothing is sent, and the service is not there any more.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'gone': return 'gone';
        // ```
        Pinned::Gone => Ended::Gone,
        // What: `Pinned::Unproven` is the kernel refusing a descriptor, or a record that could not be read.
        // Why: nothing may be sent and nothing may be concluded, so the caller knows nothing about the service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'unproven': return 'unproven';
        // ```
        Pinned::Unproven => Ended::Unproven {
            cause: CauseOfAnUnprovenNote::ProcessCouldNotBeHeld,
        },
        // What: `Pinned::Held(pinned)` is the descriptor the kernel made for the note's process, and the signal goes through it.
        // Why: the descriptor names that process for good, so a number that a later process took is never signalled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'held': return answerOf(pinned.signal('SIGKILL'));
        // ```
        Pinned::Held(pinned) => answer_of(pinned.signal(libc::SIGKILL)),
    };
}

/// What:
///  The answer this module gives for what a signal through a descriptor came to.
/// Why:
///  The three answers of a signal are the three states a caller must keep apart,
///  and one place that maps them is what keeps a caller from reading "not delivered" as "still there".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerOf = (delivered) => delivered === 'sent' ? 'sent' : delivered === 'gone' ? 'gone' : 'unproven';
/// ```
#[cfg(target_os = "linux")]
fn answer_of(delivered: Delivered) -> Ended {
    // What: `match` reads the three answers of one signal sent through a descriptor.
    // Why: the kernel's own answer is the only proof that the signal was taken, and each of its others says something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (delivered) { case 'sent': return 'sent'; case 'gone': return 'gone'; default: return 'unproven'; }
    // ```
    return match delivered {
        // What: `Delivered::Sent` is the kernel taking the signal for the process the descriptor names.
        // Why: the service was ended by this call, which is the only answer a stop is recorded for.
        Delivered::Sent => Ended::Sent,
        // What: `Delivered::Gone` is the descriptor naming a process that is not there any more.
        // Why: nothing was sent, and the service is not there to end.
        Delivered::Gone => Ended::Gone,
        // What: `Delivered::Unproven` is a signal the kernel refused for a reason other than the process's absence.
        // Why: nothing is known about the service then, and a caller that read it as gone would leave one running.
        Delivered::Unproven => Ended::Unproven {
            cause: CauseOfAnUnprovenNote::KernelRefusedTheSignal,
        },
    };
}

/// What:
///  The platform's own answer for a note this one cannot end.
/// Why:
///   A platform without a pidfd has no handle to tie a signal to the process,
/// and a signal by number after a birth check is the interval a descriptor exists to close,
///  so nothing is sent and nothing is concluded.
///  This program ships on Linux,
///  where the descriptor is the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no pidfd on this platform: return 'unproven';
/// ```
// UNTESTED: no gate compiles or runs this branch, and the owner keeps macOS and Windows out of scope.
#[cfg(not(target_os = "linux"))]
fn end_through_a_handle(_service: &ServerProcess) -> Ended {
    // What: `Ended::Unproven` is the answer that says nothing was sent and nothing is known.
    // Why: a caller must be able to tell "no handle here" from "the service is gone", and only this answer is honest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'unproven';
    // ```
    return Ended::Unproven {
        cause: CauseOfAnUnprovenNote::PlatformGivesNoHandle,
    };
}

/// Controls of the door stay out of the release executable.
#[cfg(test)]
#[path = "service_ended_through_a_pinned_handle_tests.rs"]
mod tests;
