//! What:
//!  The checkout record as the report reads it:
//!  the one record the route's boot gate reads,
//!  read through the release's own reader of that file,
//!  and handed on as one of the three states a report keeps apart.
//! Why:
//!  the boot gate's `mount-path-descendant` unit mounts a nested dataset only under a checkout this record names,
//!  so the report has to read the same file the gate reads before it prints what a boot will do,
//!  (`crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::mount_path_descendant_mode_plan`,
//!  which reads it at its own entry;
//!  `doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`,
//!  "`--checkout` on two modes").
//!  No second parser stands here:
//!  `read_record_owned_by` checks the same folder and file as the root modes,
//!  with its own refusals for a folder another account could write,
//!  a file that is not the record's shape and a path that could not be read,
//!  and this file only puts that answer into the fact the check reads.
//!  A file that is there and is not the record stays unreadable with the reader's reason,
//!  because reporting it as a record nobody wrote would send a person to the
//!  recording command with a file standing in its way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theCheckoutRecord(places, layout.checkout); // { path, checkout, reading: 'recorded' | 'absent' | 'unreadable' }
//! ```

/// The places every route fact is read from,
/// which name the record's path.
use super::the_route_places::TheRoutePlaces;
/// The record's five facts,
/// the three states one read of its path answers,
/// and the path and checkout the line prints.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::checkout_record_checks::{
    CheckoutRecordFacts,
    TheRecordAtThePath,
};
/// The refusal a record's read answers,
/// whose reason is what the report names a file by.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record::RecordCheckoutFailure;
/// The record as the reader answers it.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record::RecordedCheckout;
/// The record's own reader,
/// which both root modes ask before they act.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record_file::read_record_owned_by;
/// The checkout's path,
/// which the words to type record.
use std::path::Path;

/// What:
///  The checkout record's facts:
///  the record's path,
///  the checkout the route's layout names,
///  and what a read of that path answered.
/// Why:
///  one call reads the file and judges none of it,
///  so the check is the only place the three states are spoken of and a
///  control proves each of them by handing in a fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theCheckoutRecord(places, checkout); // { path, checkout, reading }
/// ```
pub(crate) fn the_checkout_record(
    places: &TheRoutePlaces,
    checkout: &Path,
) -> CheckoutRecordFacts {
    // What:     what the record's own reader answered: a record, nothing, or the reason it refused.
    // Why:      The reader is the gate's own, so the report and the boot cannot disagree about the file.
    let read: Result<Option<RecordedCheckout>, RecordCheckoutFailure> =
        read_record_owned_by(places.checkout_record.as_path(), places.route_file_owner);
    return CheckoutRecordFacts {
        path: places.checkout_record.clone(),
        checkout: checkout.to_path_buf(),
        reading: the_state_the_read_answered(read),
    };
}

/// What:
///  One read of the record's path as the three states the report keeps apart,
///  with the reader's own reason where it refused.
/// Why:
///  a record that is not there is the finding a person records,
///  and a file the reader refused is unknown with that reason,
///  so the two never read as one state
///  (`AGENTS.md` rule `WDQ`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = theStateTheReadAnswered(read); // { kind: 'recorded', record } | { kind: 'absent' } | { kind: 'unreadable', why }
/// ```
fn the_state_the_read_answered(
    read: Result<Option<RecordedCheckout>, RecordCheckoutFailure>
) -> TheRecordAtThePath {
    return match read {
        // What:     `Some` holds the record the file carries, which is the state a boot relies on.
        // Why:      The report prints every field of it, so this is the arm a person compares with the kernel.
        Ok(Some(record)) => TheRecordAtThePath::Recorded(record),
        // What:     `None` means the reader found no file at that path.
        // Why:      That is the one state a record can be written from, and the line carries the command.
        Ok(None) => TheRecordAtThePath::Absent,
        // What:     every refusal the reader answers, read for the reason it names.
        // Why:      A file another account could write, a file that is not JSON and a write-side refusal of the folder are all states nobody read a record out of.
        Err(refusal) => TheRecordAtThePath::Unreadable {
            why: the_reason_a_refusal_names(&refusal),
        },
    };
}

/// What:
///  The reason one reader's refusal names,
///  without the sentence about what a mode did not record.
/// Why:
///  the report reads a file and writes nothing,
///  so a refusal's own words about "nothing was written" would tell a person about an act the report never made;
///  the reason,
///  the path and the remedy the line carries are the facts a person acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = theReasonARefusalNames(refusal); // 'it is not JSON (…)'
/// ```
fn the_reason_a_refusal_names(refusal: &RecordCheckoutFailure) -> String {
    return match refusal {
        RecordCheckoutFailure::RecordUnreadable {
            reason,
            ..
        }
        | RecordCheckoutFailure::RecordUnwritable {
            reason,
            ..
        } => reason.clone(),
        // What:     the refusal's whole sentence, which names the cause the other arms have no field for.
        // Why:      A reader of the record answers the two arms above today, and a state that answers neither is still named rather than dropped (`AGENTS.md` rule `PP8`).
        other => other.message(),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_checkout_record_read_tests.rs"]
mod tests;
