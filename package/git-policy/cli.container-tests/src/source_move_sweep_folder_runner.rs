//! What:
//!  The single-folder command's options parser and runner:
//!  it parses `--source-folder`,
//!  refuses a dirty tree and moves one folder into its target folders.
//! Why:
//!  The folder runner is a callable command boundary whose concrete move and
//!  Git guard connect through typed callbacks.
//!  Captured from `native-move-source-folder.ts`.

/// Import `Parser` for the clap folder-runner grammar.
use clap::Parser;
/// Import clap error kinds and context for refusal mapping.
use clap::error::{
    ContextKind,
    ContextValue,
    ErrorKind,
};
/// Import the folder runner's printer.
use crate::source_move_sweep_folder_report::print_source_folder_report;
/// Import the boundary failure and refusal classifier.
use crate::source_move_sweep_failure::{
    CaughtRefusal,
    SweepFailure,
    refusal_of,
};
/// Import boundary callbacks and the narrow move call.
use crate::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
    MoveCall,
    SourceFolderCallbacks,
};
/// Import the default path helpers and parser refusal.
use crate::source_move_sweep_options::{
    SweepOptionRefusal,
    WordDefaults,
    default_data_path,
    default_decided_path,
    default_target_tree_files_path,
};
/// Import the report view trait.
use crate::source_move_sweep_report_views::MoveReportView;
/// Import the runner outcome record.
use crate::source_move_sweep_file_runner::RunnerOutcome;

/// The words one single-folder run reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { 'source-folder'?: string; 'crate-root': string; ... }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFolderWords {
    /// The source folder the command moves,
    /// when named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['source-folder']
    /// ```
    pub source_folder: Option<String>,
    /// The crate's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['crate-root']
    /// ```
    pub crate_root: String,
    /// The repository's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['repository-root']
    /// ```
    pub repository_root: String,
    /// The planning data's file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values.data
    /// ```
    pub data: String,
    /// The decided rows folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values.decided
    /// ```
    pub decided: String,
    /// The target tree page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['target-tree-files']
    /// ```
    pub target_tree_files: String,
    /// The lifts file,
    /// when named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values.lifts
    /// ```
    pub lifts: Option<String>,
    /// The group file,
    /// when named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values.group
    /// ```
    pub group: Option<String>,
    /// Folders beside the crate whose files name source paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['beside-the-crate']
    /// ```
    pub beside_the_crate: Vec<String>,
    /// Whether the run writes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['dry-run']
    /// ```
    pub dry_run: bool,
    /// The check command,
    /// when named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['check-command']
    /// ```
    pub check_command: Option<String>,
    /// The commit message text,
    /// when given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values.message
    /// ```
    pub message: Option<String>,
    /// The file holding the commit message,
    /// when named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['message-file']
    /// ```
    pub message_file: Option<String>,
}

/// The raw `clap` grammar of the single-folder runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ options: { 'source-folder': ..., ... }, allowPositionals: false })
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "native-move-source-folder",
    args_override_self = true,
    disable_help_flag = true,
    disable_version_flag = true
)]
struct RawFolderWords {
    /// The source-folder option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['source-folder']
    /// ```
    #[arg(long = "source-folder", value_name = "value")]
    source_folder: Option<String>,
    /// The crate root option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['crate-root']
    /// ```
    #[arg(long = "crate-root", value_name = "value")]
    crate_root: Option<String>,
    /// The repository root option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['repository-root']
    /// ```
    #[arg(long = "repository-root", value_name = "value")]
    repository_root: Option<String>,
    /// The data file option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.data
    /// ```
    #[arg(long = "data", value_name = "value")]
    data: Option<String>,
    /// The decided rows option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.decided
    /// ```
    #[arg(long = "decided", value_name = "value")]
    decided: Option<String>,
    /// The target tree option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['target-tree-files']
    /// ```
    #[arg(long = "target-tree-files", value_name = "value")]
    target_tree_files: Option<String>,
    /// The lifts option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.lifts
    /// ```
    #[arg(long = "lifts", value_name = "value")]
    lifts: Option<String>,
    /// The group option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.group
    /// ```
    #[arg(long = "group", value_name = "value")]
    group: Option<String>,
    /// The repeatable beside-the-crate option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['beside-the-crate']
    /// ```
    #[arg(long = "beside-the-crate", value_name = "value")]
    beside_the_crate: Vec<String>,
    /// The dry-run flag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['dry-run']
    /// ```
    #[arg(long = "dry-run")]
    dry_run: bool,
    /// The check command option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['check-command']
    /// ```
    #[arg(long = "check-command", value_name = "value")]
    check_command: Option<String>,
    /// The message option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.message
    /// ```
    #[arg(long = "message", value_name = "value")]
    message: Option<String>,
    /// The message-file option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['message-file']
    /// ```
    #[arg(long = "message-file", value_name = "value")]
    message_file: Option<String>,
}

