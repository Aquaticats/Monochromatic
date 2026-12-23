//! What:
//!  The files one folder keeps when a move takes some of them away,
//!  with its sidecars and the placement every staying file keeps.
//! Why:
//!  A move keyed by file leaves its folder's other files and index standing,
//!  and a file that already stands at its row's path moves nowhere.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-files-a-folder-keeps.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { theFilesAFolderKeeps, theSidecarsThatFollow } from './native-source-folder-move-the-files-a-folder-keeps.ts';
//! ```

/// Import serialization support for the leaving records.
use serde::Serialize;
/// Import the placement answer,
/// file placement and source file records.
use crate::source_placement::FilePlacement;
/// What:
///  `PlacementAnswer` is every placement one read answered.
///  Its sibling `SourceFile` is one source file the walk read.
/// Why:
///  which files stay behind is read from the answer's placements of one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: PlacementAnswer = readPlacement(...);
/// ```
use crate::source_placement::PlacementAnswer;
/// What:
///  `SourceFile` is one Rust source file of a source folder,
///  with its path,
///  text and declared modules.
///  Its sibling `FilePlacement` is where the rules send that file.
/// Why:
///  the sidecar walk follows the source files standing beside the moved one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file: SourceFile = tree.files[0];
/// ```
use crate::source_placement::SourceFile;
/// Import the no-files-kept sentinel value and type.
use crate::source_move_model_constants::NoFilesKept;
/// What:
///  `NO_FILES_KEPT` is the sentinel value a folder that keeps no file standing answers with.
///  Its sibling `NoFilesKept` is the type that makes that sentinel distinct from a file list.
/// Why:
///  a folder whose every file leaves is told apart from one that keeps some files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const none = NO_FILES_KEPT;
/// ```
use crate::source_move_model_constants::NO_FILES_KEPT;
/// Import the Node dirname and last-segment helpers.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// What:
///  `last_segment` is the final slash-separated segment of one path.
///  Its sibling `dirname_of` is the folder part of that path instead.
/// Why:
///  the sidecar walk matches sidecar file names by their last segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = path.slice(path.lastIndexOf('/') + 1);
/// ```
use crate::source_move_model_path_of_each_move::last_segment;
/// Import the sidecar module name and test-target facts from each file record.
use std::collections::BTreeSet;

/// What:
///  Which files leave one folder,
///  and every file that stays beside them.
/// Why:
///  A file move reads each file's row where the file stands now,
///  so a row that changed carries the file again while a file already at its target moves nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFilesLeaving = { folder; folderName; sources; modules; theFolderGoes; everyPlacement };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TheFilesLeaving {
    /// The folder the files leave,
    /// as its path under `src/`.
    pub folder: String,
    /// The folder's own name,
    /// which a path naming the folder spells.
    pub folder_name: String,
    /// Each file that leaves,
    /// as its path under `src/`.
    pub sources: Vec<String>,
    /// Each module that leaves,
    /// in the walk's order.
    pub modules: Vec<String>,
    /// Whether every file leaves,
    /// so the folder itself goes with its index.
    pub the_folder_goes: bool,
    /// Every file of the folder placed beside the leaving files.
    pub every_placement: Vec<FilePlacement>,
}

/// What:
///  What placing the files one folder leaves answered.
/// Why:
///  The move reports the leaving placements and the files that stay beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesLeavingAnswer = { answer: PlacementAnswer; leaving: TheFilesLeaving };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilesLeavingAnswer {
    /// What the move places:
    /// the leaving files and a going folder's index.
    pub answer: PlacementAnswer,
    /// Which files leave and every file placed beside them.
    pub leaving: TheFilesLeaving,
}

/// What:
///  The result of reading which files one folder keeps.
/// Why:
///  A folder whose every file leaves or whose files all stay is told apart
///  from a folder that keeps some files standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFilesKept = TheFilesLeaving | typeof NO_FILES_KEPT;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TheFilesKept {
    /// Some files leave and some stay where they stand.
    Files(
        /// The files that leave and every file that stays beside them,
        /// which the move reads to place the staying ones.
        TheFilesLeaving,
    ),
    /// No file stands behind while another leaves.
    NoFilesKept(
        /// The sentinel making "no file stays" distinct from an empty file list.
        NoFilesKept,
    ),
}

/// The inputs of the sidecar-chain walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarsInput = { files: readonly SourceFile[]; subject: SourceFile; followed?: ReadonlySet<string> };
/// ```
pub struct SidecarsInput<'a> {
    /// The folder's files,
    /// each as the placement data reads it.
    pub files: &'a [SourceFile],
    /// The file whose sidecars are looked for.
    pub subject: &'a SourceFile,
    /// The sidecars a chain has already followed.
    pub followed: &'a BTreeSet<String>,
}

