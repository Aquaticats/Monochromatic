//! What:
//! The mounts read again where the pins are about to be judged.
//! Why:
//! The step that judges the pins starts long after the run does,
//! and a worktree removed in between would keep every nightly if the reading of the start still named its mount (issue 7267).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readTheMountsAgain(state: string | undefined, dryRun: boolean, alreadySaid: string[]): string[]
//! ```

/// Import the step that corrects the record and reads the mounts.
/// What:
///     A function of this package.
/// Why:
///     It asks the receipts of the Git wrapper and the forgetting rule about what is missing now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { correctTheRecordAndReadTheMounts } from '../lean_mounts.ts'
/// ```
use crate::lean_mounts::correct_the_record_and_read_the_mounts;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed path.
/// Why:
///     The state directory is only looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::Path;

/// What:
///     `pub(super) fn read_the_mounts_again` makes a new reading and answers the lines about it the run has not printed yet.
///     `&[String]` is a borrowed list.
/// Why:
///     A line that still holds would be printed twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheMountsAgain(state: string | undefined, dryRun: boolean, alreadySaid: string[]): string[]
/// ```
pub(super) fn read_the_mounts_again(
    state: Option<&Path>,
    dry_run: bool,
    already_said: &[String],
) -> Vec<String> {
    // What: `(mounts, mut found)` takes apart the pair; `mut` lets the list grow.
    // Why: the notes of the new reading belong with the lines of its correction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mounts, found] = correctTheRecordAndReadTheMounts(state, dryRun)
    // ```
    let (mounts, mut found) = correct_the_record_and_read_the_mounts(state, dry_run);
    // `extend` appends every line of another list.
    found.extend(mounts.reading_notes());
    // What: `Vec::new()` is an empty list, and `for` moves each line out of `found`.
    // Why: only a new line is kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found.filter((line) => !alreadySaid.includes(line))
    // ```
    let mut new_lines: Vec<String> = Vec::new();
    for line in found {
        if !already_said.contains(&line) {
            new_lines.push(line);
        }
    }
    // The tail `new_lines` is the answer.
    return new_lines;
}
