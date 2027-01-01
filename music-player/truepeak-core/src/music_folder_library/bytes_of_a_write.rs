//! How many bytes one write adds to the drive.

/// What:
///     The file position of the own file.
/// Why:
///     It says whether the file is written anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OwnFileSlot } from "./opening";
/// ```
use super::opening::OwnFileSlot;
/// What:
///     The planned records of one write.
/// Why:
///     They are what gets counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WritePlan } from "./writing";
/// ```
use super::writing::WritePlan;
/// What:
///     The record type,
///     its encoder and the length of a new file's start.
/// Why:
///     The size of a write is the size of its encoded records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HEADER_LEN, encodeFrame, type AppendedRecord } from "../appendedRecords";
/// ```
use crate::appended_records::{
    HEADER_LEN,
    Record,
    encode_frame,
};

/// What:
/// `fn planned_bytes(plan: &WritePlan<'_>, slot: &OwnFileSlot) -> u64` counts the bytes this write adds to the drive.
/// `u64` (sibling `usize`) is the width of a file length.
/// Why:
/// a failed write must say how much room it needed,
/// whichever step failed.
/// A record that cannot be encoded counts as nothing,
/// because that write fails for another reason than room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plannedBytes = (plan, slot) => (appends(plan, slot) ? size(plan.append) : HEADER_LEN + size(plan.all));
/// ```
pub(super) fn planned_bytes(
    plan: &WritePlan<'_>,
    slot: &OwnFileSlot,
) -> u64 {
    let anew: bool = !slot.exists
        || slot.force_rewrite
        || slot.takes_no_additions
        || plan.rewrite_due
        || plan.append.is_empty();
    // Reading `plan.all` collects the list, which only a write anew needs.
    let records: &[Record] = if anew { &plan.all } else { plan.append };
    let header: u64 = if anew { HEADER_LEN as u64 } else { 0 };
    // What:     Encode each record and add up the frame lengths, skipping the ones that fail.
    // Why:      only the size matters here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return records.reduce((sum, record) => sum + encodeFrame(record).length, header);
    // ```
    return records
        .iter()
        .filter_map(|record| return encode_frame(record).ok())
        .fold(header, |sum, frame| return sum + frame.len() as u64);
}
