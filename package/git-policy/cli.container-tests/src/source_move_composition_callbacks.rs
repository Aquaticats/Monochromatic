//! What:
//!  Concrete functions for every unconnected callback of the three sweep binaries.
//! Why:
//!  The binaries parse options and connect typed callbacks for the layout reader,
//!  dirty-tree guard,
//!  placement reader and two movers.

/// Import path types for the dirty-tree Git context.
use std::path::{
    Path,
    PathBuf,
};
/// Import the sweep boundary callback values.
use crate::source_move_sweep_boundary::MoveCall;
/// What:
///  `SweepFailure` is the failure a sweep callback returns to the binary's sweep loop:
///  a refusal,
///  an operating-system failure or a native gate failure.
///  Its sibling `SourceMoveApplyError` is the apply family's own error before mapping.
/// Why:
///  the binaries connect callbacks that report every failure as this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError(message);
/// ```
use crate::source_move_sweep_failure::SweepFailure;
/// Import the placement answer and reader input.
use crate::source_placement::PlacementAnswer;
/// What:
///  `ReadPlacementInput` carries the crate root,
///  source folder,
///  planning file and decided rows one placement read needs,
///  and `read_placement` asks the model's placement reader itself.
///  Their sibling `read_placement_with` takes a layout and group record already read.
/// Why:
///  a callback that reads one folder's placement passes those records through one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await readPlacement({ crateRoot, sourceFolder, dataPath, decidedPath });
/// ```
use crate::source_move_model_reading_the_placement::{
    ReadPlacementInput,
    read_placement,
};
/// What:
///  `MoveOptions` is the whole command line one move runs with,
///  which each callback fills from the options the binary parsed.
///  Its sibling `MoveCall` is the narrower record one sweep callback receives.
/// Why:
///  the model's move entry takes this one options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options: MoveOptions = { crateRoot, repositoryRoot, sourceFolder, ... };
/// ```
use crate::source_move_model_records::MoveOptions;
/// Import the concrete layout reader.
use crate::source_move_composition_layout::ConcreteLayoutReader;
/// Import the concrete target checks.
use crate::source_move_composition_boundaries::ConcreteMoveTargetChecks;
/// Import the shared error mapping.
use crate::source_move_composition_errors::{
    from_apply,
    from_model,
};
/// Import the concrete move operations and runtime.
use crate::source_move_composition_apply::MoveRuntime;
/// What:
///  `move_source_folder` moves every entry the crate carries out of one folder,
///  and `move_source_files` moves a named list of files.
///  Their sibling `move_source_folder` is the folder walk rather than one named file.
/// Why:
///  the three sweep binaries connect one callback to each of these two movers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = await moveSourceFolder({ options }); const report = await moveSourceFiles({ options });
/// ```
use crate::source_move_composition_folder::move_source_folder;
/// What:
///  `move_source_files` moves the named list of files through their placements and makes one commit.
///  Its sibling `move_source_folder` moves every entry of one folder instead.
/// Why:
///  the files sweep binary connects its one callback to this mover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = await moveSourceFiles({ options });
/// ```
use crate::source_move_composition_files::move_source_files;
/// What:
///  `MoveReport` is what one move reports:
///  placements,
///  moved paths,
///  rewritten files,
///  widening and the commit.
///  Its sibling `MadeMove` is only the make step's own answer.
/// Why:
///  each of the two mover callbacks returns this one report to the sweep loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report: MoveReport = await moveSourceFolder({ options });
/// ```
use crate::source_move_model_report_records::MoveReport;
/// Import the production Git backend for the dirty-tree guard.
use crate::source_move_apply_git_command::PlainGitBackend;
/// What:
///  `GitContext` is the repository root and complete environment one Git command carries,
///  and `refuse_dirty_tree` refuses when a touched path already holds uncommitted work.
///  Their sibling `PlainGitBackend` is the runner the refuse check calls through.
/// Why:
///  the dirty-tree callback builds a context from the call and asks that guard before moving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await refuseDirtyTree({ crateRoot, repositoryRoot, paths });
/// ```
use crate::source_move_apply_options::GitContext;
/// What:
///  `refuse_dirty_tree` refuses a move whose touched paths already hold uncommitted edits.
///  Its sibling `refuse_uncommitted_paths` makes the same guard just before the commit.
/// Why:
///  the dirty-tree callback asks the guard before any file is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await refuseDirtyTree({ crateRoot, repositoryRoot, paths });
/// ```
use crate::source_move_apply_refuse_dirty_tree::refuse_dirty_tree;

