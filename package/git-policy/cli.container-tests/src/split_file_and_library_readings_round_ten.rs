//! What:
//!  Round ten of the crate split:
//!  step nine's `disposable-test-folders` library lift.
//! Why:
//!  The library has left the program crate when its manifest,
//!  source,
//!  placed files and program dependencies read lifted,
//!  and a lifted-library decision that cannot be read keeps the round not
//!  done beside the library's own reading.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-file-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundTen } from './the-crate-split-rounds-left-file-readings.ts';
//! ```

/// Import the lifted-library decision reader.
use crate::split_lifted_crate_names_lifted_libraries::lifted_libraries_reading_of;
/// Import the one-library sentence printer.
use crate::split_lifted_crate_names_sentences::one_library_sentence_of;
/// Import the lifted library readings and their input.
use crate::split_lifted_path_claims::{
    LiftedLibraryReadingsInput,
    lifted_library_readings_of,
};
/// Import the sentence conversion.
use crate::split_file_and_library_readings_sentence_readings::sentence_reading_of;
/// Import the round refusal type.
use crate::split_file_and_library_readings_error::SplitFileAndLibraryReadingsError;
/// Import the lifted crate names refusal for the unreachable missing-reading arm.
use crate::split_lifted_crate_names_error::LiftedCrateNamesError;
/// Import the shared reading records and constants.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    RoundReading,
    TEST_FOLDERS_LIBRARY,
    UNREAD_LIFT,
};
/// Import borrowed path type.
use std::path::Path;

/// What:
///  Round ten,
///  `refactor/git-policy-cli-split-test-folders-library`:
///  step nine's library lift.
/// Why:
///  Done means the test-folders library has left the program crate and the
///  plan's lifted-library list was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundTen({ root, sources });
/// ```
pub fn round_ten(
    root: &Path,
    sources: &CrateSources,
) -> Result<RoundReading, SplitFileAndLibraryReadingsError> {
    // The plan's own lifted-library list and its refusal when unread.
    let lists = lifted_libraries_reading_of(root);
    // The one library this round asks about.
    let libraries: [String; 1] = [TEST_FOLDERS_LIBRARY.to_string()];
    // The library's lift as the tree's facts answer it.
    let readings = lifted_library_readings_of(LiftedLibraryReadingsInput {
        root,
        sources,
        libraries: &libraries,
    })?;
    // The one reading this round took.
    let reading = match readings.first() {
        Some(found) => found,
        None => {
            return Err(SplitFileAndLibraryReadingsError::LiftedCrateNames(
                LiftedCrateNamesError::new(format!(
                    "no reading of {TEST_FOLDERS_LIBRARY} was taken"
                )),
            ));
        }
    };
    // The sentence fields this line prints.
    let sentence_input = sentence_reading_of(reading);
    // What the line says about the library's lift.
    let said: String = one_library_sentence_of(&sentence_input);
    // The reason, with the plan's refusal beside the library's sentence when unread.
    let reason_body: String = match &lists.problem {
        Some(problem) => format!("{said}, and no lift is known: {problem}"),
        None => said,
    };
    // Whether the library reads lifted and the plan's list was read.
    let done: bool = reading.lifted && lists.problem.is_none();
    return Ok(RoundReading {
        number: 10,
        round: "split-test-folders-library".to_string(),
        done,
        read: ReadReading {
            count: 1,
            noun: "entry".to_string(),
        },
        reason: format!("{reason_body}; {UNREAD_LIFT}"),
        tool_failure: None,
    });
}
