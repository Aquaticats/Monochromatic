//! What:
//!  The `clap` grammar for the removal-force guest driver's command line.
//! Why:
//!  The Rust driver takes its documented step and flags through one typed
//!  parser while keeping the legacy TypeScript defaults and validation in
//!  the options module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The legacy driver reads process.argv.slice(2) by hand, with one step word and flags after it.
//! ```

/// Import `Parser`,
/// the clap derive trait that builds a typed command line.
/// What:
///     `Parser` generates `try_parse_from` and `parse` from the field
///     attributes of one struct (sibling builder calls build the grammar by
///     hand for programs that learn their flags at runtime).
/// Why:
///     Every removal-force flag is fixed,
/// so one struct keeps the grammar,
///     the help text and the typed command in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Parser } from 'clap';
/// ```
use clap::Parser;

/// What:
///  One parsed removal-force guest command:
///  the step word,
///  the shared driver flags,
///  and this driver's `--fresh` and `--arms` flags.
///  Optional fields use `Option<String>` so absence stays distinct until the
///  defaults are applied (siblings `String` would force a default in clap).
/// Why:
///  `run_removal_force_command` takes this typed record and preserves the
///  TypeScript validation order for backend,
///  arm names and step dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalForceCommand = {
///   step?: string;
///   name?: string;
///   logDir?: string;
///   keepGuest: boolean;
///   fresh: boolean;
///   arms?: string;
///   backend?: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Parser)]
#[command(
    name = "check_guest_removal_force",
    about = "Drive the forced removal's guest arms in a throwaway guest.",
    long_about = None,
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct RemovalForceCommand {
    /// What:
    ///  The step word,
    ///  absent when the command line names none;
    ///  `Option<String>` keeps absence distinct so the driver reports the
    ///  captured empty-step sentence.
    /// Why:
    ///  The driver dispatches on this word after backend and arm validation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step?: string;
    /// ```
    #[arg(value_name = "STEP", allow_hyphen_values = true)]
    pub step: Option<String>,
    /// What:
    ///  The guest name from `--name`,
    ///  absent so the default name applies;
    ///  `Option<String>` owns the parsed text when present.
    /// Why:
    ///  Every guest command and script names this guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name?: string;
    /// ```
    #[arg(long = "name", value_name = "GUEST")]
    pub name: Option<String>,
    /// What:
    ///  The host log folder from `--log-dir`,
    ///  absent so the default package target folder applies.
    /// Why:
    ///  The driver creates this folder and writes every host log in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// logDir?: string;
    /// ```
    #[arg(long = "log-dir", value_name = "FOLDER")]
    pub log_dir: Option<String>,
    /// What:
    ///  Whether `--keep-guest` was given,
    ///  a plain `bool` because presence is the whole answer.
    /// Why:
    ///  A whole run keeps its guest for inspection when this is set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keepGuest: boolean;
    /// ```
    #[arg(long = "keep-guest")]
    pub keep_guest: bool,
    /// What:
    ///  Whether `--fresh` was given,
    ///  a plain `bool` because presence is the whole answer.
    /// Why:
    ///  The build script removes the guest's old crate folder first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fresh: boolean;
    /// ```
    #[arg(long = "fresh")]
    pub fresh: bool,
    /// What:
    ///  The comma-separated arm words from `--arms`,
    ///  absent so the whole catalog is selected;
    ///  `Option<String>` keeps absence distinct from an empty word.
    /// Why:
    ///  `selected_arms` validates the word and returns catalog order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arms?: string;
    /// ```
    #[arg(long = "arms", value_name = "LIST")]
    pub arms: Option<String>,
    /// What:
    ///  The backend word from `--backend`,
    ///  absent so `MVM_BACKEND` may name the backend;
    ///  `Option<String>` keeps unknown words for the captured refusal sentence.
    /// Why:
    ///  Backend resolution reads this word before any arm or step validation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// backend?: string;
    /// ```
    #[arg(long = "backend", value_name = "BACKEND")]
    pub backend: Option<String>,
}

/// What:
///  Parse the argument words after the program name into a typed command.
///  `argv: &[String]` borrows the caller's words for this parse and the result
///  owns the parsed strings (sibling `Vec<String>` would consume the caller).
/// Why:
///  The binary lets clap print usage errors while tests and other callers
///  read the `Result` without exiting the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCommand(argv: readonly string[]): RemovalForceCommand
/// ```
pub fn parse_removal_force_command(argv: &[String]) -> Result<RemovalForceCommand, clap::Error> {
    // What: Reserve room for the program word plus every argument word.
    // Why: `try_parse_from` expects the program name at index zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['check_guest_removal_force', ...argv];
    // ```
    let mut words: Vec<String> = Vec::with_capacity(argv.len() + 1);
    // What: Push clap's command name first.
    // Why: Clap uses it in usage diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push('check_guest_removal_force');
    // ```
    words.push(String::from("check_guest_removal_force"));
    // What: Append every caller word after the program name.
    // Why: Clap parses the complete argv array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(...argv);
    // ```
    words.extend(argv.iter().cloned());
    // What: Parse into the typed command without exiting on refusal.
    // Why: The caller decides how to report a grammar error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.parse(words);
    // ```
    return RemovalForceCommand::try_parse_from(words);
}
