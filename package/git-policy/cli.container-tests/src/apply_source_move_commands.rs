//! What:
//!  The command adapters that connect the four Git source-move CLI entry points
//!  to the existing composition,
//!  layout and sweep modules.
//! Why:
//!  Each entry point parses one TypeScript command line,
//!  connects the concrete layout reader,
//!  dirty-tree guard,
//!  placement reader and movers,
//!  and prints the runner outcome through its binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { main } from './native-move-every-source-folder.ts';
//! ```

/// Import the folder runner words and outcome from the existing sweep runner.
use crate::source_move_sweep_file_runner::{
    RunnerOutcome,
    run_source_file_command,
};
/// Import the sweep failure boundary type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import the shared default roots record.
use crate::source_move_sweep_options::WordDefaults;
/// Import the command boundaries and callback records.
use crate::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
    MoveCall,
    SourceFileCallbacks,
    SourceFolderCallbacks,
    SweepCallbacks,
};
/// Import the concrete placement reader callback.
use crate::source_move_composition_callbacks::{
    move_source_files_callback,
    move_source_folder_callback,
    read_placement_callback,
    refuse_dirty_tree_callback,
};
/// Import the concrete layout reader callback.
use crate::source_move_composition_layout::read_layout_callback;
/// Import the shared move report record the callbacks answer.
use crate::source_move_model_report_records::MoveReport;
/// Import the placement answer record the sweep callback answers.
use crate::source_placement::PlacementAnswer;
/// Import the existing folder runner functions.
use crate::source_move_sweep_folder_runner::run_source_folder_argv;
/// Import the existing every-folder sweep entry function.
use crate::source_move_sweep_command::run_sweep_argv;
/// Import the existing file runner parser.
use crate::source_move_sweep_file_words::parse_source_file_words;

/// Run the single-folder command with its parsed arguments and concrete callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main({ crateRoot, repositoryRoot });
/// ```
pub fn run_source_folder_command(
    defaults: &WordDefaults,
    arguments: &[String],
) -> Result<RunnerOutcome, SweepFailure> {
    // What: The layout callback reads the manifest, data and lifts file.
    // Why: The folder runner asks for the two layout names before moving.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readLayout: readLayoutCallback
    // ```
    let mut read_layout =
        |request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
            return read_layout_callback(request);
        };
    // What: The dirty-tree guard callback refuses uncommitted paths first.
    // Why: A folder move must not read a tree a kill left half moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseDirtyTree: refuseDirtyTreeCallback
    // ```
    let mut refuse_dirty_tree =
        |call: &MoveCall<'_>, source_root: &str| -> Result<(), SweepFailure> {
            return refuse_dirty_tree_callback(call, source_root);
        };
    // What: The mover callback answers one folder's report.
    // Why: The runner prints that report and decides its exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // moveSourceFolder: moveSourceFolderCallback
    // ```
    let mut move_source_folder =
        |call: &MoveCall<'_>| -> Result<MoveReport, SweepFailure> {
            return move_source_folder_callback(call);
        };
    // What: The callback record the folder runner receives.
    // Why: The runner reads each operation through this narrow typed seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callbacks = { readLayout, refuseDirtyTree, moveSourceFolder };
    // ```
    let mut callbacks = SourceFolderCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        move_source_folder: &mut move_source_folder,
    };
    return run_source_folder_argv(defaults, arguments, &mut callbacks);
}

/// Run the every-folder sweep with its arguments and concrete callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main({ crateRoot, repositoryRoot });
/// ```
pub fn run_every_source_folder_command(
    defaults: &WordDefaults,
    arguments: &[String],
) -> Result<RunnerOutcome, SweepFailure> {
    // What: The layout callback reads the crate's two layout names.
    // Why: The sweep reads them once before visiting any folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readLayout: readLayoutCallback
    // ```
    let mut read_layout =
        |request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
            return read_layout_callback(request);
        };
    // What: The dirty-tree guard callback refuses a half-moved tree.
    // Why: Every folder attempt asks the guard before reading placement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseDirtyTree: refuseDirtyTreeCallback
    // ```
    let mut refuse_dirty_tree =
        |call: &MoveCall<'_>, source_root: &str| -> Result<(), SweepFailure> {
            return refuse_dirty_tree_callback(call, source_root);
        };
    // What: The placement callback answers one folder's placement.
    // Why: The sweep checks whether every placed file already stands at its target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readPlacement: readPlacementCallback
    // ```
    let mut read_placement =
        |call: &MoveCall<'_>| -> Result<PlacementAnswer, SweepFailure> {
            return read_placement_callback(call);
        };
    // What: The mover callback answers one folder's report.
    // Why: The sweep prints each moved folder and stops at the first refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // moveSourceFolder: moveSourceFolderCallback
    // ```
    let mut move_source_folder =
        |call: &MoveCall<'_>| -> Result<MoveReport, SweepFailure> {
            return move_source_folder_callback(call);
        };
    // What: The callback record the sweep runner receives.
    // Why: The runner reads each outside operation through this typed seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callbacks = { readLayout, refuseDirtyTree, readPlacement, moveSourceFolder };
    // ```
    let mut callbacks = SweepCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        read_placement: &mut read_placement,
        move_source_folder: &mut move_source_folder,
    };
    return run_sweep_argv(defaults, arguments, &mut callbacks);
}

