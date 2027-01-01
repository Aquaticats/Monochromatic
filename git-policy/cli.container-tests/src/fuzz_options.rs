//! What:
//!  The command-line options of the fuzz container campaign and their validation.
//! Why:
//!  Every option is checked before any build or container starts,
//!  and the Rust frontend needs the same accepted targets,
//!  seconds range and rejection sentences as the TypeScript planner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseOptions, targets, type FuzzTarget } from './fuzz-options.ts';
//! ```

/// What:
///  `Parser` is the clap trait whose derive on a struct generates the command parser.
///  clap is the standard Rust command-line parser;
///  it turns a typed struct into accepted options,
///  generated help and usage errors.
/// Why:
///  The repository's flag-parsing decision names clap for Rust commands,
///  so the fuzz command arguments stay a typed parser rather than an ad hoc loop.
///  clap's alternative builder API describes a command with function calls;
///  the derive keeps the option fields beside their declarations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// What:
///  `fmt` supplies `Display` and `Formatter` for the exact rejection sentences.
/// Why:
///  The TypeScript error messages are checked by fixtures and printed to callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use std::fmt;

/// What:
///  `javascript_number_to_f64` converts an option text with JavaScript's `Number` rules.
/// Why:
///  `--seconds-per-target=0x10` and `--seconds-per-target= 5 ` are accepted by the TypeScript parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascriptNumberToF64 } from './fuzz_options_javascript_number.rs';
/// ```
use crate::fuzz_options_javascript_number::javascript_number_to_f64;
/// What:
///  `FuzzTarget` and `TARGETS` are the registered target record and ordered table,
///  and `target_is_registered` checks one requested target name.
/// Why:
///  The parser filters the table and names every unknown requested target in its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TARGETS, type FuzzTarget, targetIsRegistered } from './fuzz-options.ts';
/// ```
use crate::fuzz_options_targets::{
    FuzzTarget,
    TARGETS,
    target_is_registered,
};

/// What:
///  `BUILD_ONLY_OPTION` is the exact flag that stops the campaign after building.
/// Why:
///  The TypeScript parser accepts only this spelling and rejects `--build-only=true`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildOnlyOption = '--build-only';
/// ```
const BUILD_ONLY_OPTION: &str = "--build-only";
/// What:
///  `SECONDS_OPTION_PREFIX` is the option prefix for the per-target time limit.
/// Why:
///  The equals sign is part of the accepted spelling in the TypeScript parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const secondsOption = '--seconds-per-target=';
/// ```
const SECONDS_OPTION_PREFIX: &str = "--seconds-per-target=";
/// What:
///  `TARGETS_OPTION_PREFIX` is the option prefix for the comma-separated target list.
/// Why:
///  Only values attached after this equals sign are accepted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targetsOption = '--targets=';
/// ```
const TARGETS_OPTION_PREFIX: &str = "--targets=";

/// What:
///  `DEFAULT_SECONDS_PER_TARGET` is the seconds each target fuzzes when no option is given.
///  `u32` is the whole-number type used for the bounded seconds value (siblings `u64`,
///  `usize`,
///  `i32`).
/// Why:
///  The accepted maximum is 86,400,
///  so a 32-bit unsigned value holds every accepted answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultSecondsPerTarget = 30;
/// ```
pub const DEFAULT_SECONDS_PER_TARGET: u32 = 30;
/// What:
///  `MAX_SECONDS_PER_TARGET` is the largest accepted per-target time limit,
///  one day.
/// Why:
///  The TypeScript parser refuses any larger number with the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maxSecondsPerTarget = 86_400;
/// ```
pub const MAX_SECONDS_PER_TARGET: u32 = 86_400;

