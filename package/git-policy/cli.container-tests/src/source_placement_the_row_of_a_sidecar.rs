//! What:
//!  The row one sidecar takes from its subject,
//!  with the sidecar's own file name.
//! Why:
//!  A subject of the sidecar's own folder is followed to its placement,
//!  a subject of another folder to its planning row,
//!  and a sidecar no subject places takes the rules of its own module.
//!  Captured from `native-source-folder-placement-the-row-of-a-sidecar.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { theRowOfASidecar } from './native-source-folder-placement-the-row-of-a-sidecar.ts';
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
/// Import the subject reader,
/// folder reader and index checks.
use crate::source_placement_reading_the_subject_of_a_sidecar::{
    SubjectAnswer,
    is_a_sidecar_that_follows_a_subject,
    subject_of,
};
/// Import the reader of the folder a file stands in.
///
/// What:
///     `the_folder_the_file_stands_in` reads the folder a file immediately belongs to
///     together with the target folders the data gives it;
///     its sibling `dirname_of` would not add the targets the data gives the folder.
/// Why:
///     a sidecar's subject is looked up among the files of the folder the sidecar stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theFolderTheFileStandsIn } from './native-source-folder-placement-reading-where-a-file-stands.ts';
/// ```
use crate::source_placement_reading_where_a_file_stands::the_folder_the_file_stands_in;
/// Import the test of whether a file is its folder's index.
///
/// What:
///     `is_index` answers whether a module name is exactly `mod`,
///     the Rust name for a folder's index file;
///     its sibling a path ending check would also match a child folder's `mod`.
/// Why:
///     a sidecar whose subject is the folder's index takes the index's placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isIndex } from './native-source-placement-the-names-of-a-file.ts';
/// ```
use crate::source_placement_the_names_of_a_file::is_index;
/// Import the two readers of a subject sidecar's row.
///
/// What:
///     `the_row_of_a_subject_sidecar` follows a subject that is itself a sidecar,
///     and `the_subject_by_the_callers_order` takes the row a caller's own order names;
///     their sibling recursing without a chain would follow a loop of sidecars forever.
/// Why:
///     a sidecar names another sidecar as its subject only while the chain is unbroken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theRowOfASubjectSidecar, theSubjectByTheCallersOrder } from './native-source-folder-placement-the-row-of-a-subject-sidecar.ts';
/// ```
use crate::source_placement_the_row_of_a_subject_sidecar::{
    the_row_of_a_subject_sidecar,
    the_subject_by_the_callers_order,
};
/// Import the reader that chooses an index file's target folder.
///
/// What:
///     `index_target_of` answers whether a folder's index goes to one target or splits;
///     its sibling reading one placement row would miss the several targets an index splits into.
/// Why:
///     a subject that is the folder's own index must be placed before the sidecar reads its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { indexTargetOf } from './native-source-placement-the-target-folders-of-an-index.ts';
/// ```
use crate::source_placement_the_target_folders_of_an_index::index_target_of;
/// Import sorted maps and sets for declarations and the chain.
use std::collections::BTreeMap;
/// Import the sorted set of subject names already followed.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     the chain of subjects a sidecar followed is looked up by module name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chain = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The placement a sidecar takes,
/// which is its subject's row with the sidecar's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRowOfASidecar({ inputs, folder, files, declarations, file, own, chain, placeTheSubject, placeTheFile }: ...): OneFilesPlacement
/// ```
pub fn the_row_of_a_sidecar(
    inputs: PlacementInputs<'_>,
    folder: &str,
    files: &[SourceFile],
    declarations: &BTreeMap<String, String>,
    file: &SourceFile,
    own: &TheFolderAFileStandsIn,
    chain: Option<&BTreeSet<String>>,
    place_the_subject: Option<&TheCallersOrderForASubject<'_>>,
    place_the_file: &TheSubjectFilesRow<'_>,
) -> Result<OneFilesPlacement, PlacementDataError> {
    // The sidecar's subject and how the reading found it.
    let subject: SubjectAnswer = subject_of(file, files, declarations);
    if let SubjectAnswer::Refusal(message) = &subject {
        return Ok(OneFilesPlacement::Refusal(message.clone()));
    }
    // The subject's file, when a folder file carries the named module.
    let subject_file: Option<&SourceFile> = match &subject {
        SubjectAnswer::Subject {
            module,
            ..
        } => {
            let mut found: Option<&SourceFile> = None;
            for candidate in files {
                if &candidate.module == module {
                    found = Some(candidate);
                    break;
                }
            }
            found
        }
        _ => None,
    };
    // The targets of the folder the subject stands in.
    let subject_own: Option<TheFolderAFileStandsIn> = subject_file
        .map(|found| return the_folder_the_file_stands_in(inputs.data, found, folder));
    // Whether the subject is the index of a folder with no one target folder.
    let subject_is_an_index_of_several: bool = match (subject_file, &subject_own) {
        (Some(found), Some(own_folder)) if is_index(&found.module) => {
            let target = index_target_of(
                inputs.data,
                inputs.decided,
                files,
                &own_folder.folder,
                &own_folder.targets,
                &found.text,
            )?;
            !target.found
        }
        _ => false,
    };
    // The placement row of a subject outside the folder, when the data holds one.
    let subject_row: Option<&crate::source_placement::PlacementRow> =
        match (&subject, subject_file) {
            (
                SubjectAnswer::Subject {
                    module,
                    ..
                },
                None,
            ) => inputs.data.placements.get(module),
            _ => None,
        };
    if let (
        SubjectAnswer::Subject {
            module,
            how,
        },
        Some(row),
    ) = (&subject, subject_row)
    {
        // Whether the sidecar's name is its subject's with `_tests` on it.
        let follows_the_name: bool = file.module == format!("{module}_tests");
        return Ok(OneFilesPlacement::Row(PlacementRowAnswer {
            row: crate::source_placement::PlacementRow {
                crate_name: row.crate_name.clone(),
                folder: row.folder.clone(),
                file: if follows_the_name {
                    format!("{}_tests", row.file)
                } else {
                    file.module.clone()
                },
            },
            rule: format!("the sidecar rule, which follows {module} ({how})"),
        }));
    }
    let own_targets_is_empty: bool = match &subject_own {
        Some(found) => found.targets.is_empty(),
        None => true,
    };
    if matches!(subject, SubjectAnswer::Nothing)
        || subject_file.is_none()
        || subject_own.is_none()
        || (subject_is_an_index_of_several && !own_targets_is_empty)
    {
        return Ok(OneFilesPlacement::ByItsOwnRules);
    }
    let subject_src: &SourceFile = match subject_file {
        Some(found) => found,
        None => return Ok(OneFilesPlacement::ByItsOwnRules),
    };
    // The sidecars this chain has followed so far.
    let followed: BTreeSet<String> = chain.cloned().unwrap_or_default();
    // The subject's placement, following a subject sidecar or the subject's file.
    let placed: OneFilesPlacement =
        if is_a_sidecar_that_follows_a_subject(subject_src) {
            the_row_of_a_subject_sidecar(
                inputs,
                folder,
                files,
                file,
                subject_src,
                own,
                &followed,
                place_the_subject,
                place_the_file,
            )?
        } else {
            let by_callers_order: Option<PlacementRowAnswer> =
                the_subject_by_the_callers_order(place_the_subject, subject_src);
            match by_callers_order {
                Some(row_answer) => OneFilesPlacement::Row(row_answer),
                None => {
                    // The subject as a non-sidecar file, placed by its own rules.
                    let mut subject_not_sidecar: SourceFile = subject_src.clone();
                    subject_not_sidecar.sidecar = false;
                    place_the_file(&subject_not_sidecar, None, None)?
                }
            }
        };
    let row_answer: PlacementRowAnswer = match placed {
        OneFilesPlacement::Refusal(message) => {
            return Ok(OneFilesPlacement::Refusal(message));
        }
        OneFilesPlacement::ByItsOwnRules | OneFilesPlacement::SplitsInto(_) => {
            return Ok(OneFilesPlacement::ByItsOwnRules);
        }
        OneFilesPlacement::Row(found) => found,
    };
    // The subject's module and finding sentence.
    let (subject_module, subject_how) = match &subject {
        SubjectAnswer::Subject {
            module,
            how,
        } => (module.clone(), how.clone()),
        _ => return Ok(OneFilesPlacement::ByItsOwnRules),
    };
    // Whether the sidecar's new name follows its subject's new name.
    let follows_the_name: bool = file.module == format!("{subject_module}_tests")
        && !is_index(&subject_src.module);
    return Ok(OneFilesPlacement::Row(PlacementRowAnswer {
        row: crate::source_placement::PlacementRow {
            crate_name: row_answer.row.crate_name,
            folder: row_answer.row.folder,
            file: if follows_the_name {
                format!("{}_tests", row_answer.row.file)
            } else {
                file.module.clone()
            },
        },
        rule: format!("the sidecar rule, which follows {subject_module} ({subject_how})"),
    }));
}
