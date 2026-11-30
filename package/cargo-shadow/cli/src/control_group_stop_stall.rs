//! What:
//! The one question a stop of a scope asks past its bound,
//! and the line it says each time the answer keeps it waiting:
//! whether every member the kernel still lists has the stop pending and is in an uninterruptible disk wait,
//! and what a person is told while that holds.
//! Why:
//! The owner's answer of 2026-11-29
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "How long `cargo-shadow`'s stop waits for a killed unit's members")
//! is that "while every listed member has the kill pending and is in an uninterruptible wait,
//! the stop keeps waiting and says so every few seconds,
//! up to a ceiling sized from the worst stall measured on this machine,
//! then refuses."
//! So the stop needs one question with one answer,
//! and a member in any other state ends the longer wait at once,
//! because `QUIESCE_BOUND` already covers a member that can act on a signal.
//! Split out of `control_group_stop.rs`,
//! which keeps the loop that asks it,
//! and of `control_group_stop_report.rs`,
//! which keeps the words of a refusal;
//! `control_group_stop_report_members.rs` reads the two facts of a member's record this module asks about.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // control-group-stop-stall.ts
//! export const membersTheKernelAloneCanRelease = (listing: Listing): MemberListing[] | undefined
//! export const theWaitGoesOn = (scope: string, waited: number, members: MemberListing[]): string
//! ```

/// What:
/// `use crate::bounded_run::STALL_CEILING;` imports the point at which the stop refuses instead of waiting.
/// Why:
/// The line a person reads names that point,
/// so a reader knows how long the wait they are watching can last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STALL_CEILING } from 'crate/bounded_run';
/// ```
use crate::bounded_run::STALL_CEILING;
/// What:
/// `use super::report::{Listing, MemberListing, named_members};` imports what a listing found,
/// and the clause that names members,
/// and `use super::report::members::MemberStanding` the state of one member.
/// Why:
/// The question is asked of a listing and of nothing else,
/// and the line names the same members with the same words a refusal does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Listing, MemberListing, namedMembers } from './control_group_stop_report.ts';
/// import { MemberStanding } from './control_group_stop_report_members.ts';
/// ```
use super::report::{
    Listing,
    MemberListing,
    named_members,
};
/// What:
/// `use super::report::members::MemberStanding;` imports the state of one member,
/// which the question reads.
/// Why:
/// The longer wait rests on one state and on no other,
/// so the state is named here rather than compared by its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MemberStanding } from './control_group_stop_report_members.ts';
/// ```
use super::report::members::MemberStanding;
/// What:
/// `use std::path::Path;` imports the borrowed view of a path (its sibling `PathBuf` owns one).
/// Why:
/// The line names the scope's directory without keeping a copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a plain string in TS
/// ```
use std::path::Path;
/// What:
/// `use std::time::Duration;` imports a span of time (its sibling `Instant` is a point on the clock).
/// Why:
/// The line says how long the stop has waited,
/// which is a span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `pub(crate) fn members_the_kernel_alone_can_release(listing: &Listing) -> Option<&[MemberListing]>` answers the members
/// the stop may wait for,
/// or `None` when the longer wait may not go on.
/// Why:
/// The owner's answer allows the longer wait for exactly one state and for no other:
/// every member the kernel lists has the stop pending and is in an uninterruptible disk wait.
/// A listing that was cut,
/// one that could not be read,
/// one that found the scope gone,
/// and one that lists nothing are not that state,
/// and neither is a member that is running,
/// sleeping where a signal wakes it,
/// stopped,
/// or already dead.
/// A member whose record could not be read (`Unknown`) ends the longer wait as well:
/// reading an unreadable record as either stuck or gone would be a guess,
/// and the stop refuses on the bound it has rather than wait on a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function membersTheKernelAloneCanRelease(listing: Listing): MemberListing[] | undefined {
///   if (listing.kind !== 'read' || listing.members.length === 0) return undefined
///   const every = listing.members.every((member) => member.standing === 'stop-pending-in-a-disk-wait')
///   return every ? listing.members : undefined
/// }
/// ```
pub(crate) fn members_the_kernel_alone_can_release(
    listing: &Listing,
) -> Option<&[MemberListing]> {
    // What:     `let members: &[MemberListing] = match listing { Listing::Read(found) => found, _other => return None }`
    //           takes the members of a listing that read every group of the scope, and answers `None` for every other kind of
    //           listing.
    // Why:      A cut, unreadable, absent or empty listing says nothing about a member the stop would be waiting for, and the
    //           longer wait must never rest on a reading that proves less than all of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (listing.kind !== 'read') return undefined
    // const members = listing.members
    // ```
    let members: &[MemberListing] = match listing {
        Listing::Read(found) => found,
        Listing::Cut(_) | Listing::Unreadable(_, _) | Listing::ScopeGone => {
            return None;
        }
    };
    if members.is_empty() {
        return None;
    }
    let every_member_is_held: bool = members.iter().all(|member| {
        return member.standing == MemberStanding::StopPendingInADiskWait;
    });
    if !every_member_is_held {
        return None;
    }
    return Some(members);
}

/// What:
/// `pub(crate) fn the_wait_goes_on(scope: &Path, waited: Duration, members: &[MemberListing]) -> String` is the one line the
/// stop says each time it keeps waiting.
/// Why:
/// The owner's answer says the stop "says so every few seconds",
/// and a person reading standard error has to learn four things from that line:
/// which stop is talking,
/// how long it has waited,
/// why it has not refused yet,
/// and how long it can go on.
/// The members and their state are the same clause a refusal carries,
/// so the last line and the refusal name the same processes in the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWaitGoesOn(scope: string, waited: number, members: MemberListing[]): string {
///   return `cargo-shadow: the stop of ${scope} has waited ${waited} for the kernel to report it empty, and every member it lists has the stop pending in an uninterruptible disk wait, so it goes on waiting to ${STALL_CEILING} before it refuses; ${namedMembers(members)}`
/// }
/// ```
pub(crate) fn the_wait_goes_on(
    scope: &Path,
    waited: Duration,
    members: &[MemberListing],
) -> String {
    return format!(
        "cargo-shadow: the stop of {} has waited {waited:?} for the kernel to report it empty, and every member it lists has the stop pending in an uninterruptible disk wait, so it goes on waiting to {STALL_CEILING:?} before it refuses; {}",
        scope.display(),
        named_members(members)
    );
}

/// The controls of the question and of the line.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "control_group_stop_stall_tests.rs"]
mod tests;
