//! What:
//!  Clap-backed command word collection for the fuzz controls executable.
//! Why:
//!  `planted-controls.ts` reads no command arguments and accepts any words passed after the program name,
//!  while this crate parses its command arguments with clap.
//!  Collecting every word through clap keeps the shared parser while preserving the ignored-arguments contract.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.argv.slice(2); // read by no code in planted-controls.ts
//! ```

/// What:
///  `FuzzControlsExecutableError` carries the typed refusal when clap cannot collect the words.
/// Why:
///  The runner reports a collection failure with the plain Error class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // clap parse failure becomes an Error
/// ```
use crate::fuzz_controls_executable_error::FuzzControlsExecutableError;
/// What:
///  `Arg`,
///  `ArgAction` and `Command` build one clap parser without a derive struct.
///  Their sibling `Parser` derive would declare fields only to discard them.
/// Why:
///  The executable accepts and ignores every command word,
///  so one catch-all trailing argument expresses that.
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
///  `EXECUTABLE_PROGRAM_NAME` is the name clap uses in its usage and diagnostics.
///  Its sibling a caller-supplied name would let tests and production spell different names.
/// Why:
///  The runnable binary is named `run_fuzz_controls`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programName = 'run_fuzz_controls';
/// ```
pub const EXECUTABLE_PROGRAM_NAME: &str = "run_fuzz_controls";

/// What:
///  `accept_arguments` parses every command word with clap and discards the collected list.
///  It disables clap's help and version flags so `--help` stays an ignored word like every other argument.
/// Why:
///  The executable keeps the TypeScript script's contract that extra command words change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignored = process.argv.slice(2);
/// ```
pub fn accept_arguments(
    program_name: &'static str,
    arguments: &[String],
) -> Result<(), FuzzControlsExecutableError> {
    // What: `words` starts with the program name clap expects as the first element.
    // Why:  clap reads the first word as argv[0] and every later word as an argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [programName, ...arguments];
    // ```
    let mut words: Vec<String> = Vec::<String>::with_capacity(arguments.len() + 1);
    words.push(String::from(program_name));
    for argument in arguments {
        words.push(argument.clone());
    }
    // What: Build clap's command with disabled help and version flags and one catch-all argument.
    // Why:  A hyphen-starting word such as `--help` must be collected as an ignored word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = clap.command(programName).disableHelpFlag().disableVersionFlag()
    //   .arg(clap.arg('arguments').multiple().allowHyphenValues().trailing());
    // ```
    let matches = match Command::new(program_name)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("arguments")
                .num_args(0..)
                .action(ArgAction::Append)
                .allow_hyphen_values(true)
                .trailing_var_arg(true),
        )
        .try_get_matches_from(words)
    {
        Ok(found) => found,
        Err(error) => {
            // What: Return the typed arguments refusal with clap's diagnostic text.
            // Why:  The runner prints it through the standard error sink.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(error.message);
            // ```
            return Err(FuzzControlsExecutableError::arguments(error.to_string()));
        }
    };
    // What: Read every collected argument value so the collection is not skipped.
    // Why:  Clap already accepted the complete word list and the executable ignores their values as TypeScript does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const value of matches.getMany('arguments') ?? []) ignore(value);
    // ```
    if let Some(values) = matches.get_many::<String>("arguments") {
        for _value in values {}
    }
    // What: Return success after clap accepted every word.
    // Why:  The workflow starts only after argument collection completes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
