//! What:
//!  Round eleven of the crate split:
//!  step ten's library lifts,
//!  read out of the plan's lifted-library decision and the package folders it
//!  names.
//! Why:
//!  The decision is a goal and never a status,
//!  so the reading compares the tree with it and prints how far each lift has
//!  come.
//!  A decision that cannot be read is named and keeps the round not done.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-library-and-folder-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundEleven } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
//! ```

/// Import the lifted-library decision reader.
use crate::split_lifted_crate_names_lifted_libraries::lifted_libraries_reading_of;
/// Import the every-library sentence printer.
use crate::split_lifted_crate_names_sentences::every_library_sentence_of;
/// Import the lifted library readings and their input.
use crate::split_lifted_path_claims::{
    LiftedLibraryReadingsInput,
    lifted_library_readings_of,
};
/// Import the sentence conversion.
use crate::split_file_and_library_readings_sentence_readings::sentence_readings_of;
/// Import the round refusal type.
use crate::split_file_and_library_readings_error::SplitFileAndLibraryReadingsError;
/// Import the shared reading records and constants.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    RoundReading,
    UNREAD_LIFT,
};
/// Import borrowed path type.
use std::path::Path;

/// What:
///  Round eleven,
///  `refactor/git-policy-cli-split-lift-<library>`:
///  step ten's lifts.
/// Why:
///  Done means every library the plan lifts reads lifted and at least one
///  library was asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundEleven({ root, sources });
/// ```
pub fn round_eleven(
    root: &Path,
    sources: &CrateSources,
) -> Result<RoundReading, SplitFileAndLibraryReadingsError> {
    // The plan's own lifted-library decision.
    let decision = lifted_libraries_reading_of(root);
    if let Some(problem) = decision.problem {
        return Ok(RoundReading {
            number: 11,
            round: "split-lift-<library>".to_string(),
            done: false,
            read: ReadReading {
                count: 1,
                noun: "entry".to_string(),
            },
            reason: format!("no lift is known: {problem}"),
            tool_failure: None,
        });
    }
    // The libraries the plan lifts, in the order it lifts them.
    let libraries = decision.lifted;
    // One reading per library the plan lifts.
    let readings = lifted_library_readings_of(LiftedLibraryReadingsInput {
        root,
        sources,
        libraries: libraries.as_slice(),
    })?;
    // How many libraries have not left the program crate.
    let absent: usize = readings
        .iter()
        .filter(|reading| return !reading.lifted)
        .count();
    // The sentence fields for every library reading.
    let sentences = sentence_readings_of(readings.as_slice());
    // What the round says about the libraries or its empty list.
    let reason_body: String = if readings.is_empty() {
        "the plan lifts no library, so nothing proves a lift".to_string()
    } else {
        every_library_sentence_of(sentences.as_slice())
    };
    // Whether every library reads lifted and there was one to ask about.
    let done: bool = absent == 0 && !readings.is_empty();
    return Ok(RoundReading {
        number: 11,
        round: "split-lift-<library>".to_string(),
        done,
        read: ReadReading {
            count: readings.len(),
            noun: "entries".to_string(),
        },
        reason: format!("{reason_body}; {UNREAD_LIFT}"),
        tool_failure: None,
    });
}