/// What:
///  `FuzzOptionsCommand` is the clap description of the accepted argument shapes.
/// Why:
///  clap gathers repeated options in argument order and records presence of the build flag,
///  so the parser can keep the first repeat as the TypeScript code does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandLine = { buildOnly: boolean; seconds: string[]; targets: string[] };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "git-policy-cli-fuzz",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct FuzzOptionsCommand {
    /// What:
    ///  `build_only: u8` counts `--build-only` occurrences.
    ///  `u8` is the count type clap's `Count` action uses (siblings `bool`,
    ///  `usize`).
    /// Why:
    ///  The TypeScript option is a presence check,
    ///  so any count above zero is true.
    #[arg(long = "build-only", action = clap::ArgAction::Count)]
    build_only: u8,
    /// What:
    ///  `seconds_per_target: Vec<String>` keeps every attached value of
    ///  `--seconds-per-target=<seconds>` (sibling `&[String]` is borrowed,
    ///  `Option<String>` keeps one).
    /// Why:
    ///  The TypeScript parser reads only the first repeat and converts its text with `Number`.
    #[arg(
        long = "seconds-per-target",
        value_name = "seconds",
        require_equals = true,
        allow_hyphen_values = true,
        action = clap::ArgAction::Append
    )]
    seconds_per_target: Vec<String>,
    /// What:
    ///  `targets: Vec<String>` keeps every attached value of `--targets=<name,...>`.
    ///  Its sibling `Option<String>` keeps only one repeat.
    /// Why:
    ///  The TypeScript parser reads only the first repeat and validates every comma-separated name.
    #[arg(
        long = "targets",
        value_name = "name,...",
        require_equals = true,
        allow_hyphen_values = true,
        action = clap::ArgAction::Append
    )]
    targets: Vec<String>,
}

/// What:
///  `FuzzOptions` is the validated command line of the campaign.
/// Why:
///  The frontend reads the build-only switch,
///  the seconds each target fuzzes and the chosen targets from one typed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzOptions = {
///   readonly buildOnly: boolean;
///   readonly secondsPerTarget: number;
///   readonly selectedTargets: readonly FuzzTarget[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzOptions {
    /// Whether the campaign stops after building the instrumented targets.
    pub build_only: bool,
    /// Seconds each selected target fuzzes.
    pub seconds_per_target: u32,
    /// Selected targets in registration order.
    pub selected_targets: Vec<FuzzTarget>,
}

/// What:
///  `FuzzOptionsError` is the typed rejection of a command line.
/// Why:
///  Callers can distinguish the three refusals without parsing their messages,
///  while the messages stay byte-identical to the TypeScript errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzOptionsError =
///   | { kind: 'arguments' }
///   | { kind: 'seconds' }
///   | { kind: 'unknown-targets'; names: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FuzzOptionsError {
    /// The command line held an option or positional word the parser does not accept.
    ArgumentsNotAccepted,
    /// The seconds value was not a whole number from 1 to 86,400.
    SecondsOutOfRange,
    /// One or more requested target names are not registered.
    UnknownTargets {
        /// The unknown names in command-line order,
        /// repeats included.
        names: Vec<String>,
    },
}

/// What:
///  `impl FuzzOptionsError` names and explains each option refusal:
///  `name` gives the TypeScript class name and `message` the sentence without it.
/// Why:
///  the captured output prints both,
///  and the corpus compares them for each refused option word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl FuzzOptionsError {
    /// What:
    ///  Return the TypeScript error class name for this refusal.
    /// Why:
    ///  Every option refusal is a `NativeVerificationError` in the TypeScript parser.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeVerificationError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }
}

/// What:
///  `impl Display for FuzzOptionsError` writes the exact sentence for the error kind.
/// Why:
///  a caller or test comparing the message prints the error with `{}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for FuzzOptionsError {
    /// What:
    ///  Write the exact TypeScript rejection sentence for this error kind.
    /// Why:
    ///  The frontend and tests compare the printed sentence,
    ///  and each kind has one stable wording.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match the three failure kinds to their sentence.
        // Why:  Unknown targets also include the requested names in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'arguments') return 'Only ... are accepted.';
        // if (kind === 'seconds') return '--seconds-per-target=<seconds> must be a whole number from 1 to 86400.';
        // return `Unknown fuzz targets: ${names.join(', ')}.`;
        // ```
        match self {
            FuzzOptionsError::ArgumentsNotAccepted => {
                return formatter.write_str(
                    "Only --build-only, --seconds-per-target=<seconds> and --targets=<name,...> are accepted.",
                );
            }
            FuzzOptionsError::SecondsOutOfRange => {
                return formatter.write_str(
                    "--seconds-per-target=<seconds> must be a whole number from 1 to 86400.",
                );
            }
            FuzzOptionsError::UnknownTargets {
                names,
            } => {
                return write!(formatter, "Unknown fuzz targets: {}.", names.join(", "));
            }
        }
    }
}

/// What:
///  `impl Error for FuzzOptionsError` makes the option refusal a standard Rust error so `?` accepts it.
/// Why:
///  option parsing answers `Result<_, FuzzOptionsError>` and the fuzz command lifts it into its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for FuzzOptionsError {}

