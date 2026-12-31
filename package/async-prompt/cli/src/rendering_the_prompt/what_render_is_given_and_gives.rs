//! What:
//! The values one render is given and the rows it answers with.
//! Why:
//! The pure layout and style code takes every input explicitly,
//! so tests can supply stand-in folders,
//! results and clock values without touching the process environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_render_is_given_and_gives.ts
//! type PromptRenderInput = {
//!   shell: PromptShell;
//!   windowWidth: number;
//!   exitStatus: number;
//!   commandStartedAtMs: number | undefined;
//!   nowMs: number;
//!   backgroundJobs: number;
//!   workingFolder: string;
//!   homeFolder: string | undefined;
//!   userIsRoot: boolean;
//!   configuration: Configuration;
//!   knownAtOnce: SegmentsKnownAtOnce;
//!   results: Map<string, string>;
//!   lastValues: Map<string, string>;
//!   reservedRows: number | undefined;
//! };
//! type PromptRenderAnswer = { rows: string[]; neededRows: number };
//! ```

/// Import the sorted map.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its siblings are `HashMap`,
/// which has no order,
/// and `Vec<(K, V)>`,
/// which allows repeated keys.
/// Why:
/// The results folder and state file both hand their segment texts as a map by segment name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const results: Map<string, string> = new Map();
/// ```
use std::collections::BTreeMap;

/// Import the owned path type.
/// What:
/// `PathBuf` is an owned file path whose bytes may be any the operating system allows.
/// Its sibling `Path` borrows a path.
/// Why:
/// The request owns the working folder and the home folder it contracts paths against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the shell whose prompt receives the rows.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell in the text-safety folder.
/// Why:
/// The render picks the shell's encoding for style sequences and prompt text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the prepared configuration type.
/// What:
/// `Configuration` holds the configured lines and segment settings after checking.
/// Why:
/// The render reads the configured lines from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Configuration } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::Configuration;

/// Import the known-at-once values type.
/// What:
/// `SegmentsKnownAtOnce` holds the folder,
/// branch,
/// operation,
/// user and host,
/// and container marker.
/// Why:
/// These values need no slow result and render styles them from this one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SegmentsKnownAtOnce } from '../reading_what_is_known_at_once/the_segments_known_at_once.ts';
/// ```
use crate::reading_what_is_known_at_once::the_segments_known_at_once::SegmentsKnownAtOnce;

/// What:
/// Every value one `async-prompt render` call draws from.
/// Why:
/// Passing all inputs as one record keeps the render pure and lets tests state exactly what it saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PromptRenderInput = {
///   shell: PromptShell;
///   window_width: number;
///   exit_status: number;
///   command_started_at_ms: number | undefined;
///   now_ms: number;
///   background_jobs: number;
///   working_folder: string;
///   home_folder: string | undefined;
///   user_is_root: boolean;
///   configuration: Configuration;
///   known_at_once: SegmentsKnownAtOnce;
///   results: Map<string, string>;
///   last_values: Map<string, string>;
///   reserved_rows: number | undefined;
/// };
/// ```
#[derive(Clone, Debug)]
pub struct PromptRenderInput {
    /// The shell whose prompt will hold the returned rows.
    pub shell: PromptShell,
    /// The terminal width in screen columns.
    pub window_width: usize,
    /// The exit status of the last command,
    /// which chooses the prompt character's colour.
    pub exit_status: i32,
    /// When the last command started,
    /// as Unix epoch milliseconds,
    /// or `None` when no command ran.
    pub command_started_at_ms: Option<i64>,
    /// The current moment as Unix epoch milliseconds,
    /// used for the clock and the duration.
    pub now_ms: i64,
    /// How many background jobs the shell holds,
    /// shown when at least one.
    pub background_jobs: usize,
    /// The folder the prompt shows and whose Git files and configuration switches are read.
    pub working_folder: PathBuf,
    /// The user's home folder contracted to `~` in the folder segment,
    /// or `None` without one.
    pub home_folder: Option<PathBuf>,
    /// Whether the process runs as root,
    /// which colours the user segment purple instead of yellow.
    pub user_is_root: bool,
    /// The prepared configuration with its lines and segment settings.
    pub configuration: Configuration,
    /// The values known when the prompt appeared.
    pub known_at_once: SegmentsKnownAtOnce,
    /// Fresh results present in this prompt's results folder,
    /// keyed by segment name.
    pub results: BTreeMap<String, String>,
    /// Last shown texts kept in the folder's state file,
    /// keyed by segment name.
    pub last_values: BTreeMap<String, String>,
    /// The rows remembered for this folder and width,
    /// or `None` for a shell whose prompt grows freely.
    /// Why:
    /// Bash and PowerShell reserve this count,
    /// and the layout pads with blank rows above the content to fill it.
    pub reserved_rows: Option<usize>,
}

/// What:
/// The rows a render produced and how many rows the layout produced.
/// Why:
/// The rows are printed to the shell,
/// and the needed count is recorded in the state file for the next prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PromptRenderAnswer = { rows: string[]; neededRows: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PromptRenderAnswer {
    /// The encoded rows to print,
    /// one per output line.
    pub rows: Vec<String>,
    /// The content row count the layout needed before blank reserved rows,
    /// which the state file records for the next prompt.
    pub needed_rows: usize,
}

/// What:
/// Turns the shell name a person passes on the command line into a `PromptShell`.
/// `&str` is borrowed argument text (sibling:
/// `String`,
/// owned);
/// `Result<PromptShell, String>` is the chosen shell or one error message
/// (sibling:
/// `Option<PromptShell>` could not say what value was expected).
/// Why:
/// Clap's value parser uses this so a mistyped shell name prints the accepted names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePromptShell(name: string): PromptShell | Error {
///   switch (name) { case 'bash': return 'bash'; ... default: return new Error(...); }
/// }
/// ```
pub fn parse_prompt_shell(name: &str) -> Result<PromptShell, String> {
    // What:
    // `match name` maps each accepted spelling to its shell enum value.
    // Why:
    // The command line accepts one word per supported shell, plus `pwsh` for PowerShell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) { ... }
    // ```
    return match name {
        "bash" => Ok(PromptShell::Bash),
        "zsh" => Ok(PromptShell::Zsh),
        "fish" => Ok(PromptShell::Fish),
        "powershell" | "pwsh" => Ok(PromptShell::PowerShell),
        // What:
        // `Err(format!(...))` constructs the failure variant with the accepted names listed.
        // Why:
        // Clap prints this message beside the bad option so a person sees what to type instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: throw new Error(`unknown shell ${name}: expected bash, zsh, fish or powershell`);
        // ```
        other => Err(format!(
            "unknown shell {other}: expected bash, zsh, fish or powershell"
        )),
    };
}
