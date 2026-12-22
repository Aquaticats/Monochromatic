//! What:
//!  The file-keyed command's runner:
//!  it chooses the one named folder or every folder holding Rust files,
//!  refuses a dirty tree and moves one commit per folder.
//! Why:
//!  The file-keyed runner is a callable command boundary whose concrete move
//!  and Git guard connect through typed callbacks.
//!  Captured from `native-move-source-file.ts` with the folder reader in
//!  `native-move-source-file-the-folders-a-sweep-reads.ts`.

/// Import the boundary callbacks and move call.
use crate::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
    MoveCall,
    SourceFileCallbacks,
};
/// Import the boundary failure type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import the file runner's printer.
use crate::source_move_sweep_file_report::{
    MovedFolderReport,
    print_source_file_report,
};
/// Import the file runner's words and parser.
use crate::source_move_sweep_file_words::{
    SourceFileWords,
    parse_source_file_words,
};
/// Import the Rust-holding folder reader.
use crate::source_move_sweep_folders_standing::folders_that_hold_rust;
/// Import the default roots for the argv entry point.
use crate::source_move_sweep_options::WordDefaults;
/// Import the report view trait.
use crate::source_move_sweep_report_views::MoveReportView;
/// Import paths for directory-name checks.
use std::path::Path;

/// The output and status a runner answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: number; stdout: string; stderr: string }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerOutcome {
    /// The process exit status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.exitCode ?? 0
    /// ```
    pub status: i32,
    /// Everything the run wrote to standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdout
    /// ```
    pub stdout: String,
    /// Everything the run wrote to standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderr
    /// ```
    pub stderr: String,
}

/// The directory part of a slash-separated path,
/// as `node:path`'s `dirname` returns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dirname(path)
/// ```
fn dirname_text(path: &str) -> String {
    // The path's parent through the standard library.
    let parent: Option<&Path> = Path::new(path).parent();
    return match parent {
        Some(found) => {
            // The parent as forward-slash text.
            let text: String = found.to_string_lossy().replace('\\', "/");
            if text.is_empty() {
                ".".to_string()
            } else {
                text
            }
        }
        None => ".".to_string(),
    };
}

/// The source-layout names the file runner reads once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = await readLayout({ crateRoot, dataPath, liftsPath });
/// ```
fn read_layout_once(
    words: &SourceFileWords,
    read_layout: &mut dyn for<'r> FnMut(
        &LayoutRequest<'r>,
    ) -> Result<LayoutNames, SweepFailure>,
) -> Result<LayoutNames, SweepFailure> {
    return read_layout(&LayoutRequest {
        crate_root: words.crate_root.as_str(),
        data_path: words.data.as_str(),
        lifts_path: words.lifts.as_deref(),
    });
}

/// The commit message a run uses,
/// reading its file when one is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = options['message-file'] === undefined ? options.message : (await readFile(options['message-file'], 'utf8')).trim();
/// ```
fn message_of(words: &SourceFileWords) -> Result<Option<String>, SweepFailure> {
    if let Some(path) = &words.message_file {
        // The message file's text.
        let text: String = std::fs::read_to_string(path)
            .map_err(|error| return SweepFailure::Other(error.to_string()))?;
        return Ok(Some(text.trim().to_string()));
    }
    return Ok(words.message.clone());
}

