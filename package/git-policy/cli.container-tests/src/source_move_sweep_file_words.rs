//! What:
//!  The file-keyed command's words,
//!  its `clap` grammar and its parse refusal mapping.
//! Why:
//!  The file runner accepts repeatable named files,
//!  the every-file switch and the shared path options,
//!  and must preserve the TypeScript parser's values and refusals.
//!  Captured from `native-move-source-file.ts`'s `parseArgs` call.

/// Import `Parser` for the derived `clap` grammar.
use clap::Parser;
/// Import clap's error kinds and context access for refusal mapping.
use clap::error::{
    ContextKind,
    ContextValue,
    ErrorKind,
};
/// Import the default path helpers and parser refusal record.
use crate::source_move_sweep_options::{
    SweepOptionRefusal,
    WordDefaults,
    default_data_path,
    default_decided_path,
    default_target_tree_files_path,
};

/// The words one file-keyed run reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { file: readonly string[]; 'every-file': boolean; 'crate-root': string; ... }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFileWords {
    /// The named files,
    /// each a path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values.file
    /// ```
    pub file: Vec<String>,
    /// Whether every misplacement under the source root moves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.values['every-file']
    /// ```
    pub every_file: bool,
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

/// The raw `clap` grammar of the file-keyed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ options: { file: ..., 'every-file': ..., ... }, allowPositionals: false })
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "native-move-source-file",
    args_override_self = true,
    disable_help_flag = true,
    disable_version_flag = true
)]
struct RawFileWords {
    /// The repeatable named file option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.file
    /// ```
    #[arg(long = "file", value_name = "value")]
    file: Vec<String>,
    /// The every-file flag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['every-file']
    /// ```
    #[arg(long = "every-file")]
    every_file: bool,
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

/// Parse one file-runner command line into the typed words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ options: { ... }, allowPositionals: false }).values
/// ```
pub fn parse_source_file_words(
    defaults: &WordDefaults,
    argv: &[String],
) -> Result<SourceFileWords, SweepOptionRefusal> {
    // The argv clap reads, with the program name first.
    let mut with_program: Vec<String> = vec!["native-move-source-file".to_string()];
    with_program.extend(argv.iter().cloned());
    // The raw parsed options.
    let parsed: RawFileWords = match RawFileWords::try_parse_from(with_program) {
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
    return Ok(SourceFileWords {
        file: parsed.file,
        every_file: parsed.every_file,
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
