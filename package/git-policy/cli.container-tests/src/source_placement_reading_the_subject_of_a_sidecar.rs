//! What:
//!  The file one sidecar follows,
//!  read from `#[path]`,
//!  the folder's index and its own name.
//! Why:
//!  A `#[path]` line of a file in the sidecar's folder names its subject first,
//!  then a `mod` line of the folder's index at the index's own level,
//!  and then the longest module name the sidecar begins.
//!  Two declarers and a body-local `mod` line are refused rather than guessed.
//!  Captured from `native-source-folder-placement-reading-the-subject-of-a-sidecar.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { subjectOf } from './native-source-folder-placement-reading-the-subject-of-a-sidecar.ts';
//! ```

/// Import the source file record and directory helper.
use crate::source_placement::SourceFile;
/// Import the reader of the module names one index declares.
///
/// What:
///     `mod_lines_of_an_index` answers which module names an index declares beside itself
///     and which only a body inside it declares;
///     its sibling a plain text search would take a `mod` inside a function body for a declaration.
/// Why:
///     a body-local `mod` line must be refused as a sidecar's subject rather than guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { modLinesOfAnIndex } from './native-source-folder-placement-reading-the-mod-lines-of-an-index.ts';
/// ```
use crate::source_placement_reading_the_mod_lines_of_an_index::mod_lines_of_an_index;
/// Import the directory part of a forward-slash path.
///
/// What:
///     `dirname_of` returns the folder part of a path,
///     `.` when the path has no separator;
///     its sibling in the standard library returns a `Path` instead of the forward-slash text.
/// Why:
///     a sidecar's subject is looked for in the folder the sidecar's path spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname } from 'node:path';
/// ```
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import the two file-name predicates used here.
///
/// What:
///     `module_of_file` is the module name a file's own path gives it,
///     and `is_index` tells that name is the folder's `mod`;
///     their sibling a path comparison would miss the `path` attribute names.
/// Why:
///     the subject reader matches a candidate file by module name
///     and treats only the folder's index as the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isIndex, moduleOfFile } from './native-source-placement-the-names-of-a-file.ts';
/// ```
use crate::source_placement_the_names_of_a_file::{
    is_index,
    module_of_file,
};
/// Import sorted maps for declarations.
use std::collections::BTreeMap;

/// The answer of looking for a sidecar's subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SubjectAnswer = { module: string; how: string } | { refusal: string } | NOTHING_DECLARES_THE_SIDECAR;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectAnswer {
    /// The subject module and the sentence saying how it was found.
    Subject {
        /// The subject module's name.
        module: String,
        /// The sentence naming the declaring place.
        how: String,
    },
    /// The sentence refusing a sidecar that cannot be placed by a subject.
    Refusal(
        /// The refusal sentence naming the two declarers or the body-local `mod` line.
        String,
    ),
    /// No place of the tree declares the sidecar.
    Nothing,
}

/// The index of one sidecar's own folder,
/// when the folder holds one.
fn the_index_of_the_folder<'a>(
    files: &'a [SourceFile],
    sidecar: &SourceFile,
) -> Option<&'a SourceFile> {
    // The sidecar's own folder.
    let folder: String = dirname_of(&sidecar.path);
    for candidate in files {
        if !is_index(&candidate.module) {
            continue;
        }
        if dirname_of(&candidate.path) == folder {
            return Some(candidate);
        }
    }
    return None;
}

/// The subject named by a `mod` line at the folder index's own level.
fn the_index_that_declares_it(
    files: &[SourceFile],
    sidecar: &SourceFile,
) -> SubjectAnswer {
    // The index of the sidecar's own folder.
    let index: &SourceFile = match the_index_of_the_folder(files, sidecar) {
        Some(found) => found,
        None => return SubjectAnswer::Nothing,
    };
    // The names the index declares beside it.
    let (declared, _) = mod_lines_of_an_index(&index.text);
    if !declared.contains(&sidecar.module) {
        return SubjectAnswer::Nothing;
    }
    return SubjectAnswer::Subject {
        module: index.module.clone(),
        how: format!("its `mod` line in {}", index.path),
    };
}