/// Run the file-keyed command with its parsed words and callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main({ options, moveOptions })
/// ```
pub fn run_source_file_words<R: MoveReportView>(
    words: &SourceFileWords,
    callbacks: &mut SourceFileCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    // Every file the run names.
    let named: &[String] = words.file.as_slice();
    if named.is_empty() && !words.every_file {
        return Ok(RunnerOutcome {
            status: 1,
            stdout: String::new(),
            stderr: "native-move-source-file: --file <path under src/> or --every-file is owed\n"
                .to_string(),
        });
    }
    if !named.is_empty() && words.every_file {
        return Ok(RunnerOutcome {
            status: 1,
            stdout: String::new(),
            stderr: "native-move-source-file: --file and --every-file name two different moves, so a run gives one of them\n"
                .to_string(),
        });
    }
    // The folder the named files stand in.
    let named_folder: Option<String> = if named.is_empty() {
        None
    } else {
        Some(dirname_text(&named[0]))
    };
    if let Some(folder) = &named_folder {
        for path in named {
            // The folder this named path stands in.
            let one_folder: String = dirname_text(path);
            if &one_folder == folder {
                continue;
            }
            return Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!(
                    "native-move-source-file: --file names files of two folders ('{}' and '{}'), and a run moves one folder's files in one commit\n",
                    folder, one_folder
                ),
            });
        }
    }
    // The commit message, from its word or its file.
    let message: Option<String> = message_of(words)?;
    // The layout the run reads once.
    let layout: LayoutNames = read_layout_once(words, callbacks.read_layout)?;
    // The folders this run moves.
    let folders: Vec<String> = match &named_folder {
        Some(folder) => vec![folder.clone()],
        None => folders_that_hold_rust(
            Path::new(&words.crate_root),
            &layout.source_folder,
        )
        .map_err(|error| return SweepFailure::Other(error.to_string()))?,
    };
    // Every folder moved out of, in order.
    let mut moved: Vec<MovedFolderReport<R>> = Vec::new();
    // Every folder whose files already stood where their rows send them.
    let mut nothing_to_move: Vec<String> = Vec::new();
    for folder in &folders {
        // The default commit message for this folder.
        let default_message: String = format!(
            "refactor({}): the files of the source folder '{}' that its rows send elsewhere move",
            layout.program_crate, folder
        );
        // The message this folder's move uses.
        let folder_message: String = message.clone().unwrap_or(default_message);
        // The narrow move call both callbacks receive.
        let call = MoveCall {
            crate_root: words.crate_root.as_str(),
            repository_root: words.repository_root.as_str(),
            source_folder: folder,
            files: if named.is_empty() {
                None
            } else {
                Some(named)
            },
            data_path: words.data.as_str(),
            decided_path: words.decided.as_str(),
            target_tree_files_path: words.target_tree_files.as_str(),
            dry_run: words.dry_run,
            check_command: words.check_command.as_deref(),
            message: Some(folder_message.as_str()),
            lifts_path: words.lifts.as_deref(),
            group_path: words.group.as_deref(),
            beside_the_crate: words.beside_the_crate.as_slice(),
        };
        (callbacks.refuse_dirty_tree)(&call, &layout.source_folder)?;
        // What this folder's move answered.
        let report: R = (callbacks.move_source_files)(&call)?;
        if report.nothing_to_move() {
            nothing_to_move.push(folder.clone());
            continue;
        }
        moved.push(MovedFolderReport {
            folder: folder.clone(),
            report,
        });
    }
    // The report printed to standard output.
    let mut stdout_bytes: Vec<u8> = Vec::new();
    print_source_file_report(
        &moved,
        &nothing_to_move,
        words.dry_run,
        &mut stdout_bytes,
    )
    .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // The printed output as text.
    let stdout: String = String::from_utf8(stdout_bytes)
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // Whether some moved folder refused a file.
    let refused: bool = moved
        .iter()
        .any(|attempt| return !attempt.report.refused().is_empty());
    return Ok(RunnerOutcome {
        status: if refused { 1 } else { 0 },
        stdout,
        stderr: String::new(),
    });
}

/// Run the file words,
/// turning a caught refusal into the command's printed sentence and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await main(...) } catch (error) { if (error instanceof SourceFolderMoveRefusalError || error instanceof PlacementDataError) { console.error(`native-move-source-file: ${error.message}`); process.exitCode = 1; } else throw error; }
/// ```
pub fn run_source_file_command<R: MoveReportView>(
    words: &SourceFileWords,
    callbacks: &mut SourceFileCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    return match run_source_file_words(words, callbacks) {
        Ok(outcome) => Ok(outcome),
        Err(error) => match crate::source_move_sweep_failure::refusal_of(&error) {
            crate::source_move_sweep_failure::CaughtRefusal::Refused {
                message,
            } => Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("native-move-source-file: {message}\n"),
            }),
            crate::source_move_sweep_failure::CaughtRefusal::NotARefusal => Err(error),
        },
    };
}

/// Parse and run the file-keyed command,
/// answering a parser refusal as status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runFileCommand(argv)
/// ```
pub fn run_source_file_argv<R: MoveReportView>(
    defaults: &WordDefaults,
    argv: &[String],
    callbacks: &mut SourceFileCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    // The parsed words.
    let words: SourceFileWords = match parse_source_file_words(defaults, argv) {
        Ok(found) => found,
        Err(refusal) => {
            return Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("{}\n", refusal.message),
            });
        }
    };
    return run_source_file_command(&words, callbacks);
}
