//! What:
//!     The memory floor a chosen size must ask for.
//! Why:
//!     A run that peaks near its limit,
//!     or died for want of memory,
//!     must not be repeated on the same memory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! memoryFloorOf({ chosen, records });
//! ```

/// Import the gibibyte size and the median helper.
/// What:
///     `BYTES_PER_GIBIBYTE` converts a byte count to gibibytes,
///     and `median_of` takes the middle value of a list.
/// Why:
///     The floor is stated in gibibytes while records state bytes,
///     and several peaks are reduced to one median.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BYTES_PER_GIBIBYTE, medianOf } from './medians-and-observations.ts';
/// ```
use crate::the_size_a_run_asks_for::medians_and_observations::{
    BYTES_PER_GIBIBYTE,
    median_of,
};
/// Import the record shape whose peaks are read.
/// What:
///     `RecordForSizeChoice` holds the fields the choice reads.
///     Its sibling is the observation,
///     whose medians come from an earlier file.
/// Why:
///     Peaks and kill counts are read off the same cut record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunRecord } from './run-record-store.ts';
/// ```
use crate::the_size_a_run_asks_for::record_and_choice_shapes::RecordForSizeChoice;

/// What:
///     Share of the highest measured memory added on top of the peak.
/// Why:
///     A run that peaks near its limit still has room to finish
///     rather than being killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_HEADROOM_SHARE = 0.25;
/// ```
const MEMORY_HEADROOM_SHARE: f64 = 0.25;

/// What:
///     What the memory of a machine is multiplied by
///     after a run on it lost a process to the memory killer.
/// Why:
///     How much such a run needed is unknown,
///     and every step still too small costs a whole failed run,
///     so the step is large.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_AFTER_KILL_FACTOR = 2;
/// ```
const MEMORY_AFTER_KILL_FACTOR: f64 = 2.0;

/// What:
///     Smallest memory any chosen size asks for,
///     in gibibytes.
/// Why:
///     A machine with less memory runs no work worth choosing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_CHOSEN_MEMORY_GIB = 1;
/// ```
const MINIMUM_CHOSEN_MEMORY_GIB: f64 = 1.0;

/// What:
///     The larger of two numbers,
///     as JavaScript's `Math.max` answers:
///     NaN when either side is NaN.
/// Why:
///     Rust's `f64::max` drops a NaN side instead,
///     which would repair a damaged floor today's program
///     propagates into its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.max(left, right);
/// ```
pub(crate) fn javascript_maximum(
    left: f64,
    right: f64,
) -> f64 {
    return if left.is_nan() || right.is_nan() {
        f64::NAN
    } else {
        left.max(right)
    };
}

/// What:
///     The memory a record's machine was made with,
///     in gibibytes,
///     when the record states it.
/// Why:
///     Both the floor and its reason clause read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record.size?.memoryGiB;
/// ```
fn stated_memory_gib(record: &RecordForSizeChoice) -> Option<f64> {
    return record.size.as_ref().and_then(|size| return size.memory_gib);
}

/// What:
///     The median memory the given records' machines were made with.
/// Why:
///     A chosen size asks for at least the memory
///     its own machines already had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// medianOf(chosen.flatMap((record) => record.size?.memoryGiB === undefined ? [] : [record.size.memoryGiB]));
/// ```
pub(crate) fn median_memory_gib(records: &[&RecordForSizeChoice]) -> f64 {
    // Memories the records state; a stated NaN stands as stated.
    let stated: Vec<f64> = records
        .iter()
        .filter_map(|record| return stated_memory_gib(record))
        .collect();
    return median_of(stated.as_slice());
}

/// What:
///     The peak memory a record states,
///     in bytes.
/// Why:
///     The floors read peaks off records that counted,
///     or that ran out of memory,
///     so both lists already hold a stated peak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record.usage.peakMemoryBytes;
/// ```
pub(crate) fn stated_peak_bytes(record: &RecordForSizeChoice) -> f64 {
    return record
        .usage
        .as_ref()
        .and_then(|usage| return usage.peak_memory_bytes)
        .unwrap_or(f64::NAN);
}

/// What:
///     Compute the memory floor a chosen size must ask for:
///     the memory the chosen size already had,
///     the highest measured peak plus headroom,
///     and a large step above any machine
///     on which a run lost a process to the memory killer.
/// Why:
///     Repeating a machine that peaked at its limit,
///     or died for want of memory,
///     buys the same failure again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryFloorOf({ chosen, records });
/// ```
pub(crate) fn memory_floor_of(
    chosen: &[&RecordForSizeChoice],
    records: &[&RecordForSizeChoice],
) -> f64 {
    // Memory the chosen size's machines were made with,
    // median when several differed.
    let recorded_memory = median_memory_gib(chosen);
    // Highest measured memory peak in bytes across the records.
    let peak_bytes = records.iter().fold(0.0, |best, record| {
        return javascript_maximum(best, stated_peak_bytes(record));
    });
    // Peak memory plus headroom, rounded up to whole gibibytes.
    let peak_floor = ((peak_bytes / BYTES_PER_GIBIBYTE) * (1.0 + MEMORY_HEADROOM_SHARE)).ceil();
    // Memory asked for after the largest machine
    // on which a run lost a process to the memory killer.
    // A record that states no kill count is not below one,
    // exactly as today's comparison reads it,
    // so it stands in this list as a kill too.
    let kill_floor = records.iter().fold(0.0, |best, record| {
        // Kill count this record states, when it states one.
        let kill_count = record
            .usage
            .as_ref()
            .and_then(|usage| return usage.memory_kills);
        if kill_count.is_some_and(|kills| return kills < 1.0) {
            return best;
        }
        // Memory that record's machine had,
        // or its peak rounded up when not stated.
        let had = stated_memory_gib(record)
            .unwrap_or_else(|| return (stated_peak_bytes(record) / BYTES_PER_GIBIBYTE).ceil());
        return javascript_maximum(best, had * MEMORY_AFTER_KILL_FACTOR);
    });
    // The highest of the floors, in whole gibibytes.
    return [
        recorded_memory,
        peak_floor,
        kill_floor,
        MINIMUM_CHOSEN_MEMORY_GIB,
    ]
    .iter()
    .fold(f64::NEG_INFINITY, |best, floor| {
        return javascript_maximum(best, *floor);
    })
    .ceil();
}
