//! What:
//!  The walk over the folders of one sweep:
//!  one folder at a time,
//!  in the plan's order,
//!  ending at the first refusal or failed check.
//! Why:
//!  A folder's move is whole or undone,
//!  so the walk leaves every finished folder committed and every folder it did not start untouched.
//!  Captured from `native-move-every-source-folder-walking-the-folders.ts`.

/// Import the layout names.
use crate::source_move_sweep_boundary::{
    LayoutNames,
    MoveCall,
};
/// Import the refusal classification.
use crate::source_move_sweep_failure::{
    CaughtRefusal,
    SweepFailure,
    refusal_of,
};
/// Import the already-at-target reader.
use crate::source_move_sweep_folders_placed::already_at_its_target;
/// Import the sweep options.
use crate::source_move_sweep_options::SweepWords;
/// Import the path existence probe.
use crate::source_move_sweep_paths::stands_at;
/// Import the placement answer record.
use crate::source_placement::PlacementAnswer;
/// Import paths for the crate root.
use std::path::Path;

/// One folder this run attempted,
/// with the report its move answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptedFolder = { readonly folder: string; readonly report: MoveReport };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptedFolder<R> {
    /// The folder's path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt.folder
    /// ```
    pub folder: String,
    /// What the move answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt.report
    /// ```
    pub report: R,
}

/// One folder a run found already at its target,
/// with its placed file count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AFolderAtItsTarget = { readonly folder: string; readonly files: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AFolderAtItsTarget {
    /// The folder's path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// atTarget.folder
    /// ```
    pub folder: String,
    /// How many files the data places for the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// atTarget.files
    /// ```
    pub files: usize,
}

/// One folder a run records,
/// with the sentence that recorded it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStop = { readonly folder: string; readonly message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheStop {
    /// The folder's path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stop.folder
    /// ```
    pub folder: String,
    /// The refusal sentence the data or the move gave.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stop.message
    /// ```
    pub message: String,
}

/// What one folder's attempt answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'absent' } | { kind: 'already'; files: number } | { kind: 'refused'; message: string } | { kind: 'moved'; report: MoveReport }
/// ```
enum AttemptOutcome<R> {
    /// No folder of the order stands at this path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'absent' }
    /// ```
    Absent,
    /// Every file the data places already stands at its target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'already', files }
    /// ```
    Already {
        /// The placed file count.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// files
        /// ```
        files: usize,
    },
    /// The data or the move refused the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'refused', message }
    /// ```
    Refused {
        /// The refusal sentence.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// message
        /// ```
        message: String,
    },
    /// The move placed the folder's files and answered its report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'moved', report }
    /// ```
    Moved {
        /// What the move answered.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// report
        /// ```
        report: R,
    },
}

/// What the walk over the folders of one run left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWalkOfOneRun = { attempted; already; left; missing; stops; refusedFolders };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkOfOneRun<R> {
    /// Every folder this run moved.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk.attempted
    /// ```
    pub attempted: Vec<AttemptedFolder<R>>,
    /// Every folder found already at its target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk.already
    /// ```
    pub already: Vec<AFolderAtItsTarget>,
    /// The folders no move of this run reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk.left
    /// ```
    pub left: Vec<String>,
    /// The folders the data names that this crate does not hold.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk.missing
    /// ```
    pub missing: Vec<String>,
    /// The folders a real run stopped at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk.stops
    /// ```
    pub stops: Vec<TheStop>,
    /// The folders a dry run refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk.refusedFolders
    /// ```
    pub refused_folders: Vec<TheStop>,
}

/// The body of one folder's attempt before refusal classification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function attemptOneFolder({ folder, options, layout, moveOptions })
/// ```
fn attempt_body<R>(
    words: &SweepWords,
    layout: &LayoutNames,
    folder: &str,
    refuse_dirty_tree: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
        &str,
    ) -> Result<(), SweepFailure>,
    read_placement: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
    ) -> Result<PlacementAnswer, SweepFailure>,
    move_source_folder: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
    ) -> Result<R, SweepFailure>,
) -> Result<AttemptOutcome<R>, SweepFailure> {
    // The commit message this folder's move is given.
    let message: String = format!(
        "{}({}): the source folder '{}' moves into the folders the placement data names",
        words.message_prefix, layout.program_crate, folder
    );
    // The narrow move call the callbacks receive.
    let call = MoveCall {
        crate_root: words.crate_root.as_str(),
        repository_root: words.repository_root.as_str(),
        source_folder: folder,
        files: None,
        data_path: words.data.as_str(),
        decided_path: words.decided.as_str(),
        target_tree_files_path: words.target_tree_files.as_str(),
        dry_run: words.dry_run,
        check_command: words.check_command.as_deref(),
        message: Some(message.as_str()),
        lifts_path: words.lifts.as_deref(),
        group_path: words.group.as_deref(),
        beside_the_crate: words.beside_the_crate.as_slice(),
    };
    refuse_dirty_tree(&call, &layout.source_folder)?;
    // What the data places for this folder.
    let answer: PlacementAnswer = read_placement(&call)?;
    // The files the data places for this folder.
    let placed_count: usize = answer.placements.len();
    // Whether every placed file already stands at its target.
    let at_target: bool = already_at_its_target(
        Path::new(&words.crate_root),
        &answer,
    )
    .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    if at_target {
        return Ok(AttemptOutcome::Already {
            files: placed_count,
        });
    }
    // What the move answered.
    let report: R = move_source_folder(&call)?;
    return Ok(AttemptOutcome::Moved {
        report,
    });
}