/// What:
///  `is_accepted_option` tells whether one word has a shape the TypeScript parser accepts.
/// Why:
///  The TypeScript parser rejects every word outside its three option spellings
///  before reading any value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAcceptedOption(argument: string): boolean {
///   return argument === '--build-only' || argument.startsWith('--seconds-per-target=') || argument.startsWith('--targets=');
/// }
/// ```
fn is_accepted_option(argument: &str) -> bool {
    return argument == BUILD_ONLY_OPTION
        || argument.starts_with(SECONDS_OPTION_PREFIX)
        || argument.starts_with(TARGETS_OPTION_PREFIX);
}

/// What:
///  `seconds_of` validates the first `--seconds-per-target` value.
/// Why:
///  An absent value takes the default,
///  and a present value must convert to a whole number from 1 to 86,400.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondsOf(text?: string): number {
///   const seconds = text === undefined ? defaultSecondsPerTarget : Number(text);
///   if (!Number.isSafeInteger(seconds) || seconds < 1 || seconds > maxSecondsPerTarget)
///     throw new NativeVerificationError('--seconds-per-target=<seconds> must be a whole number from 1 to 86400.');
///   return seconds;
/// }
/// ```
fn seconds_of(text: Option<&str>) -> Result<u32, FuzzOptionsError> {
    // What: Match absence to the default and presence to the JavaScript number conversion.
    // Why:  The same conversion decides whether a text is a whole number in range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = text === undefined ? defaultSecondsPerTarget : Number(text);
    // ```
    let seconds: f64 = match text {
        Some(value) => {
            // What: Match the conversion's absent result as an out-of-range refusal.
            // Why:  NaN cannot be a safe whole number in the accepted range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parsed = Number(value);
            // if (Number.isNaN(parsed)) throw new NativeVerificationError(...);
            // ```
            match javascript_number_to_f64(value) {
                Some(number) => number,
                None => {
                    return Err(FuzzOptionsError::SecondsOutOfRange);
                }
            }
        }
        None => f64::from(DEFAULT_SECONDS_PER_TARGET),
    };
    // What: Reject non-finite, fractional and out-of-range values in one check.
    // Why:  Every accepted answer fits the whole range 1 to 86,400.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isSafeInteger(seconds) || seconds < 1 || seconds > maxSecondsPerTarget) throw ...;
    // ```
    if !seconds.is_finite()
        || seconds.fract() != 0.0
        || seconds < 1.0
        || seconds > f64::from(MAX_SECONDS_PER_TARGET)
    {
        return Err(FuzzOptionsError::SecondsOutOfRange);
    }
    // What: `answers` is the accepted whole number narrowed to `u32`.
    // Why:  The range check above proves the cast keeps the value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds;
    // ```
    let answers: u32 = seconds as u32;
    return Ok(answers);
}

/// What:
///  `targets_of` validates the first `--targets` list and returns targets in registration order.
/// Why:
///  Repeats collapse,
///  unknown names are reported in request order,
///  and absence selects every registered target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetsOf(text?: string): readonly FuzzTarget[] {
///   if (text === undefined) return targets;
///   const names = text.split(',');
///   const unknown = names.filter((name) => !targetIsRegistered(name));
///   if (unknown.length > 0) throw new NativeVerificationError(`Unknown fuzz targets: ${unknown.join(', ')}.`);
///   return targets.filter((target) => names.includes(target.name));
/// }
/// ```
fn targets_of(text: Option<&str>) -> Result<Vec<FuzzTarget>, FuzzOptionsError> {
    // What: `listing` is the requested text, absent when the option was not given.
    // Why:  Absence selects every registered target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = text;
    // ```
    let Some(listing) = text else {
        // What: `all` is every registered target cloned as owned table rows.
        // Why:  The returned list belongs to the caller and survives later parsing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return targets;
        // ```
        let all: Vec<FuzzTarget> = TARGETS.to_vec();
        return Ok(all);
    };
    // What: `names` holds each comma-separated request token, repeats included.
    // Why:  Duplicates vanish only when the selected targets are filtered in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = listing.split(',');
    // ```
    let mut names: Vec<&str> = Vec::<&str>::new();
    for name in listing.split(',') {
        names.push(name);
    }
    // What: `unknown` collects requested names with no registration.
    // Why:  The refusal names every unknown name in request order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unknown = names.filter((name) => !targetIsRegistered(name));
    // ```
    let mut unknown: Vec<String> = Vec::<String>::new();
    for name in &names {
        if !target_is_registered(name) {
            unknown.push(String::from(*name));
        }
    }
    if !unknown.is_empty() {
        // What: Wrap the unknown names in the typed refusal.
        // Why:  The caller gets the kind without reading the message text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Unknown fuzz targets: ${unknown.join(', ')}.`);
        // ```
        return Err(FuzzOptionsError::UnknownTargets {
            names: unknown,
        });
    }
    // What: `selected` keeps registered targets in registration order when requested.
    // Why:  A requested order cannot reorder the campaign table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return targets.filter((target) => names.includes(target.name));
    // ```
    let mut selected: Vec<FuzzTarget> = Vec::<FuzzTarget>::new();
    for target in TARGETS {
        if names.contains(&target.name) {
            selected.push(*target);
        }
    }
    return Ok(selected);
}

