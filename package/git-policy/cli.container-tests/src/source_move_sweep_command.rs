//! What:
//!  The every-folder command itself:
//!  it reads the sweep,
//!  walks the folders in the plan's order,
//!  prints the report and decides the exit status.
//! Why:
//!  A folder's move is whole or undone,
//!  so the command ends at the first refusal or failed check and prints
//!  what it moved,
//!  what it left and where it stopped.
//!  Captured from `native-move-every-source-folder-sweeping-every-folder.ts`.

/// Import the sweep callbacks.
use crate::source_move_sweep_boundary::SweepCallbacks;
/// Import the failure classifier.
use crate::source_move_sweep_failure::{
    CaughtRefusal,
    SweepFailure,
    refusal_of,
};
/// Import the file runner's outcome record.
use crate::source_move_sweep_file_runner::RunnerOutcome;
/// Import the sweep options and its parser.
use crate::source_move_sweep_options::{
    SweepWords,
    WordDefaults,
    parse_sweep_words,
};
/// Import the sweep printer and failure decision.
use crate::source_move_sweep_printing::{
    SweepPrintInput,
    print_sweep,
    print_the_stops,
    the_run_failed,
};
/// Import the sweep reader.
use crate::source_move_sweep_reading::{
    SweepReading,
    read_the_sweep,
};
/// Import the walk over folders.
use crate::source_move_sweep_walk::{
    WalkOfOneRun,
    walk_the_folders,
};

/// Run the every-folder command with its parsed words and callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main({ crateRoot, repositoryRoot }): Promise<void>
/// ```
pub fn run_sweep_words<R: crate::source_move_sweep_report_views::MoveReportView>(
    words: &SweepWords,
    callbacks: &mut SweepCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    // Everything the run reads before its first folder moves.
    let mut stderr_bytes: Vec<u8> = Vec::new();
    let read_result = read_the_sweep(
        words,
        callbacks.read_layout,
        &mut stderr_bytes,
    );
    // The sweep reading, or the refusal the command prints.
    let sweep: SweepReading = match read_result {
        Ok(found) => found,
        Err(error) => {
            let prefix: String = String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
            return caught_outcome(&error, prefix.as_str());
        }
    };
    // The walk over the folders, or the refusal the command prints.
    let walk_result: Result<WalkOfOneRun<R>, SweepFailure> = walk_the_folders(
        words,
        &sweep.layout,
        &sweep.ordered,
        callbacks.refuse_dirty_tree,
        callbacks.read_placement,
        callbacks.move_source_folder,
    );
    let walk: WalkOfOneRun<R> = match walk_result {
        Ok(found) => found,
        Err(error) => {
            let prefix: String = String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
            return caught_outcome(&error, prefix.as_str());
        }
    };
    // The missing list combines the walk's absent folders with unresolved keys.
    let mut missing: Vec<String> = walk.missing.clone();
    missing.extend(sweep.missing_data_keys.iter().cloned());
    // The report printed to standard output.
    let mut stdout_bytes: Vec<u8> = Vec::new();
    let input = SweepPrintInput {
        attempted: walk.attempted.as_slice(),
        missing: missing.as_slice(),
        left: walk.left.as_slice(),
        stops: walk.stops.as_slice(),
        refused_folders: walk.refused_folders.as_slice(),
        already: walk.already.as_slice(),
        unnamed: sweep.unnamed.as_slice(),
        dry_run: words.dry_run,
    };
    print_sweep(&input, &mut stdout_bytes)
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    print_the_stops(walk.stops.as_slice(), &mut stderr_bytes)
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // The printed output as text.
    let stdout: String = String::from_utf8(stdout_bytes)
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // The printed error output as text.
    let stderr: String = String::from_utf8(stderr_bytes)
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // Whether the run ends with a status that is not zero.
    let failed: bool = the_run_failed(
        walk.stops.as_slice(),
        walk.refused_folders.as_slice(),
        sweep.unnamed.as_slice(),
    );
    return Ok(RunnerOutcome {
        status: if failed { 1 } else { 0 },
        stdout,
        stderr,
    });
}

/// Turn one failure into the command's caught refusal or rethrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = refusalOf({ error });
/// if (refusal.kind === 'not-a-refusal') throw error;
/// console.error(`native-move-every-source-folder: ${refusal.message}`);
/// process.exitCode = 1;
/// ```
fn caught_outcome(
    error: &SweepFailure,
    stderr_prefix: &str,
) -> Result<RunnerOutcome, SweepFailure> {
    return match refusal_of(error) {
        CaughtRefusal::Refused {
            message,
        } => Ok(RunnerOutcome {
            status: 1,
            stdout: String::new(),
            stderr: format!("{stderr_prefix}native-move-every-source-folder: {message}\n"),
        }),
        CaughtRefusal::NotARefusal => Err(error.clone()),
    };
}

/// Parse and run the every-folder command,
/// answering a parser refusal as status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runSweepCommand(argv)
/// ```
pub fn run_sweep_argv<R: crate::source_move_sweep_report_views::MoveReportView>(
    defaults: &WordDefaults,
    argv: &[String],
    callbacks: &mut SweepCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    // The parsed words.
    let words: SweepWords = match parse_sweep_words(defaults, argv) {
        Ok(found) => found,
        Err(refusal) => {
            return Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("{}\n", refusal.message),
            });
        }
    };
    return run_sweep_words(&words, callbacks);
}
