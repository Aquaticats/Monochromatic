//! What:
//!  Clap-backed raw argument collection for the two proof command entries.
//! Why:
//!  The package parses command arguments with clap,
//!  while the TypeScript pair readers are the compatibility contract for accepted flags,
//!  last-wins repeats and negative paths;
//!  clap receives the process words and the pair reader interprets them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.argv.slice(2);
//! ```

/// What:
///  `ServiceManagerProofError` is the refusal a command entry reports when clap cannot read the words.
///  Its sibling a plain `String` would lose the error class fixtures compare.
/// Why:
///  both proof command entries return it,
///  so a rejected word surfaces as the same typed refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `clap` is the most used command line parser for Rust:
///  one description of the arguments gives the program its parsing,
///  help and refusals,
///  written here as `Arg`,
///  `ArgAction` and `Command` calls.
///  Its sibling the raw `std::env::args` would not enforce any argument shape.
/// Why:
///  the proof command entry names an argument collector that accepts every word,
///  including words starting with a hyphen,
///  and clap is the parser the package already uses for its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::{
    Arg,
    ArgAction,
    Command,
};

/// What:
///  `raw_command_arguments` parses the process arguments with clap into the raw word list.
/// Why:
///  Using clap for argument collection keeps the command entry on the shared
///  parser while preserving the TypeScript pair semantics exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
pub fn raw_command_arguments(
    program_name: &'static str,
    argv: &[String],
) -> Result<Vec<String>, ServiceManagerProofError> {
    let mut words: Vec<String> = vec![program_name.to_owned()];
    words.extend(argv.iter().cloned());
    let collected = Command::new(program_name)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("arguments")
                .num_args(0..)
                .action(ArgAction::Append)
                .allow_hyphen_values(true)
                .trailing_var_arg(true),
        )
        .try_get_matches_from(words);
    return match collected {
        Ok(matches) => {
            let mut arguments: Vec<String> = Vec::new();
            if let Some(values) = matches.get_many::<String>("arguments") {
                for value in values {
                    arguments.push(value.clone());
                }
            }
            Ok(arguments)
        }
        Err(error) => Err(ServiceManagerProofError::new(error.to_string())),
    };
}
