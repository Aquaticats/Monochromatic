//! What:
//!  The row of a sidecar whose subject is itself a sidecar,
//!  followed to the file a row places.
//! Why:
//!  A sidecar may declare a sidecar in turn,
//!  so the chain is followed with a bound of eight and a circle is refused.
//!  The reading of one file's row is handed in as a callback so neither file imports the other.
//!  Captured from `native-source-folder-placement-the-row-of-a-subject-sidecar.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { theRowOfASubjectSidecar, theSubjectByTheCallersOrder } from './native-source-folder-placement-the-row-of-a-subject-sidecar.ts';
//! ```

/// Import placement records,
/// errors and callback types.
use crate::source_placement::{
    OneFilesPlacement,
    PlacementDataError,
    PlacementInputs,
    PlacementRowAnswer,
    SourceFile,
    TheCallersOrderForASubject,
    TheFolderAFileStandsIn,
    TheSubjectFilesRow,
};
/// Import the own-module row helper.
use crate::source_placement_the_row_of_a_files_own_module::{
    as_one_files_placement,
    row_by_its_own_module,
};
/// Import sorted sets for the followed chain.
use std::collections::BTreeSet;

/// The sidecars one chain of subjects may follow before the mover refuses it.
const MOST_SUBJECTS_IN_A_CHAIN: usize = 8;

/// The row a caller's own order names for a sidecar's subject,
/// when the caller handed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSubjectByTheCallersOrder({ ask, subject }: ...): { row?: PlacementRowAnswer }
/// ```
pub fn the_subject_by_the_callers_order(
    ask: Option<&TheCallersOrderForASubject<'_>>,
    subject: &SourceFile,
) -> Option<PlacementRowAnswer> {
    let ask_found: &TheCallersOrderForASubject<'_> = ask?;
    return ask_found(subject);
}

/// The row of a sidecar's subject when that subject is itself a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRowOfASubjectSidecar({ inputs, folder, files, file, subjectFile, own, followed, placeTheSubject, placeTheFile }: ...): OneFilesPlacement
/// ```
pub fn the_row_of_a_subject_sidecar(
    inputs: PlacementInputs<'_>,
    folder: &str,
    files: &[SourceFile],
    file: &SourceFile,
    subject_file: &SourceFile,
    own: &TheFolderAFileStandsIn,
    followed: &BTreeSet<String>,
    place_the_subject: Option<&TheCallersOrderForASubject<'_>>,
    place_the_file: &TheSubjectFilesRow<'_>,
) -> Result<OneFilesPlacement, PlacementDataError> {
    if followed.contains(&subject_file.module) {
        return Ok(OneFilesPlacement::Refusal(format!(
            "'{}' follows {}, whose chain of subjects runs in a circle: its subject cannot be followed to a place",
            file.path, subject_file.module
        )));
    }
    if followed.len() >= MOST_SUBJECTS_IN_A_CHAIN {
        return Ok(OneFilesPlacement::Refusal(format!(
            "'{}' follows a chain of subjects longer than {MOST_SUBJECTS_IN_A_CHAIN} sidecars, so its subject cannot be followed to a place",
            file.path
        )));
    }
    // The sidecars this chain has followed including the next subject.
    let mut chain: BTreeSet<String> = followed.clone();
    chain.insert(subject_file.module.clone());
    // The step's own row, or the rules that decide it.
    let placed: OneFilesPlacement =
        place_the_file(subject_file, Some(own), Some(&chain))?;
    match placed {
        OneFilesPlacement::ByItsOwnRules | OneFilesPlacement::SplitsInto(_) => {
            // The caller's own order for the end of the chain, when handed.
            let by_callers_order: Option<PlacementRowAnswer> =
                the_subject_by_the_callers_order(place_the_subject, subject_file);
            if let Some(row_answer) = by_callers_order {
                return Ok(OneFilesPlacement::Row(row_answer));
            }
            // The row the rules of the end subject's own module name.
            let row = row_by_its_own_module(inputs, folder, files, subject_file, own)?;
            return Ok(as_one_files_placement(row));
        }
        other => {
            return Ok(other);
        }
    }
}
