//! What:
//!  Clap command lines for the base image CLI entry points.
//! Why:
//!  `build-git-test-image.ts` and `native-test-base-download-control.ts` share the
//!  `--memory`,
//!  `--cpus` and `--pids-limit` options and each accepts one extra option;
//!  clap builds the typed flags while the shared parser supplies exact container refusals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseContainerLimitOptions } from './container-limits.ts';
//! ```

/// Import the shared container limit options record.
///
/// What:
///     `ContainerOptionOverrides` holds the three repeated limit flags;
///     its sibling three local vectors would repeat the clap attributes.
/// Why:
///     the shared overrides validate through the shared limit rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseContainerLimitOptions } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_clap::ContainerOptionOverrides;
/// Import the shared container limit parser for fallback leftovers.
///
/// What:
///     `parse_container_limit_options` and its input type recover the exact leftover words of the TypeScript parser;
///     its sibling a hand parser would duplicate the shared grammar.
/// Why:
///     clap rejects unknown options before the command's own extra-argument sentence,
///     so the fallback extracts the same leftover words the TypeScript reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions({ options, acceptPidsLimit: true })
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    parse_container_limit_options,
};
/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` carries the shared tooling class name and sentence;
///     its sibling `String` would lose the captured class name.
/// Why:
///     invalid limit values are refused with the shared `CargoMutantsToolingError` shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import clap's parser derive and append action.
///
/// What:
///     `Parser` generates the argument parser from the struct fields,
///     and `ArgAction::Append` keeps every repeated limit option;
///     their sibling `Set` would keep only the last value and hide repeats.
/// Why:
///     the TypeScript parser lets the last repeat win and passes bad repeats to validation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::{
    ArgAction,
    Parser,
};

/// What:
///  `BuildTestImageArguments` is the clap grammar of `build-git-test-image`.
/// Why:
///  the command accepts only the three limit flags and refuses any other words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { limits, rest: extra } = parseContainerLimitOptions({ options, acceptPidsLimit: true });
/// ```
#[derive(Debug, Clone, Default, Parser)]
#[command(
    name = "build-git-test-image.ts",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct BuildTestImageArguments {
    /// Repeated `--memory` values with a missing value read as empty text.
    #[arg(long = "memory", value_name = "SIZE", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub memory: Vec<String>,
    /// Repeated `--cpus` values with a missing value read as empty text.
    #[arg(long = "cpus", value_name = "COUNT", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub cpus: Vec<String>,
    /// Repeated `--pids-limit` values with a missing value read as empty text.
    #[arg(long = "pids-limit", value_name = "COUNT", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub pids_limit: Vec<String>,
    /// Words the command does not accept and refuses as one extra-argument sentence.
    #[arg(value_name = "extra", num_args = 0.., trailing_var_arg = true, allow_hyphen_values = true)]
    pub extra: Vec<String>,
}

/// What:
///  `DownloadControlArguments` is the clap grammar of the download control.
/// Why:
///  the control adds `--base-image` to the shared limit flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { limits, rest: remaining } = parseContainerLimitOptions({ options, acceptPidsLimit: true });
/// ```
#[derive(Debug, Clone, Default, Parser)]
#[command(
    name = "native-test-base-download-control.ts",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct DownloadControlArguments {
    /// Repeated `--memory` values with a missing value read as empty text.
    #[arg(long = "memory", value_name = "SIZE", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub memory: Vec<String>,
    /// Repeated `--cpus` values with a missing value read as empty text.
    #[arg(long = "cpus", value_name = "COUNT", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub cpus: Vec<String>,
    /// Repeated `--pids-limit` values with a missing value read as empty text.
    #[arg(long = "pids-limit", value_name = "COUNT", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub pids_limit: Vec<String>,
    /// Repeated `--base-image` references with a missing value read as empty text.
    #[arg(long = "base-image", value_name = "REFERENCE", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub base_image: Vec<String>,
    /// Words the control does not accept and refuses as one extra-argument sentence.
    #[arg(value_name = "extra", num_args = 0.., trailing_var_arg = true, allow_hyphen_values = true)]
    pub extra: Vec<String>,
}

/// What:
///  Recovers the TypeScript parser's leftover words when clap saw an unknown option.
/// Why:
///  clap refuses an unknown option itself while the captured command reports it in its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions({ options, acceptPidsLimit: true }).rest
/// ```
fn leftover_words(arguments: &[String]) -> Vec<String> {
    // What: `empty` is the empty valueless-flag list the input record borrows.
    // Why:  The captured commands declare no valueless flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const valuelessFlags = [];
    // ```
    let empty: Vec<String> = Vec::new();
    // What: `input` holds the raw arguments and parser switches.
    // Why:  The shared parser knows which options consume a following word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = { options: arguments, acceptPidsLimit: true, valuelessFlags: empty };
    // ```
    let input = ParseContainerLimitOptionsInput {
        options: arguments,
        accept_pids_limit: true,
        valueless_flags: empty.as_slice(),
    };
    // What: `match` returns the parsed leftover words or the raw arguments.
    // Why:  An invalid limit value is handled by the caller's own validation path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return parseContainerLimitOptions(input).rest; } catch { return [...arguments]; }
    // ```
    return match parse_container_limit_options(&input) {
        Ok(parsed) => parsed.rest,
        Err(_error) => arguments.to_vec(),
    };
}