/// What:
///  Every sidecar that follows one file,
///  and every sidecar that follows those in turn.
/// Why:
///  A move keyed by a file takes its sidecars with it,
///  by `_tests` name or by a `#[path]` declaration of the subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSidecarsThatFollow({ files, subject, followed }: SidecarsInput): readonly string[]
/// ```
pub fn the_sidecars_that_follow(input: &SidecarsInput<'_>) -> Vec<String> {
    // Paths of every sidecar the walk answered, in depth-first order.
    let mut answered: Vec<String> = Vec::new();
    // Work stack entries carry a subject, the followed set its caller had,
    // and whether this subject is an answer to emit before looking deeper.
    let mut stack: Vec<(&SourceFile, BTreeSet<String>, bool)> = Vec::new();
    stack.push((input.subject, input.followed.clone(), false));
    while let Some((current, prior_followed, emit)) = stack.pop() {
        if emit {
            answered.push(current.path.clone());
        }
        // Every sidecar the chain has followed, this subject among them.
        let mut here: BTreeSet<String> = prior_followed;
        here.insert(current.path.clone());
        // The sidecars that follow this subject, in file order.
        let mut matches: Vec<&SourceFile> = Vec::new();
        for file in input.files {
            if here.contains(&file.path) {
                continue;
            }
            if !file.sidecar || file.test_target {
                continue;
            }
            // The sidecar's name is its subject's with `_tests` on it.
            let by_name: bool = file.module == format!("{}_tests", current.module);
            // Or the subject declares it through a `#[path]` line.
            let by_declaration: bool = file.declared_by.contains(&current.path);
            if by_name || by_declaration {
                matches.push(file);
            }
        }
        for file in matches.into_iter().rev() {
            stack.push((file, here.clone(), true));
        }
    }
    return answered;
}

/// What:
///  One staying file placed at the path it already stands at.
/// Why:
///  A rewrite of a sibling's path reads the staying file's placement too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stayingPlacement({ file, sourceRoot, programCrate }): FilePlacement
/// ```
pub fn staying_placement(
    file: &SourceFile,
    source_root: &str,
    program_crate: &str,
) -> FilePlacement {
    // The folder the file stands in, as its path under `src/`.
    let folder_path: String = dirname_of(file.path.as_str());
    // The folder's path without the source root's own level.
    let below_the_root: String = if folder_path == source_root {
        String::new()
    } else if source_root.is_empty()
        || !folder_path.starts_with(format!("{source_root}/").as_str())
    {
        folder_path.clone()
    } else {
        folder_path[source_root.len() + 1..].to_string()
    };
    return FilePlacement {
        source: file.path.clone(),
        module: file.module.clone(),
        target: file.path.clone(),
        target_module: file.module.clone(),
        target_folder: last_segment(folder_path.as_str()),
        module_path: below_the_root.replace('/', "::"),
        shelf: None,
        crate_name: program_crate.to_string(),
        rule: "the file stays in its folder".to_string(),
    };
}

/// What:
///  The files one folder keeps when a move takes some of them away.
/// Why:
///  A folder whose files all leave goes with its index,
///  while a folder with one staying file keeps its index and links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFilesAFolderKeeps({ answer, sourceFolder }): TheFilesLeaving | typeof NO_FILES_KEPT
/// ```
pub fn the_files_a_folder_keeps(
    answer: &PlacementAnswer,
    source_folder: &str,
) -> TheFilesKept {
    // The placements of the files that end somewhere else.
    let leaving: Vec<&FilePlacement> = answer
        .placements
        .iter()
        .filter(|placement| return placement.source != placement.target)
        .collect();
    // Whether any file stays where it stands.
    let stays: bool = answer
        .placements
        .iter()
        .any(|placement| return placement.source == placement.target);
    if !stays || leaving.is_empty() {
        return TheFilesKept::NoFilesKept(NO_FILES_KEPT);
    }
    // Each leaving file's source path.
    let mut sources: Vec<String> = Vec::new();
    // Each leaving file's module name.
    let mut modules: Vec<String> = Vec::new();
    for placement in leaving {
        sources.push(placement.source.clone());
        modules.push(placement.module.clone());
    }
    return TheFilesKept::Files(TheFilesLeaving {
        folder: source_folder.to_string(),
        folder_name: last_segment(source_folder),
        sources,
        modules,
        the_folder_goes: false,
        every_placement: answer.placements.clone(),
    });
}
