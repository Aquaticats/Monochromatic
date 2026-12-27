//! What:
//!  Whether the owner of a merge intent record still runs,
//!  treating a probe the account may not make as alive.
//! Why:
//!  Recovery must never touch a merge that may be live,
//!  and the refusal of a probe the account may not make is not proof of death.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function ownerLivenessOf(owner: TransactionOwner, record: Path): OwnerLiveness;
//! ```

/// The owner record read from a transaction folder,
/// and whether its process still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    OwnerLivenessError,
    TransactionOwner,
    classify_transaction_owner_record,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// A borrowed filesystem path to the record beside its owner.
use std::path::Path;

/// What:
///  Whether the record's owner still runs,
/// treating a probe the account may not make as alive.
/// Why:
///   Recovery must never touch a merge that may be live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await classifyTransactionOwnerRecord(owner, path); } catch (e) { if (e.code === 'EPERM') return 'alive'; throw e; }
/// ```
pub(crate) fn owner_liveness_of(
    owner: &TransactionOwner,
    record: &Path,
) -> Result<OwnerLiveness, RecoveryError> {
    match classify_transaction_owner_record(owner, record) {
        Ok(found) => return Ok(found),
        Err(OwnerLivenessError::Probe(error)) if error.raw_os_error() == Some(libc::EPERM) => {
            return Ok(OwnerLiveness::Alive);
        }
        Err(OwnerLivenessError::Probe(error)) => {
            return Err(RecoveryError(format!(
                "probing the owner {} of the merge record {} failed: {error}",
                owner.owner_pid,
                record.display()
            )));
        }
        // Owner, 2026-11-04, "Refuse and name it (Recommended)": the command stops, and nothing has been changed.
        Err(OwnerLivenessError::ForeignRecordRefused(text)) => return Err(RecoveryError(text)),
        Err(OwnerLivenessError::Identity(error)) => {
            return Err(RecoveryError(format!(
                "reading the identity of the owner {} of the merge record {} failed: {error}",
                owner.owner_pid,
                record.display()
            )));
        }
    }
}
