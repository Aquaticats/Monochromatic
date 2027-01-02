//! What:
//!     Whether a record counts for the size choice,
//!     and whether it lost a process to the memory killer.
//! Why:
//!     A damaged or foreign record file must be skipped rather than
//!     fail the run,
//!     and a run that ran out of memory must raise the
//!     next machine's memory even when it failed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! isUsableRunRecord(record); isRunThatRanOutOfMemory(record);
//! ```

/// Import the record shape under test.
/// What:
///     `RecordForSizeChoice` holds the fields the choice reads.
///     Its sibling is the saved record of the other folder,
///     which carries fields this choice never reads.
/// Why:
///     Every check below reads the same cut record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunRecord } from './run-record-store.ts';
/// ```
use crate::the_size_a_run_asks_for::record_and_choice_shapes::RecordForSizeChoice;

/// What:
///     Whether a record is a successful measured run that states a cost.
/// Why:
///     Only such records contribute to a size choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isUsableRunRecord(record);
/// ```
pub fn is_usable_record(_record: &RecordForSizeChoice) -> bool {
    // Stub for the first comparison run: no record counts yet.
    return false;
}

/// What:
///     Whether a record lost a process to the memory killer,
///     however the run ended.
/// Why:
///     The next run must not take the same memory again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isRunThatRanOutOfMemory(record);
/// ```
pub(crate) fn is_run_that_ran_out_of_memory(_record: &RecordForSizeChoice) -> bool {
    // Stub for the first comparison run: no record counts yet.
    return false;
}