/// Run the file-keyed command with its arguments and concrete callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main({ crateRoot, repositoryRoot });
/// ```
pub fn run_source_file_command_argv(
    defaults: &WordDefaults,
    arguments: &[String],
) -> Result<RunnerOutcome, SweepFailure> {
    // What: The layout callback reads the crate's layout names.
    // Why: The file runner reads them once before choosing folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readLayout: readLayoutCallback
    // ```
    let mut read_layout =
        |request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
            return read_layout_callback(request);
        };
    // What: The dirty-tree guard callback refuses uncommitted paths.
    // Why: Each folder's file move checks the tree before writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseDirtyTree: refuseDirtyTreeCallback
    // ```
    let mut refuse_dirty_tree =
        |call: &MoveCall<'_>, source_root: &str| -> Result<(), SweepFailure> {
            return refuse_dirty_tree_callback(call, source_root);
        };
    // What: The file mover callback answers one folder's report.
    // Why: The runner prints every folder moved and whether any file was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // moveSourceFiles: moveSourceFilesCallback
    // ```
    let mut move_source_files =
        |call: &MoveCall<'_>| -> Result<MoveReport, SweepFailure> {
            return move_source_files_callback(call);
        };
    // What: The callback record the file runner receives.
    // Why: The runner reads each outside operation through this typed seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callbacks = { readLayout, refuseDirtyTree, moveSourceFiles };
    // ```
    let mut callbacks = SourceFileCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        move_source_files: &mut move_source_files,
    };
    return crate::source_move_sweep_file_runner::run_source_file_argv(
        defaults,
        arguments,
        &mut callbacks,
    );
}

/// Run the every-file command as the BUILD task spells it,
/// adding the every-file flag when the caller did not pass it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main({ crateRoot, repositoryRoot }); // with --every-file
/// ```
pub fn run_every_source_file_command(
    defaults: &WordDefaults,
    arguments: &[String],
) -> Result<RunnerOutcome, SweepFailure> {
    // What: The parsed file-runner words or the parser refusal sentence.
    // Why: The every-file task must keep the parser's exact rejected-option sentences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = parseSourceFileWords(argv);
    // ```
    let mut words = match parse_source_file_words(defaults, arguments) {
        Ok(found) => found,
        Err(refusal) => {
            return Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("{}\n", refusal.message),
            });
        }
    };
    // What: The every-file flag forced on for this entry point.
    // Why: The BUILD target passes `--every-file` to the same TypeScript script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words['every-file'] = true;
    // ```
    words.every_file = true;
    // What: The layout callback reads the crate's layout names.
    // Why: The file runner reads them once before choosing folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readLayout: readLayoutCallback
    // ```
    let mut read_layout =
        |request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
            return read_layout_callback(request);
        };
    // What: The dirty-tree guard callback refuses uncommitted paths.
    // Why: Each folder's file move checks the tree before writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseDirtyTree: refuseDirtyTreeCallback
    // ```
    let mut refuse_dirty_tree =
        |call: &MoveCall<'_>, source_root: &str| -> Result<(), SweepFailure> {
            return refuse_dirty_tree_callback(call, source_root);
        };
    // What: The file mover callback answers one folder's report.
    // Why: The runner prints every folder moved and whether any file was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // moveSourceFiles: moveSourceFilesCallback
    // ```
    let mut move_source_files =
        |call: &MoveCall<'_>| -> Result<MoveReport, SweepFailure> {
            return move_source_files_callback(call);
        };
    // What: The callback record the file runner receives.
    // Why: The runner reads each outside operation through this typed seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callbacks = { readLayout, refuseDirtyTree, moveSourceFiles };
    // ```
    let mut callbacks = SourceFileCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        move_source_files: &mut move_source_files,
    };
    return run_source_file_command(&words, &mut callbacks);
}
