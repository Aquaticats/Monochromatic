//! The rule that says when the appended file must be written anew.

/// Import the record type the slice rule examines.
/// What:
///     `Record` distinguishes facts (replaced by later facts for the same path)
///     from listening-state records (only the last one survives).
/// Why:
///     Counting replaced records needs each record's kind and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Record } from "./types";
/// ```
use super::types::Record;
/// Import the path set used to remember later facts.
/// What:
///     `HashSet` holds borrowed later path slices without cloning them.
/// Why:
///     Iterating backward only needs to know whether a path was already seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HashSet } from "std/collections";
/// ```
use std::collections::HashSet;

/// What:
///     `pub fn rewrite_is_due_for_counts(total_records: u64, replaced_records: u64) -> bool`
///     says whether more than half of all records were replaced by later ones.
/// Why:
///     The app counts replacements while it already holds the records and asks the one shared rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteIsDueForCounts(total: bigint, replaced: bigint): boolean {
///   return replaced > total / 2n;
/// }
/// ```
pub fn rewrite_is_due_for_counts(
    total_records: u64,
    replaced_records: u64,
) -> bool {
    // What:     `replaced_records > total_records / 2`. Tail -> return.
    // Why:      Integer floor division makes this strictly "more than half":
    //           exactly half (two of four) is not due.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replaced > total / 2n;
    // ```
    return replaced_records > total_records / 2;
}

/// What:
///     `pub fn rewrite_is_due(records: &[Record]) -> bool` applies the replacement rule to records.
/// Why:
///     A fact is replaced by a later fact for the same path,
///     and every listening state but the last is replaced by the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteIsDue(records: Record[]): boolean {
///   const seenPaths = new Set<Uint8Array>();
///   let seenState = false;
///   let replaced = 0;
///   for (const record of [...records].reverse()) { ... }
///   return rewriteIsDueForCounts(records.length, replaced);
/// }
/// ```
pub fn rewrite_is_due(records: &[Record]) -> bool {
    // What:     `let mut seen_paths: HashSet<&[u8]> = HashSet::new()`. Later fact paths seen so far.
    // Why:      Borrowing each path avoids cloning the path bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seenPaths = new Set<Uint8Array>();
    // ```
    let mut seen_paths: HashSet<&[u8]> = HashSet::new();
    // What:     `let mut seen_state = false`. Whether a later listening state exists.
    // Why:      Only the last listening state survives a rewrite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seenState = false;
    // ```
    let mut seen_state: bool = false;
    // What:     `let mut replaced = 0_u64`. Count of records a later one replaces.
    // Why:      The threshold compares this against the total.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let replaced = 0n;
    // ```
    let mut replaced: u64 = 0;
    // What:     `for record in records.iter().rev()`. Walk backward so later records count first.
    // Why:      A record is replaced exactly when its key was already seen in the reverse walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const record of records.slice().reverse()) { ... }
    // ```
    for record in records.iter().rev() {
        match record {
            Record::Fact(fact) => {
                // What:     Insert this path into the set of later paths seen.
                // Why:      `insert` returns false when a later fact already had this path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (seenPaths.has(fact.path)) replaced += 1n; else seenPaths.add(fact.path);
                // ```
                if !seen_paths.insert(fact.path.as_slice()) {
                    replaced += 1;
                }
            }
            Record::ListeningState(_) => {
                // What:     Count every listening state after the last one as replaced.
                // Why:      The file keeps only the last track and place.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (seenState) replaced += 1n; else seenState = true;
                // ```
                if seen_state {
                    replaced += 1;
                } else {
                    seen_state = true;
                }
            }
        }
    }
    // What:     `rewrite_is_due_for_counts(records.len() as u64, replaced)`. Tail -> return.
    // Why:      Apply the one strictly-more-than-half rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rewriteIsDueForCounts(BigInt(records.length), replaced);
    // ```
    return rewrite_is_due_for_counts(records.len() as u64, replaced);
}
