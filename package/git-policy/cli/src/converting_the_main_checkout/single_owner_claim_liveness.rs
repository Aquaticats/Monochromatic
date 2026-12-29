//! What:
//!  The owner a claim file names and whether that process still runs:
//!  its pid,
//!  its birth identity and its PID namespace,
//!  and the standing of an owner in another namespace,
//!  whose claim is trusted by its age because it cannot be probed.
//! Why:
//!  A number alone proves nothing,
//!  because the kernel hands it out again;
//!  a claim is taken over only when the owner it records is gone with that birth,
//!  or gave the item back,
//!  and a command must be able to tell "cannot be decided" from "gone" so that a live owner is never taken from.
//!  This process's own record is made here too,
//!  so the identity a claim is written with and read by is one pair of calls.
//!
//! Files beside this one,
//!  and why the claim is not one file:
//!  `single_owner_claim_record.rs` holds the text of one claim file,
//!  `single_owner_claim_files.rs` holds the numbered files a claim is kept in,
//!  and `single_owner_claim.rs` takes the claim and gives it back.
//!  `rust/max-lines` splits the claim by role,
//!  and deciding whether an owner still runs is the role a reader can hold alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const liveOwner = (record: ClaimRecord, path: string): number | undefined => { /* ... */ };
//! const ownRecord = (): ClaimRecord => ({ kind: 'owned', pid: process.pid, birth: birthOf(process.pid), namespace: currentNamespace() });
//! ```

/// The record a claim file holds,
///  whose owner is what this file judges.
use crate::converting_the_main_checkout::single_owner_claim_record::{
    ClaimPurpose,
    ClaimRecord,
};
/// The namespace an owner record names,
///  and the standing of an owner of another one.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::{
    ForeignStanding,
    RefusedForeignRecord,
    current_pid_namespace,
    foreign_owner_standing,
};
/// The birth identity that proves a number still names the process it named,
///  read for this process and for an owner.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::{
    ProcessIdentityError,
    current_birth_identity,
    process_birth_identity,
};
/// The refusal a claim that cannot be judged fails with.
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
/// The path of the claim file a refusal names.
use std::path::Path;

/// What:
///  Evidence for the newest owner of one numbered claim.
/// Why:
///  The writer honors a recent claim from another PID namespace by age.
///  A report must distinguish that hold from observing a live process here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnerEvidence = 'free' | { observed: number } | { byAge: number } | { uncertain: number, reason: Error };
/// ```
pub(crate) enum OwnerEvidence {
    /// The record is released or its owner has finished.
    Free,
    /// The local process and its recorded birth agree.
    Observed(i64),
    /// The claim is recent enough to honor in another PID namespace.
    ByAge(i64),
    /// The age cannot establish a hold in another PID namespace.
    ForeignUnknown(i64, RefusedForeignRecord),
    /// The operating system could not establish the local identity.
    LocalUnknown(i64, ProcessIdentityError),
}

/// Judge one record once.
/// The caller chooses the advice for its own operation.
pub(crate) fn owner_evidence(
    record: &ClaimRecord,
    path: &Path,
) -> OwnerEvidence {
    let ClaimRecord::Owned {
        pid,
        birth,
        namespace,
        forced_act_since: _the_act_the_owner_is_making,
        purpose: _the_purpose_the_owner_names,
    } = record
    else {
        return OwnerEvidence::Free;
    };
    match foreign_owner_standing(namespace.as_deref(), path) {
        Some(ForeignStanding::Standing) => return OwnerEvidence::ByAge(*pid),
        // An owner in another namespace that removed its record has finished.
        Some(ForeignStanding::Finished) => return OwnerEvidence::Free,
        // An old claim in another namespace is neither taken nor trusted.
        Some(ForeignStanding::Refused(refused)) => {
            return OwnerEvidence::ForeignUnknown(*pid, refused);
        }
        None => {}
    }
    return match process_birth_identity(*pid) {
        Ok(Some(current)) if current == *birth => OwnerEvidence::Observed(*pid),
        Ok(_) => OwnerEvidence::Free,
        Err(error) => OwnerEvidence::LocalUnknown(*pid, error),
    };
}

/// A writer keeps both a verified local owner and a recent owner from another namespace.
pub(crate) fn live_owner(
    record: &ClaimRecord,
    path: &Path,
) -> Result<Option<i64>, MigrateError> {
    return match owner_evidence(record, path) {
        OwnerEvidence::Free => Ok(None),
        OwnerEvidence::Observed(pid) | OwnerEvidence::ByAge(pid) => Ok(Some(pid)),
        OwnerEvidence::ForeignUnknown(pid, refused) => {
            Err(MigrateError::Journal(refused.describe(pid)))
        }
        OwnerEvidence::LocalUnknown(pid, error) => Err(MigrateError::Journal(format!(
            "{} names process {pid}, and whether it still runs cannot be decided ({error}); nothing was changed. If it does not, remove the file and run the command again",
            path.display()
        ))),
    };
}

