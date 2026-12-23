//! What:
//!  The command line of the split remaining-rounds command:
//!  `--repository <path>`,
//!  clap option parsing and the captured refusal sentences.
//! Why:
//!  A refusal names the refused input rather than reading a mistyped option
//!  as a positional word.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateOptions({ argv, knownOptions: ['--repository'] });
//! ```

/// Import clap's parser derive.
use clap::Parser;
/// Import the existing gate option grammar and refusals.
use crate::gate_scope_cli_options::{
    clap_refusal,
    repeated_option_refusal,
};
/// Import the shared option reader of the gate commands.
///
/// What:
///     `parse_gate_options` splits a command line into named values and positionals,
///     checking repeats and stopping options at `--`;
///     its sibling clap alone would accept a flag this command knows to refuse.
/// Why:
///     the command reads its arguments through the same grammar as the gate commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGateOptions } from './gate-verdict-arguments.ts';
/// ```
use crate::gate_verdict_arguments::parse_gate_options;
/// Import the gate refusal type.
use crate::gate_verdict_error::NativeGateError;

/// What:
///  The option that points the reading at another copy of the tree.
/// Why:
///  Planted controls and other checkouts use this option,
///  and the command's refusal lists it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryOption = '--repository';
/// ```
pub const REPOSITORY_OPTION: &str = "--repository";

/// What:
///  How the command is called,
///  which a positional refusal prints.
/// Why:
///  The sentence matches the captured command output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = `usage: split:left [--repository <path>]`;
/// ```
pub const USAGE: &str = "usage: split:left [--repository <path>]";

/// The options the command knows,
/// in refusal order.
const KNOWN_OPTIONS: [&str; 1] = [REPOSITORY_OPTION];

/// What:
///  The options of the command as clap reads them.
/// Why:
///  Clap parses the long repository option and any positionals the command
///  then refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions: ['--repository'] });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "split:left", disable_help_flag = true, disable_version_flag = true)]
pub struct SplitRemainingCommandOptions {
    /// The tree the reading points at.
    #[arg(long = "repository", value_name = "path")]
    pub repository: Option<String>,
    /// Positional words,
    /// which the command refuses.
    #[arg(value_name = "positional")]
    pub positionals: Vec<String>,
}

/// What:
///  Parse the command line with clap and the shared gate refusals.
/// Why:
///  Repeated flags are refused before the parse,
///  and an unknown option,
///  missing value or ambiguous value keeps the captured sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions: ['--repository'] });
/// ```
pub fn parse_options(
    argv: &[String],
) -> Result<SplitRemainingCommandOptions, NativeGateError> {
    if let Some(refusal) = repeated_option_refusal(argv, &KNOWN_OPTIONS) {
        return Err(refusal);
    }
    match parse_gate_options(argv, &KNOWN_OPTIONS) {
        Err(refusal) => {
            return Err(refusal);
        }
        Ok(_validated) => {}
    }
    // The argv clap reads, with the program name first.
    let mut with_program: Vec<String> = vec![String::from("split:left")];
    with_program.extend(argv.iter().cloned());
    return match SplitRemainingCommandOptions::try_parse_from(with_program) {
        Ok(parsed) => Ok(parsed),
        Err(error) => Err(clap_refusal(&error, &KNOWN_OPTIONS)),
    };
}

/// What:
///  Build the refusal for a command line that names positional words.
/// Why:
///  The command takes only options and refuses every positional word with its usage sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError(`split:left takes no positional words. ${usage}`);
/// ```
pub fn refuse_positional_words() -> NativeGateError {
    return NativeGateError::new(format!(
        "split:left takes no positional words. {USAGE}"
    ));
}