/// Read one clap error context as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.get(kind)
/// ```
fn context_text(
    error: &clap::Error,
    kind: ContextKind,
) -> Option<String> {
    return match error.get(kind) {
        Some(ContextValue::String(text)) => Some(text.clone()),
        Some(ContextValue::Strings(texts)) => Some(texts.join(", ")),
        _other => None,
    };
}

/// Map one clap error into the parseArgs-shaped refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new TypeError(error.message)
/// ```
fn refusal_of_clap(error: &clap::Error) -> SweepOptionRefusal {
    // The offending argument text clap recorded.
    let invalid: String = context_text(error, ContextKind::InvalidArg).unwrap_or_default();
    // The first flag-shaped word of the offending argument.
    let flag: String = invalid
        .split_whitespace()
        .next()
        .unwrap_or(invalid.as_str())
        .to_string();
    // The whole rendered clap error, read for value-missing shapes.
    let rendered: String = error.to_string();
    if error.kind() == ErrorKind::UnknownArgument {
        if invalid.starts_with('-') {
            return SweepOptionRefusal::new(format!("Unknown option '{invalid}'"));
        }
        return SweepOptionRefusal::new(format!(
            "Unexpected argument '{invalid}'. This command does not take positional arguments"
        ));
    }
    if error.kind() == ErrorKind::TooManyValues && flag.starts_with('-') {
        return SweepOptionRefusal::new(format!(
            "Option '{flag}' does not take an argument"
        ));
    }
    if rendered.contains("a value is required") && flag.starts_with('-') {
        return SweepOptionRefusal::new(format!(
            "Option '{flag} <value>' argument missing"
        ));
    }
    if rendered.contains("unexpected value") && flag.starts_with('-') {
        return SweepOptionRefusal::new(format!(
            "Option '{flag}' does not take an argument"
        ));
    }
    if flag.starts_with('-') {
        return SweepOptionRefusal::new(format!("Unknown option '{flag}'"));
    }
    return SweepOptionRefusal::new(rendered.trim().to_string());
}

/// Parse one folder-runner command line into the typed words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ options: { ... }, allowPositionals: false }).values
/// ```
pub fn parse_source_folder_words(
    defaults: &WordDefaults,
    argv: &[String],
) -> Result<SourceFolderWords, SweepOptionRefusal> {
    // The argv clap reads, with the program name first.
    let mut with_program: Vec<String> = vec!["native-move-source-folder".to_string()];
    with_program.extend(argv.iter().cloned());
    // The raw parsed options.
    let parsed: RawFolderWords = match RawFolderWords::try_parse_from(with_program) {
        Ok(found) => found,
        Err(error) => return Err(refusal_of_clap(&error)),
    };
    // The crate root the run uses.
    let crate_root: String = parsed
        .crate_root
        .unwrap_or_else(|| return defaults.crate_root.clone());
    // The repository root the run uses.
    let repository_root: String = parsed
        .repository_root
        .unwrap_or_else(|| return defaults.repository_root.clone());
    return Ok(SourceFolderWords {
        source_folder: parsed.source_folder,
        data: parsed
            .data
            .unwrap_or_else(|| return default_data_path(&defaults.repository_root)),
        decided: parsed
            .decided
            .unwrap_or_else(|| return default_decided_path(&defaults.crate_root)),
        target_tree_files: parsed.target_tree_files.unwrap_or_else(|| {
            return default_target_tree_files_path(&defaults.repository_root);
        }),
        lifts: parsed.lifts,
        group: parsed.group,
        beside_the_crate: parsed.beside_the_crate,
        dry_run: parsed.dry_run,
        check_command: parsed.check_command,
        message: parsed.message,
        message_file: parsed.message_file,
        crate_root,
        repository_root,
    });
}