/// What:
///  Whether the claim a record holds is a forced removal's detached child's.
/// Why:
///  A second command on the slot must say that a forced act is in flight rather than that a command
///  of the wrapper is working there,
///  and the moment it began is what a person waits out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const since = forcedActSinceOf(record);   // string | undefined
/// ```
pub(crate) fn forced_act_since_of(record: &ClaimRecord) -> Option<&str> {
    return match record {
        ClaimRecord::Owned {
            forced_act_since,
            ..
        } => forced_act_since.as_deref(),
        ClaimRecord::Released => None,
    };
}

/// What work a claim record says its owner does.
/// Why:
///  A typed removal waits only for a removal of the same slot,
///  and the purpose is the one fact that says so.
pub(crate) fn purpose_of(record: &ClaimRecord) -> ClaimPurpose {
    return match record {
        ClaimRecord::Owned {
            purpose,
            ..
        } => *purpose,
        ClaimRecord::Released => ClaimPurpose::AnythingElse,
    };
}

/// This process's claim record.
pub(crate) fn own_record() -> Result<ClaimRecord, MigrateError> {
    return own_record_for_a_process_that_makes_a_commands_own_removal();
}

/// This process's claim record naming what work the claim is for.
pub(crate) fn own_record_with_purpose(purpose: ClaimPurpose) -> Result<ClaimRecord, MigrateError> {
    return own_record_of(current_birth_identity(), None, purpose);
}

/// What:
///  This process's claim record,
///  as a command's own removal writes it.
/// Why:
///  The record's four facts are the owner's identity and nothing about the work,
///  so the claim a command takes says nothing a person has to wait out differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = ownRecordWith({ forcedActSince: undefined });
/// ```
pub(crate) fn own_record_for_a_process_that_makes_a_commands_own_removal()
-> Result<ClaimRecord, MigrateError> {
    return own_record_of(current_birth_identity(), None, ClaimPurpose::AnythingElse);
}

/// What:
///  This process's claim record as a forced removal's detached child writes it,
///  carrying the moment the child took the claim over.
/// Why:
///  The claim a child holds must say that a forced act is in flight and since when,
///  so a second command on the slot refuses with a sentence that names the wait rather than with
///  the sentence about another command of the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = ownRecordWith({ forcedActSince: nowIso() });
/// ```
pub(crate) fn own_record_of_a_forced_acts_child(moment: &str) -> Result<ClaimRecord, MigrateError> {
    return own_record_of_a_forced_acts_child_with_purpose(moment, ClaimPurpose::AnythingElse);
}

/// The same record carrying the purpose the command that forked the child held.
pub(crate) fn own_record_of_a_forced_acts_child_with_purpose(
    moment: &str,
    purpose: ClaimPurpose,
) -> Result<ClaimRecord, MigrateError> {
    return own_record_of(
        the_kernels_birth_identity_of_this_process(),
        Some(String::from(moment)),
        purpose,
    );
}

/// What:
///  The birth identity the kernel gives this process now,
///  asked afresh and never read from the copy `current_birth_identity` keeps.
/// Why:
///  `current_birth_identity` computes once per process and keeps the answer,
///  and a fork copies that memory,
///  so a forced removal's detached child that asked it would write the command's birth identity
///  beside its own process number:
///  a second command then reads a live child as an owner gone with its birth identity
///  and takes the slot from under it
///  (issue 6899,
///  measured on a rented machine:
///  the claim file named the child's number and the command's birth,
///  and the kernel's birth identity of that number was another).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const birth = processBirthIdentity(process.pid) ?? throwUnavailable();   // never the cached `currentBirthIdentity()`
/// ```
fn the_kernels_birth_identity_of_this_process() -> Result<String, ProcessIdentityError> {
    return process_birth_identity(i64::from(std::process::id()))?
        .ok_or(ProcessIdentityError::CurrentUnavailable);
}

/// What:
///  This process's claim record from the birth identity the caller asked,
///  with the moment a forced act began where it is one.
/// Why:
///  One pair of calls names the owner for both shapes,
///  so a claim written by a child and a claim read by a command cannot disagree about which process
///  and which birth identity they mean,
///  and the caller says where the identity is read from because a forked child may not take the cached one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownRecordOf(birthAsked: string, forcedActSince: string | undefined): ClaimRecord;
/// ```
fn own_record_of(
    birth_asked: Result<String, ProcessIdentityError>,
    forced_act_since: Option<String>,
    purpose: ClaimPurpose,
) -> Result<ClaimRecord, MigrateError> {
    let birth: String = match birth_asked {
        Ok(identity) => identity,
        Err(error) => {
            return Err(MigrateError::Journal(format!(
                "this process cannot be identified for a claim ({error}); nothing was changed"
            )));
        }
    };
    // What: the record itself, with the act's moment where the owner is a forced act's child.
    // Why:  the three identity facts are the same for both shapes and the moment is the only
    //  difference, so one place builds the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'owned', pid: process.pid, birth, namespace: currentPidNamespace(), forcedActSince };
    // ```
    return Ok(ClaimRecord::Owned {
        pid: i64::from(std::process::id()),
        birth,
        namespace: current_pid_namespace(),
        forced_act_since,
        purpose,
    });
}