/// What:
///  Parses `build-git-test-image` arguments with clap.
/// Why:
///  the command validates the limits through the shared overrides after clap reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { limits, rest: extra } = parseContainerLimitOptions({ options, acceptPidsLimit: true });
/// ```
pub fn parse_build_test_image_arguments(
    arguments: &[String]
) -> Result<BuildTestImageArguments, BaseImageCommandError> {
    // What: `with_program` adds clap's expected program name before the arguments.
    // Why:  clap's parser takes the executable word first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['build-git-test-image.ts', ...arguments];
    // ```
    let mut with_program: Vec<String> = vec![String::from("build-git-test-image.ts")];
    // What: `.extend` copies every command-line word after the program name.
    // Why:  The caller keeps its slice unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withProgram.push(...arguments);
    // ```
    with_program.extend(arguments.iter().cloned());
    // What: `match` maps a clap refusal to the command's leftover handling.
    // Why:  Unknown options must reach the extra-argument sentence as the TypeScript does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return BuildTestImageArguments.parse(withProgram); } catch (error) { ... }
    // ```
    return match BuildTestImageArguments::try_parse_from(with_program) {
        Ok(parsed) => Ok(parsed),
        Err(error) => {
            // What: `if` treats an unknown argument as extra words.
            // Why:  The TypeScript reports that word in its own sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error kind is unknown argument) return { memory: [], cpus: [], pidsLimit: [], extra: leftoverWords(arguments) };
            // ```
            if error.kind() == clap::error::ErrorKind::UnknownArgument {
                // What: returns a record whose extra words are the shared parser's leftovers.
                // Why:  The command refuses it before limits are used.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { memory: [], cpus: [], pidsLimit: [], extra: leftoverWords(arguments) };
                // ```
                return Ok(BuildTestImageArguments {
                    memory: Vec::new(),
                    cpus: Vec::new(),
                    pids_limit: Vec::new(),
                    extra: leftover_words(arguments),
                });
            }
            // What: returns any other clap refusal as an ordinary Error.
            // Why:  A malformed command line must still fail.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(error.message);
            // ```
            Err(BaseImageCommandError::other(error.to_string()))
        }
    };
}

/// What:
///  Parses the download control's arguments with clap.
/// Why:
///  the control accepts `--base-image` beside the shared limit flags and refuses other words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { limits, rest: remaining } = parseContainerLimitOptions({ options, acceptPidsLimit: true });
/// ```
pub fn parse_download_control_arguments(
    arguments: &[String]
) -> Result<DownloadControlArguments, BaseImageCommandError> {
    // What: `with_program` adds clap's expected program name before the arguments.
    // Why:  clap's parser takes the executable word first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['native-test-base-download-control.ts', ...arguments];
    // ```
    let mut with_program: Vec<String> =
        vec![String::from("native-test-base-download-control.ts")];
    // What: `.extend` copies every command-line word after the program name.
    // Why:  The caller keeps its slice unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withProgram.push(...arguments);
    // ```
    with_program.extend(arguments.iter().cloned());
    // What: `match` maps a clap refusal to the control's leftover handling.
    // Why:  Unknown options belong in the control's own extra-argument sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return DownloadControlArguments.parse(withProgram); } catch (error) { ... }
    // ```
    return match DownloadControlArguments::try_parse_from(with_program) {
        Ok(parsed) => Ok(parsed),
        Err(error) => {
            // What: `if` treats an unknown argument as extra words.
            // Why:  The TypeScript reports those words itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error kind is unknown argument) return { ...empty, extra: leftoverWords(arguments) };
            // ```
            if error.kind() == clap::error::ErrorKind::UnknownArgument {
                // What: returns a record carrying only the leftover words.
                // Why:  The control refuses it before any image work.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { memory: [], cpus: [], pidsLimit: [], baseImage: [], extra: leftoverWords(arguments) };
                // ```
                return Ok(DownloadControlArguments {
                    memory: Vec::new(),
                    cpus: Vec::new(),
                    pids_limit: Vec::new(),
                    base_image: Vec::new(),
                    extra: leftover_words(arguments),
                });
            }
            // What: returns any other clap refusal as an ordinary Error.
            // Why:  A malformed command line must still fail.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(error.message);
            // ```
            Err(BaseImageCommandError::other(error.to_string()))
        }
    };
}

/// What:
///  Validates the clap limit fields through the shared overrides.
/// Why:
///  accepted forms and refusal sentences come from the shared container options crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// overrides.toLimits({ acceptPidsLimit: true, base: defaultContainerLimits });
/// ```
pub fn limits_from_overrides(
    memory: &[String],
    cpus: &[String],
    pids_limit: &[String],
) -> Result<monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits, BaseImageCommandError> {
    // What: `overrides` rebuilds the shared record from the three clap fields.
    // Why:  The shared validation applies the last repeat and exact diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overrides = { memory, cpus, pidsLimit };
    // ```
    let overrides: ContainerOptionOverrides = ContainerOptionOverrides {
        // What: `.to_vec` copies the repeated memory values into the shared record.
        // Why:  The shared record owns its value lists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // memory: [...memory]
        // ```
        memory: memory.to_vec(),
        cpus: cpus.to_vec(),
        pids_limit: pids_limit.to_vec(),
    };
    // What: `match` validates the overrides over the shared defaults.
    // Why:  The command throws the shared tooling error on a bad value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return overrides.toDefaultLimits(true);
    // ```
    return match overrides.to_default_limits(true) {
        Ok(limits) => Ok(limits),
        Err(error) => {
            // What: returns the shared error with its captured class name and sentence.
            // Why:  Negative limit paths keep `CargoMutantsToolingError`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            Err(BaseImageCommandError::named(
                error.name(),
                error.to_string(),
            ))
        }
    };
}
