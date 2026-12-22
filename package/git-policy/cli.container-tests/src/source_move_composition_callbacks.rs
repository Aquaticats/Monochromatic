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
use crate::source_move_sweep_failure::SweepFailure;
/// Import the placement answer and reader input.
use crate::source_placement::PlacementAnswer;
use crate::source_move_model_reading_the_placement::{
    ReadPlacementInput,
    read_placement,
};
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
use crate::source_move_composition_folder::move_source_folder;
use crate::source_move_composition_files::move_source_files;
use crate::source_move_model_report_records::MoveReport;
/// Import the production Git backend for the dirty-tree guard.
use crate::source_move_apply_git_command::PlainGitBackend;
use crate::source_move_apply_options::GitContext;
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