/// The refusal when only a body of the folder index names the sidecar.
fn the_body_of_the_index_that_names_it(
    files: &[SourceFile],
    sidecar: &SourceFile,
) -> SubjectAnswer {
    // The index of the sidecar's own folder.
    let index: &SourceFile = match the_index_of_the_folder(files, sidecar) {
        Some(found) => found,
        None => return SubjectAnswer::Nothing,
    };
    // The names only a body of that index's text declares.
    let (_, inside_body) = mod_lines_of_an_index(&index.text);
    if !inside_body.contains(&sidecar.module) {
        return SubjectAnswer::Nothing;
    }
    return SubjectAnswer::Refusal(format!(
        "'{}' is named by a `mod` line that stands inside a body of {}, which declares a file of that body and no file of the folder beside the index, so no line declares its subject",
        sidecar.path, index.path
    ));
}

/// The subject module of one sidecar and how the reading found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subjectOf({ sidecar, files, declarations }: ...): SubjectAnswer
/// ```
pub fn subject_of(
    sidecar: &SourceFile,
    files: &[SourceFile],
    declarations: &BTreeMap<String, String>,
) -> SubjectAnswer {
    // The files whose `#[path]` lines declare this sidecar.
    let declaring: &Vec<String> = &sidecar.declared_by;
    if declaring.len() > 1 {
        return SubjectAnswer::Refusal(format!(
            "'{}' is declared by more than one file's `#[path]` line ({}), so the reading cannot say which of them it follows",
            sidecar.path,
            declaring.join(", ")
        ));
    }
    // The one file whose `#[path]` line declares this sidecar.
    let own_name: String = format!("{}.rs", sidecar.module);
    let declared: Option<String> = match declarations.get(&own_name) {
        Some(found) => Some(found.clone()),
        None => {
            let suffix: String = format!("/{own_name}");
            let mut found: Option<String> = None;
            for (declared_name, declaring_file) in declarations {
                if declared_name.ends_with(&suffix) {
                    found = Some(declaring_file.clone());
                    break;
                }
            }
            found
        }
    };
    if let Some(declared_file) = declared {
        return SubjectAnswer::Subject {
            module: module_of_file(&declared_file),
            how: format!("its `#[path]` line in {declared_file}"),
        };
    }
    // The sentence a `mod` line of the sidecar's folder index gives.
    let by_index: SubjectAnswer = the_index_that_declares_it(files, sidecar);
    if by_index != SubjectAnswer::Nothing {
        return by_index;
    }
    // The sidecar's own module name, compared with each folder module name.
    let own: &str = &sidecar.module;
    // The modules of the folder whose names this sidecar begins.
    let mut beginnings: Vec<&SourceFile> = Vec::new();
    for candidate in files {
        if candidate.sidecar {
            continue;
        }
        if own.starts_with(&format!("{}_", candidate.module)) {
            beginnings.push(candidate);
        }
    }
    beginnings.sort_by(|left, right| return right.module.len().cmp(&left.module.len()));
    if let Some(named) = beginnings.first() {
        return SubjectAnswer::Subject {
            module: named.module.clone(),
            how: format!("its name, which begins with {}", named.module),
        };
    }
    // The refusal for a sidecar whose only `mod` line stands inside a body.
    let from_a_body: SubjectAnswer = the_body_of_the_index_that_names_it(files, sidecar);
    if from_a_body != SubjectAnswer::Nothing {
        return from_a_body;
    }
    return SubjectAnswer::Nothing;
}

/// Whether a file follows a subject of its own,
/// which a test target root does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isASidecarThatFollowsASubject({ file }: { file: SourceFile }): boolean { return file.sidecar && !file.testTarget; }
/// ```
pub fn is_a_sidecar_that_follows_a_subject(file: &SourceFile) -> bool {
    if !file.sidecar {
        return false;
    }
    return !file.test_target;
}