/// Attempts one folder and reads every failure as a refusal or another caller's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function attemptOneFolder(...) { if (!await standsAt(...)) return { kind: 'absent' }; try { ... } catch (error) { const refusal = refusalOf({ error }); if (refusal.kind === 'not-a-refusal') throw error; return { kind: 'refused', message: refusal.message }; } }
/// ```
fn attempt_one_folder<R>(
    words: &SweepWords,
    layout: &LayoutNames,
    folder: &str,
    refuse_dirty_tree: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
        &str,
    ) -> Result<(), SweepFailure>,
    read_placement: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
    ) -> Result<PlacementAnswer, SweepFailure>,
    move_source_folder: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
    ) -> Result<R, SweepFailure>,
) -> Result<AttemptOutcome<R>, SweepFailure> {
    // The folder's path under the crate's `src/`.
    let folder_path = Path::new(&words.crate_root).join("src").join(folder);
    // Whether the folder stands in this crate at all.
    let stands: bool =
        stands_at(&folder_path).map_err(|error| return SweepFailure::Other(error.to_string()))?;
    if !stands {
        return Ok(AttemptOutcome::Absent);
    }
    // The attempt's result before refusal classification.
    let result: Result<AttemptOutcome<R>, SweepFailure> = attempt_body(
        words,
        layout,
        folder,
        refuse_dirty_tree,
        read_placement,
        move_source_folder,
    );
    return match result {
        Ok(outcome) => Ok(outcome),
        Err(error) => match refusal_of(&error) {
            CaughtRefusal::Refused {
                message,
            } => Ok(AttemptOutcome::Refused {
                message,
            }),
            CaughtRefusal::NotARefusal => Err(error),
        },
    };
}

/// Walks the folders in the plan's order,
/// one move at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function walkTheFolders({ options, layout, ordered }): Promise<TheWalkOfOneRun>
/// ```
pub fn walk_the_folders<R>(
    words: &SweepWords,
    layout: &LayoutNames,
    ordered: &[String],
    refuse_dirty_tree: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
        &str,
    ) -> Result<(), SweepFailure>,
    read_placement: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
    ) -> Result<PlacementAnswer, SweepFailure>,
    move_source_folder: &mut dyn for<'r> FnMut(
        &MoveCall<'r>,
    ) -> Result<R, SweepFailure>,
) -> Result<WalkOfOneRun<R>, SweepFailure> {
    // The folders the data names that this crate does not hold.
    let mut missing: Vec<String> = Vec::new();
    // The folders a dry run read and refused.
    let mut refused_folders: Vec<TheStop> = Vec::new();
    // The folder that ended the run, if one did.
    let mut stops: Vec<TheStop> = Vec::new();
    // Every folder this run moved.
    let mut attempted: Vec<AttemptedFolder<R>> = Vec::new();
    // Every folder this run found already at its target.
    let mut already: Vec<AFolderAtItsTarget> = Vec::new();
    // The folders no move of this run reached.
    let mut left: Vec<String> = ordered.to_vec();
    for folder in ordered {
        // What this folder's attempt answered.
        let outcome: AttemptOutcome<R> = attempt_one_folder(
            words,
            layout,
            folder,
            refuse_dirty_tree,
            read_placement,
            move_source_folder,
        )?;
        match outcome {
            AttemptOutcome::Refused {
                message,
            } => {
                if !words.dry_run {
                    stops.push(TheStop {
                        folder: folder.clone(),
                        message,
                    });
                    break;
                }
                refused_folders.push(TheStop {
                    folder: folder.clone(),
                    message,
                });
            }
            AttemptOutcome::Absent => missing.push(folder.clone()),
            AttemptOutcome::Already {
                files,
            } => already.push(AFolderAtItsTarget {
                folder: folder.clone(),
                files,
            }),
            AttemptOutcome::Moved {
                report,
            } => attempted.push(AttemptedFolder {
                folder: folder.clone(),
                report,
            }),
        }
        if let Some(index) = left.iter().position(|item| return item == folder) {
            let _removed = left.remove(index);
        }
    }
    return Ok(WalkOfOneRun {
        attempted,
        already,
        left,
        missing,
        stops,
        refused_folders,
    });
}
