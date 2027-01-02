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
///     Whether a number is finite,
///     as JavaScript's `Number.isFinite` asks.
/// Why:
///     A damaged record holding an infinity or NaN must not
///     poison the medians.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'number' && Number.isFinite(value);
/// ```
fn is_finite_number(value: Option<f64>) -> bool {
    return value.is_some_and(|number| return number.is_finite());
}

/// What:
///     Whether a record is a successful measured run that states a cost.
/// Why:
///     Only such records contribute to a size choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isUsableRunRecord(record);
/// ```
pub fn is_usable_record(record: &RecordForSizeChoice) -> bool {
    // The record must have ended well and carry its cost, size and usage objects.
    let Some(cost) = &record.cost else {
        return false;
    };
    let Some(size) = &record.size else {
        return false;
    };
    let Some(usage) = &record.usage else {
        return false;
    };
    if record.status != Some(0.0) {
        return false;
    }
    // Price fields of the cost object.
    let amount = cost.amount;
    let currency_is_named = cost
        .currency
        .as_deref()
        .is_some_and(|text| return !text.is_empty());
    // The size's processor count must be a whole number of at least one,
    // and its memory when stated must be above zero.
    let vcpus_is_whole = size
        .vcpus
        .is_some_and(|count| return count.is_finite() && count >= 1.0 && count.fract() == 0.0);
    let memory_is_positive = size
        .memory_gib
        .is_none_or(|gib| return gib.is_finite() && gib > 0.0);
    // The usage must state its processor use and its peak,
    // and a memory-kill count when it states one must be finite.
    let kill_count_is_finite = usage
        .memory_kills
        .is_none_or(|kills| return kills.is_finite());
    return is_finite_number(amount)
        && amount.is_some_and(|value| return value >= 0.0)
        && currency_is_named
        && is_finite_number(usage.average_processors)
        && is_finite_number(usage.highest_processors)
        && is_finite_number(usage.peak_memory_bytes)
        && kill_count_is_finite
        && is_finite_number(record.setup_seconds)
        && is_finite_number(record.command_seconds)
        && vcpus_is_whole
        && memory_is_positive;
}

/// What:
///     Whether a record lost a process to the memory killer,
///     however the run ended.
/// Why:
///     The next run must not take the same memory again,
///     even when the run that lost it failed and its cost says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isRunThatRanOutOfMemory(record);
/// ```
pub(crate) fn is_run_that_ran_out_of_memory(record: &RecordForSizeChoice) -> bool {
    // A record must state its usage to have a kill count.
    let Some(usage) = &record.usage else {
        return false;
    };
    // The kill count and the peak must both be numbers for the record to count.
    return is_finite_number(usage.memory_kills)
        && usage.memory_kills.is_some_and(|kills| return kills >= 1.0)
        && is_finite_number(usage.peak_memory_bytes);
}