/// The commit message a folder run uses,
/// reading its file when one is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = options['message-file'] === undefined ? options.message : (await readFile(options['message-file'], 'utf8')).trim();
/// ```
fn message_of(words: &SourceFolderWords) -> Result<Option<String>, SweepFailure> {
    if let Some(path) = &words.message_file {
        // The message file's text.
        let text: String = std::fs::read_to_string(path)
            .map_err(|error| return SweepFailure::Other(error.to_string()))?;
        return Ok(Some(text.trim().to_string()));
    }
    return Ok(words.message.clone());
}

/// Run the single-folder command with its parsed words and callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main({ options, moveOptions })
/// ```
pub fn run_source_folder_words<R: MoveReportView>(
    words: &SourceFolderWords,
    callbacks: &mut SourceFolderCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    // The source folder every run owes.
    let source_folder: &str = match &words.source_folder {
        Some(found) => found.as_str(),
        None => {
            return Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: "native-move-source-folder: --source-folder <path under src/> is owed\n"
                    .to_string(),
            });
        }
    };
    // The commit message, from its word or its file.
    let message: Option<String> = message_of(words)?;
    // The layout read from the manifest and planning data.
    let layout: LayoutNames = (callbacks.read_layout)(&LayoutRequest {
        crate_root: words.crate_root.as_str(),
        data_path: words.data.as_str(),
        lifts_path: words.lifts.as_deref(),
    })?;
    // The narrow move call both callbacks receive.
    let call = MoveCall {
        crate_root: words.crate_root.as_str(),
        repository_root: words.repository_root.as_str(),
        source_folder,
        files: None,
        data_path: words.data.as_str(),
        decided_path: words.decided.as_str(),
        target_tree_files_path: words.target_tree_files.as_str(),
        dry_run: words.dry_run,
        check_command: words.check_command.as_deref(),
        message: message.as_deref(),
        lifts_path: words.lifts.as_deref(),
        group_path: words.group.as_deref(),
        beside_the_crate: words.beside_the_crate.as_slice(),
    };
    (callbacks.refuse_dirty_tree)(&call, &layout.source_folder)?;
    // What this move answered.
    let report: R = (callbacks.move_source_folder)(&call)?;
    // The report printed to standard output.
    let mut stdout_bytes: Vec<u8> = Vec::new();
    print_source_folder_report(&report, &mut stdout_bytes)
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // The printed output as text.
    let stdout: String = String::from_utf8(stdout_bytes)
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    return Ok(RunnerOutcome {
        status: if report.refused().is_empty() { 0 } else { 1 },
        stdout,
        stderr: String::new(),
    });
}

/// Run the folder words,
/// turning a caught refusal into the command's printed sentence and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await main(...) } catch (error) { if (error instanceof SourceFolderMoveRefusalError || error instanceof PlacementDataError) { console.error(`native-move-source-folder: ${error.message}`); process.exitCode = 1; } else throw error; }
/// ```
pub fn run_source_folder_command<R: MoveReportView>(
    words: &SourceFolderWords,
    callbacks: &mut SourceFolderCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    return match run_source_folder_words(words, callbacks) {
        Ok(outcome) => Ok(outcome),
        Err(error) => match refusal_of(&error) {
            CaughtRefusal::Refused {
                message,
            } => Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("native-move-source-folder: {message}\n"),
            }),
            CaughtRefusal::NotARefusal => Err(error),
        },
    };
}

/// Parse and run the single-folder command,
/// answering a parser refusal as status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runFolderCommand(argv)
/// ```
pub fn run_source_folder_argv<R: MoveReportView>(
    defaults: &WordDefaults,
    argv: &[String],
    callbacks: &mut SourceFolderCallbacks<'_, R>,
) -> Result<RunnerOutcome, SweepFailure> {
    // The parsed words.
    let words: SourceFolderWords = match parse_source_folder_words(defaults, argv) {
        Ok(found) => found,
        Err(refusal) => {
            return Ok(RunnerOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("{}\n", refusal.message),
            });
        }
    };
    return run_source_folder_command(&words, callbacks);
}