/// Build the full move options one sweep callback receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { crateRoot: call.crateRoot, repositoryRoot: call.repositoryRoot, ... }
/// ```
pub fn move_options_from_call(call: &MoveCall<'_>) -> MoveOptions {
    return MoveOptions {
        crate_root: call.crate_root.to_string(),
        repository_root: call.repository_root.to_string(),
        source_folder: call.source_folder.to_string(),
        files: call.files.map(|files| return files.to_vec()),
        data_path: call.data_path.to_string(),
        decided_path: call.decided_path.to_string(),
        target_tree_files_path: call.target_tree_files_path.to_string(),
        dry_run: call.dry_run,
        check_command: call.check_command.map(|command| return command.to_string()),
        message: call.message.map(|message| return message.to_string()),
        lifts_path: call.lifts_path.map(|path| return path.to_string()),
        group_path: call.group_path.map(|path| return path.to_string()),
        beside_the_crate: Some(call.beside_the_crate.to_vec()),
        git_environment: None,
    };
}

/// Read one source folder's placement answer for a sweep callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readPlacement({ crateRoot, sourceFolder, dataPath, decidedPath, liftsPath, groupPath });
/// ```
pub fn read_placement_callback(
    call: &MoveCall<'_>,
) -> Result<PlacementAnswer, SweepFailure> {
    // The placement reader input from the callback call.
    let input = ReadPlacementInput {
        crate_root: call.crate_root,
        source_folder: call.source_folder,
        data_path: call.data_path,
        decided_path: call.decided_path,
        lifts_path: call.lifts_path,
        group_path: call.group_path,
    };
    return read_placement(&input, &ConcreteLayoutReader, &ConcreteMoveTargetChecks)
        .map_err(from_model);
}

/// Refuse a dirty tree for a sweep callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await refuseDirtyTree({ options: { crateRoot, repositoryRoot, sourceFolder }, sourceRoot });
/// ```
pub fn refuse_dirty_tree_callback(
    call: &MoveCall<'_>,
    source_root: &str,
) -> Result<(), SweepFailure> {
    // The Git context the sweep command runs in.
    let context = GitContext {
        repository_root: PathBuf::from(call.repository_root),
        environment: None,
    };
    return refuse_dirty_tree(
        Path::new(call.crate_root),
        &context,
        source_root,
        &PlainGitBackend,
    )
    .map_err(from_apply);
}

/// Move one source folder for a sweep callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFolder(call);
/// ```
pub fn move_source_folder_callback(
    call: &MoveCall<'_>,
) -> Result<MoveReport, SweepFailure> {
    // The full move options from the callback call.
    let options: MoveOptions = move_options_from_call(call);
    // The production runtime of the command.
    let runtime = MoveRuntime::production();
    return move_source_folder(&options, &runtime);
}

/// Move one source folder's named or misplaced files for a file-runner callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFiles(call);
/// ```
pub fn move_source_files_callback(
    call: &MoveCall<'_>,
) -> Result<MoveReport, SweepFailure> {
    // The full move options from the callback call.
    let options: MoveOptions = move_options_from_call(call);
    // The production runtime of the command.
    let runtime = MoveRuntime::production();
    return move_source_files(&options, &runtime);
}
