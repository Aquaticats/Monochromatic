//! What:
//!  Reaching one test marker of a carry write,
//!  or refusing the step when the marker variable is malformed.
//! Why:
//!  The write step is the only place the instant between its parts exists,
//!  so the marker is reached from inside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! reachMark(phase, occurrence); // throws CarryFailure when the marker variable is malformed
//! ```

/// The test-only markers the transaction phases kill or pause the process at.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
/// Why a carry write stopped.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::CarryFailure;

/// What:
///  Reach one test marker,
/// or refuse the step when the marker variable is malformed.
/// Why:
///   The write step is the only place the instant between its parts exists,
/// so the marker is reached from inside it.
pub(crate) fn reach_mark(
    phase: Phase,
    occurrence: Option<u64>,
) -> Result<(), CarryFailure> {
    return match crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::reach_transaction_phase(phase, occurrence) {
        Ok(()) => Ok(()),
        Err(error) => Err(CarryFailure::Failed(format!("{error}"))),
    };
}