/// What:
///  `parse_options` validates the command line and returns the campaign plan.
/// Why:
///  The frontend passes the words after the program path and gets one typed value
///  or one typed refusal matching the TypeScript parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOptions(options: readonly string[]): {
///   buildOnly: boolean;
///   secondsPerTarget: number;
///   selectedTargets: readonly FuzzTarget[];
/// } {
///   if (!options.every(isAcceptedOption)) throw new NativeVerificationError('Only ... are accepted.');
///   return {
///     buildOnly: options.includes('--build-only'),
///     secondsPerTarget: secondsOf(valuesOf({ options, prefix: '--seconds-per-target=' })[0]),
///     selectedTargets: targetsOf(valuesOf({ options, prefix: '--targets=' })[0]),
///   };
/// }
/// ```
pub fn parse_options(options: &[String]) -> Result<FuzzOptions, FuzzOptionsError> {
    // What: Check every word has an accepted option shape before reading values.
    // Why:  The TypeScript parser rejects an unknown word before it validates a number or target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!options.every(isAcceptedOption)) throw new NativeVerificationError('Only ... are accepted.');
    // ```
    for argument in options {
        if !is_accepted_option(argument) {
            return Err(FuzzOptionsError::ArgumentsNotAccepted);
        }
    }
    // What: `argv` adds the synthetic program name clap expects before the caller's words.
    // Why:  The caller passes only options, matching the TypeScript function's input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['git-policy-cli-fuzz', ...options];
    // ```
    let mut argv: Vec<String> = Vec::<String>::with_capacity(options.len() + 1);
    argv.push(String::from("git-policy-cli-fuzz"));
    for argument in options {
        // What: Clone the caller's word into the argument list clap owns.
        // Why:  clap consumes the list and the caller keeps its slice unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // argv.push(argument);
        // ```
        argv.push(argument.clone());
    }
    // What: Parse the accepted shapes with clap.
    // Why:  clap supplies the typed option extraction and repeated-option lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = command.parse(argv);
    // ```
    let command: FuzzOptionsCommand = match FuzzOptionsCommand::try_parse_from(argv) {
        Ok(parsed) => parsed,
        Err(_) => {
            return Err(FuzzOptionsError::ArgumentsNotAccepted);
        }
    };
    // What: Borrow the first seconds value text, if the option appeared.
    // Why:  Only the first repeat is consulted by the TypeScript parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondsText = valuesOf({ options, prefix: '--seconds-per-target=' })[0];
    // ```
    let seconds_text: Option<&str> = command.seconds_per_target.first().map(String::as_str);
    // What: Propagate the seconds refusal or keep its accepted whole number.
    // Why:  A bad seconds value rejects before the target list is checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondsPerTarget = secondsOf(secondsText);
    // ```
    let seconds_per_target: u32 = seconds_of(seconds_text)?;
    // What: Borrow the first targets value text, if the option appeared.
    // Why:  Only the first repeat is consulted by the TypeScript parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const targetsText = valuesOf({ options, prefix: '--targets=' })[0];
    // ```
    let targets_text: Option<&str> = command.targets.first().map(String::as_str);
    // What: Propagate the target refusal or keep the selected table rows.
    // Why:  Unknown names reject the whole command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selectedTargets = targetsOf(targetsText);
    // ```
    let selected_targets: Vec<FuzzTarget> = targets_of(targets_text)?;
    // What: Wrap the parsed pieces as the accepted campaign options.
    // Why:  The caller gets one value with the presence flag, seconds and selected targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { buildOnly: parsed.buildOnly, secondsPerTarget, selectedTargets };
    // ```
    return Ok(FuzzOptions {
        build_only: command.build_only > 0,
        seconds_per_target,
        selected_targets,
    });
}
