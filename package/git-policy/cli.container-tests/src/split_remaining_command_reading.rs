//! What:
//!  The whole reading of the crate split's thirteen rounds from one tree,
//!  in the plan's own order.
//! Why:
//!  Each round is asked of the reader that owns it,
//!  and one predicate that cannot read the tree answers a red reading naming
//!  what it refused,
//!  so the refusal of one round never ends the other twelve.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-predicates.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // readEveryRound({ root })
//! ```

/// Import the shared reading records,
/// source walk and guard.
use crate::split_placement_inputs::{
    CrateSources,
    ReadingContext,
    ReadingThrown,
    RoundReading,
    SplitPlacementInputsError,
    guarded,
    read_crate_sources,
};
/// Import round two and its linter runner seam.
use crate::split_scan_and_linter_rounds::{
    LinterRunner,
    SharedLinterRunner,
    round_four,
    round_two_with_runner,
};
/// Import rounds one,
/// six and twelve.
use crate::split_library_source_rounds::{
    round_one,
    round_six,
    round_twelve,
};
/// Import round eight.
use crate::split_printed_manifest_names_round_eight::round_eight;
/// Import rounds three,
/// nine,
/// ten and eleven.
use crate::split_file_and_library_readings::{
    round_eleven,
    round_nine,
    round_ten,
    round_three,
};
/// Import round five.
use crate::split_round_five::round_five;
/// Import round seven.
use crate::split_sidecar_positions::round_seven;
/// Import round thirteen.
use crate::split_program_dependencies::round_thirteen;
/// Import the source record and reading conversions.
use crate::split_remaining_command_reading_types::{
    repair_sources_of,
    shared_round_reading,
};

/// What:
///  How many rounds the order holds,
///  which a count of them is taken against.
/// Why:
///  The command and its summary line count against the plan's thirteen rounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ROUNDS_IN_THE_ORDER = 13;
/// ```
pub const ROUNDS_IN_THE_ORDER: usize = 13;

// Turn one predicate's typed refusal into the shared red reading.
fn guarded_result<Error>(
    number: usize,
    round: &str,
    result: Result<RoundReading, Error>,
) -> RoundReading {
    return guarded(number, round, move || {
        return match result {
            Ok(found) => Ok(found),
            Err(_error) => Err(ReadingThrown::Error),
        };
    });
}

/// What:
///  Read every round of the split's order from one tree,
///  in the order the plan gives them.
/// Why:
///  This is the production entry point the command calls,
///  with the shared supervisor as round two's linter runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readEveryRound(context): Promise<readonly RoundReading[]>
/// ```
pub fn read_every_round(
    context: &ReadingContext,
) -> Result<Vec<RoundReading>, SplitPlacementInputsError> {
    return read_every_round_with_runner(context, &SharedLinterRunner);
}

/// What:
///  Read every round with an injected linter runner.
/// Why:
///  The same reading serves the shared supervisor and a captured linter
///  response without starting a host program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readEveryRound(context, runner): Promise<readonly RoundReading[]>
/// ```
pub fn read_every_round_with_runner(
    context: &ReadingContext,
    runner: &dyn LinterRunner,
) -> Result<Vec<RoundReading>, SplitPlacementInputsError> {
    // The crate's sources, read once for every predicate that walks the code.
    let sources: CrateSources = read_crate_sources(context)?;
    // The same walk in round eight's record shape.
    let repair_sources = repair_sources_of(&sources);
    // The repository root the rounds read against.
    let root = context.root.as_path();
    // Round one reads declarations of the named step two changes.
    let reading1: RoundReading = guarded(1, "split-single-item-moves", || {
        return Ok(round_one(&sources));
    });
    // Round two asks the linter through the injected runner.
    let reading2: RoundReading = guarded(2, "split-oversized-files", || {
        return match round_two_with_runner(context, &sources, runner) {
            Ok(found) => Ok(found),
            Err(_error) => Err(ReadingThrown::Error),
        };
    });
    // Round three reads the file-loop allow lists.
    let reading3: RoundReading = guarded_result(3, "split-loop-breaks", round_three(root));
    // Round four reads the five call shapes.
    let reading4: RoundReading = guarded(4, "split-call-changes", || {
        return Ok(round_four(&sources));
    });
    // Round five reads whether each lifted library stands alone.
    let reading5: RoundReading = guarded_result(
        5,
        "split-libraries-stand-alone",
        round_five(context, &sources),
    );
    // Round six reads re-exports outside index files.
    let reading6: RoundReading =
        guarded_result(6, "split-flat-re-exports", round_six(context, &sources));
    // Round seven reads placements, sidecars and old index files.
    let reading7: RoundReading = guarded_result(
        7,
        "split-group-into-folders",
        round_seven(context, &sources),
    );
    // Round eight reads the copied byte tests in its own source record.
    let reading8: RoundReading = guarded(8, "split-byte-tests", || {
        return match round_eight(root, &repair_sources) {
            Ok(found) => Ok(shared_round_reading(found)),
            Err(_error) => Err(ReadingThrown::Error),
        };
    });
    // Round nine reads the folder-rule allow lists.
    let reading9: RoundReading = guarded_result(
        9,
        "split-folder-lists-and-links",
        round_nine(root),
    );
    // Round ten reads the test-folders library's lift.
    let reading10: RoundReading = guarded_result(
        10,
        "split-test-folders-library",
        round_ten(root, &sources),
    );
    // Round eleven reads every lifted library.
    let reading11: RoundReading =
        guarded_result(11, "split-lift-<library>", round_eleven(root, &sources));
    // Round twelve reads the unbounded wait ledger.
    let reading12: RoundReading = guarded_result(
        12,
        "split-test-waits-<folder>",
        round_twelve(context, &sources),
    );
    // Round thirteen reads the program's manifest leftovers.
    let reading13: RoundReading = guarded_result(
        13,
        "split-program-leftovers",
        round_thirteen(context, Some(&sources)),
    );
    return Ok(vec![
        reading1, reading2, reading3, reading4, reading5, reading6, reading7,
        reading8, reading9, reading10, reading11, reading12, reading13,
    ]);
}
