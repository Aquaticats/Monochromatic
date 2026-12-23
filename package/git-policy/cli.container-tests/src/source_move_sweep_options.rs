//! What:
//!  The words one sweep run reads,
//!  parsed with `clap` and defaulted from the crate and repository roots a caller names.
//! Why:
//!  The sweep command accepts long options with defaults and optional paths,
//!  and its parser must give the same values and option refusals as the TypeScript `parseArgs` call.
//!  Captured from `native-move-every-source-folder-the-words-a-run-reads.ts`.

/// Import `Parser` for the derived `clap` grammar.
use clap::Parser;
/// Import clap's error kinds and context access for refusal mapping.
use clap::error::{
    ContextKind,
    ContextValue,
    ErrorKind,
};
/// Import formatting for the parse refusal display.
use std::fmt;

/// The crate and repository roots a run's omitted words default to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DefaultRoots = { crateRoot: string; repositoryRoot: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordDefaults {
    /// The crate's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crateRoot
    /// ```
    pub crate_root: String,
    /// The repository's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// repositoryRoot
    /// ```
    pub repository_root: String,
}

/// The words one sweep run reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWordsThisCommandReads = { 'crate-root': string; 'repository-root': string; data: string; decided: string; 'target-tree-files': string; lifts?: string; group?: string; 'beside-the-crate': readonly string[]; 'dry-run': boolean; 'check-command'?: string; 'message-prefix': string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepWords {
    /// The crate's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words['crate-root']
    /// ```
    pub crate_root: String,
    /// The repository's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words['repository-root']
    /// ```
    pub repository_root: String,
    /// The planning data file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words.data
    /// ```
    pub data: String,
    /// The decided rows folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words.decided
    /// ```
    pub decided: String,
    /// The target tree's file-by-file page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words['target-tree-files']
    /// ```
    pub target_tree_files: String,
    /// The lifts file,
    /// when a run names one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words.lifts
    /// ```
    pub lifts: Option<String>,
    /// The group file,
    /// when a run names one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words.group
    /// ```
    pub group: Option<String>,
    /// Folders beside the crate whose sources name moved paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words['beside-the-crate']
    /// ```
    pub beside_the_crate: Vec<String>,
    /// Whether the run writes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words['dry-run']
    /// ```
    pub dry_run: bool,
    /// The check each folder's move runs,
    /// when a run names one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words['check-command']
    /// ```
    pub check_command: Option<String>,
    /// The words each folder's commit message begins with.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words['message-prefix']
    /// ```
    pub message_prefix: String,
}

/// One option refusal from the command-line parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// TypeError
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepOptionRefusal {
    /// The refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub message: String,
}

/// Helpers on the option refusal.
impl SweepOptionRefusal {
    /// Build one option refusal from its sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new TypeError(message)
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// The TypeScript error class name this refusal stands for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        return "TypeError";
    }
}

/// Render the refusal message.
impl fmt::Display for SweepOptionRefusal {
    /// Write the stored sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${message}`
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

/// The standard error trait for the option refusal.
impl std::error::Error for SweepOptionRefusal {}

/// The raw `clap` grammar of the sweep options before defaults are applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ options: { ... }, allowPositionals: false })
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "native-move-every-source-folder",
    args_override_self = true,
    disable_help_flag = true,
    disable_version_flag = true
)]
struct RawSweepWords {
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
    /// The optional lifts file option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.lifts
    /// ```
    #[arg(long = "lifts", value_name = "value")]
    lifts: Option<String>,
    /// The optional group file option.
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
    /// The optional check command option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['check-command']
    /// ```
    #[arg(long = "check-command", value_name = "value")]
    check_command: Option<String>,
    /// The message prefix option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options['message-prefix']
    /// ```
    #[arg(long = "message-prefix", value_name = "value")]
    message_prefix: Option<String>,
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

/// Turn one clap error into the parseArgs-shaped refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// TypeError(error.message)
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

/// Join one omitted path under a root,
/// as Node's `join` spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(root, ...segments)
/// ```
fn joined_path(
    root: &str,
    segments: &[&str],
) -> String {
    // The path assembled from the root and its segments.
    let mut path = std::path::PathBuf::from(root);
    for segment in segments {
        path.push(segment);
    }
    return path.to_string_lossy().into_owned();
}

/// The default data file path under one repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repositoryRoot, 'doc', 'planning', 'cli-git-source-layout-groups.json')
/// ```
pub fn default_data_path(repository_root: &str) -> String {
    return joined_path(
        repository_root,
        &["doc", "planning", "cli-git-source-layout-groups.json"],
    );
}

/// The default decided rows folder path under one crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(crateRoot, 'layout-placement', 'decided')
/// ```
pub fn default_decided_path(crate_root: &str) -> String {
    return joined_path(crate_root, &["layout-placement", "decided"]);
}

/// The default target tree page path under one repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repositoryRoot, 'doc', 'planning', 'cli-git-source-layout-target-tree-files.md')
/// ```
pub fn default_target_tree_files_path(repository_root: &str) -> String {
    return joined_path(
        repository_root,
        &[
            "doc",
            "planning",
            "cli-git-source-layout-target-tree-files.md",
        ],
    );
}

/// Read one sweep command line into the typed words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionsOf({ crateRoot, repositoryRoot }) { return { values: parseArgs({ options: { ... }, allowPositionals: false }).values }; }
/// ```
pub fn parse_sweep_words(
    defaults: &WordDefaults,
    argv: &[String],
) -> Result<SweepWords, SweepOptionRefusal> {
    // The argv clap reads, with the program name first.
    let mut with_program: Vec<String> = vec!["native-move-every-source-folder".to_string()];
    with_program.extend(argv.iter().cloned());
    // The raw parsed options.
    let parsed: RawSweepWords = match RawSweepWords::try_parse_from(with_program) {
        Ok(found) => found,
        Err(error) => {
            return Err(refusal_of_clap(&error));
        }
    };
    // The crate root the run reads its default decided folder under.
    let crate_root: String = parsed
        .crate_root
        .unwrap_or_else(|| return defaults.crate_root.clone());
    // The repository root the run reads its default data and page under.
    let repository_root: String = parsed
        .repository_root
        .unwrap_or_else(|| return defaults.repository_root.clone());
    return Ok(SweepWords {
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
        message_prefix: parsed
            .message_prefix
            .unwrap_or_else(|| return "refactor".to_string()),
        crate_root,
        repository_root,
    });
}
