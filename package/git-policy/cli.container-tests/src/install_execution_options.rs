//! What:
//!  The `native:install` command line,
//!  its clap grammar,
//!  its captured refusals and the deadline conversion.
//! Why:
//!  A mistyped option,
//!  a repeated option,
//!  a missing value,
//!  no release or two releases must refuse before any step runs,
//!  and a deadline must bound every step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { gateOptions, deadlineMillisecondsOption } from './native-gate-arguments.ts';
//! ```

/// Import the shared repeated-flag check and whole-number reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repeatedFlags, wholeNumber } from './native-gate-arguments.ts';
/// ```
use crate::gate_verdict_arguments::{
    repeated_flags,
    whole_number,
};
/// Import the captured milliseconds-per-second conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { millisecondsPerSecond } from './native-release-host-control-requirements.ts';
/// ```
use crate::gate_verdict_constants::MILLISECONDS_PER_SECOND;
/// Import the shared refusal type for rejected command lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import clap's parser derive for the command line grammar.
///
/// What:
///     `clap` is the repository's chosen command line parser;
///     `Parser` derives a parser from a struct's fields.
/// Why:
///     the install command's options are one typed record and clap handles
///     long options,
///     attached values and the `--` separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import clap's error kinds and context lookup for captured refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error.code === 'ERR_PARSE_ARGS_UNKNOWN_OPTION'
/// ```
use clap::error::{
    ContextKind,
    ContextValue,
    ErrorKind,
};

/// What:
///  `REPOSITORY_OPTION` is the long option naming the checkout the install writes in.
/// Why:
///  Parsing and every refusal spell the option once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryOption = '--repository';
/// ```
pub const REPOSITORY_OPTION: &str = "--repository";

/// What:
///  `DEADLINE_OPTION` is the long option naming how long one toolchain step may run.
/// Why:
///  The deadline refusal and the clap grammar name the same option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineOption = '--deadline-seconds';
/// ```
pub const DEADLINE_OPTION: &str = "--deadline-seconds";

/// What:
///  `DRY_RUN_OPTION` is the flag that prints the install plan and changes nothing.
/// Why:
///  The flag is accepted by clap and named in command-line refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dryRunOption = '--dry-run';
/// ```
pub const DRY_RUN_OPTION: &str = "--dry-run";

/// What:
///  `USAGE` is the one usage sentence every release-count refusal appends.
/// Why:
///  The captured rejections quote this exact line after their first sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native:install [--repository <path>] [--deadline-seconds <count>] [--dry-run] <version>';
/// ```
pub const USAGE: &str = "usage: native:install [--repository <path>] [--deadline-seconds <count>] [--dry-run] <version>";

/// What:
///  `EVERY_OPTION` lists the options this command takes in refusal order.
/// Why:
///  A parse refusal names exactly these options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const everyOption = ['--repository', '--deadline-seconds', '--dry-run'];
/// ```
const EVERY_OPTION: [&str; 3] = [REPOSITORY_OPTION, DEADLINE_OPTION, DRY_RUN_OPTION];

/// What:
///  `LARGEST_TIMER_MILLISECONDS` is the longest delay the Node runtime honours.
/// Why:
///  A longer deadline would be cut to one millisecond in the captured runtime,
///  so the port refuses it;
///  `i32::MAX` states the signed 32-bit timer bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const largestTimerMilliseconds = 2_147_483_647;
/// ```
const LARGEST_TIMER_MILLISECONDS: u64 = i32::MAX as u64;

/// What:
///  `InstallWrapperOptions` is one parsed install command line.
///  Its `repository` and `deadline_seconds` are `Option<String>` (sibling
///  empty string would hide an absent option);
///  `positionals` owns the bare words (sibling slice borrows the argument
///  list).
/// Why:
///  The install flow reads the release and options from one typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallWrapperOptions = {
///   readonly repository?: string;
///   readonly deadlineSeconds?: string;
///   readonly dryRun: boolean;
///   readonly positionals: readonly string[];
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallWrapperOptions {
    /// What:
    /// `repository` is the checkout the option named,
    /// when it named one.
    /// Why:
    ///  An absent option lets the folder tree choose the checkout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly repository?: string;
    /// ```
    pub repository: Option<String>,
    /// What:
    /// `deadline_seconds` is the deadline text the option gave.
    /// Why:
    ///  The whole-number and bounds checks run before any step starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly deadlineSeconds?: string;
    /// ```
    pub deadline_seconds: Option<String>,
    /// What:
    /// `dry_run` tells whether the plan is printed without changes.
    /// Why:
    ///  A dry run returns after printing the plan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly dryRun: boolean;
    /// ```
    pub dry_run: bool,
    /// What:
    /// `positionals` holds the bare words after the options.
    /// Why:
    ///  The first is the release and any later word is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly positionals: readonly string[];
    /// ```
    pub positionals: Vec<String>,
}

/// What:
///  `InstallWrapperArguments` is the clap grammar for `native:install`.
///  `repository` and `deadline_seconds` are single `Option<String>` values
///  (sibling `Vec<String>` lets clap accept repeats before this module's
///  captured repeat check);
///  `positionals` collects bare words so the post-parse check reports the
///  captured missing-release and second-release sentences.
/// Why:
///  Clap parses long options,
///  attached values and `--`,
///  while this module keeps the captured diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = parseArgs({
///   args: argv,
///   options: {
///     repository: { type: 'string' },
///     'deadline-seconds': { type: 'string' },
///     'dry-run': { type: 'boolean' },
///   },
///   allowPositionals: true,
///   strict: true,
/// });
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "native:install",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct InstallWrapperArguments {
    /// What:
    /// `--repository <path>` names the checkout.
    /// Why:
    ///  The install writes its lock and commits in that checkout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// repository: { type: 'string' }
    /// ```
    #[arg(long = "repository", value_name = "path")]
    repository: Option<String>,
    /// What:
    /// `--deadline-seconds <count>` names the step bound in seconds.
    /// Why:
    ///  The value is checked as a whole number and bounded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'deadline-seconds': { type: 'string' }
    /// ```
    #[arg(long = "deadline-seconds", value_name = "count")]
    deadline_seconds: Option<String>,
    /// What:
    /// `--dry-run` prints the plan without changing anything.
    /// Why:
    ///  A person can read the plan before an install.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'dry-run': { type: 'boolean' }
    /// ```
    #[arg(long = "dry-run")]
    dry_run: bool,
    /// What:
    /// `positionals` holds the bare words clap accepted.
    /// Why:
    ///  The install flow validates the release count itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// positionals: []
    /// ```
    #[arg(hide = true)]
    positionals: Vec<String>,
}

/// What:
///  `context_text` reads one clap error context as text.
///  Its sibling would format every context shape into one string.
/// Why:
///  Clap reports unknown and missing arguments through its context table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function contextText(error: ClapError, kind: ContextKind): string | undefined
/// ```
fn context_text(
    error: &clap::Error,
    kind: ContextKind,
) -> Option<String> {
    // What: `match` reads the string or string-list context clap stored.
    // Why:
    //  Unknown and missing argument names come from the invalid-arg context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error.get(kind)?.join(', ');
    // ```
    return match error.get(kind) {
        Some(ContextValue::String(text)) => {
            // What: `Some` carries the cloned context text.
            // Why:  The caller owns the sentence it builds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return text;
            // ```
            Some(text.clone())
        }
        Some(ContextValue::Strings(texts)) => {
            // What: `Some` carries all context words joined with commas.
            // Why:  Clap stores a list for some argument contexts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return texts.join(', ');
            // ```
            Some(texts.join(", "))
        }
        _ => {
            // What: `None` means the context held no text.
            // Why:  The fallback refusal uses clap's rendered message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            None
        }
    };
}

/// What:
///  `parse_options_refusal` appends the captured accepted-options suffix to a
///  Node-style parse detail.
/// Why:
///  Every command-line misuse ends with the same list of accepted options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${detail} This command takes --repository, --deadline-seconds, --dry-run, and everything after -- is a positional argument.`
/// ```
fn parse_options_refusal(detail: &str) -> InstallationGateError {
    // What: `format!` joins the detail and accepted-options sentence.
    // Why:  A person fixes the typo without opening a document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new NativeGateError(`${detail} This command takes ${everyOption.join(', ')}, and everything after -- is a positional argument.`);
    // ```
    return InstallationGateError::new(format!(
        "{detail} This command takes {}, and everything after -- is a positional argument.",
        EVERY_OPTION.join(", ")
    ));
}

/// What:
///  `unknown_option_detail` builds the captured Node `parseArgs` sentence for
///  one unknown option token.
/// Why:
///  The captured refusal for a mistyped option names the token and the `--`
///  escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `Unknown option '${token}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- "${token}"'`
/// ```
fn unknown_option_detail(token: &str) -> String {
    // What: `format!` repeats the token in the two parts of the sentence.
    // Why:  The captured Node wording names the same token twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Unknown option '${token}'. ... '-- "${token}"'`;
    // ```
    return format!(
        "Unknown option '{}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- \"{}\"",
        token, token
    );
}

/// What:
///  `ambiguous_option_value` finds an exact known option whose separate value
///  starts with a dash.
///  Its sibling rule is clap's hyphen-value acceptance,
///  which Node's `parseArgs` refuses.
/// Why:
///  The captured parser refuses `--deadline-seconds -1` before consuming `-1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [i, token] of argv.entries()) {
///   if (token === '--') return undefined;
///   if (known.includes(token)) {
///     const next = argv[i + 1];
///     if (next !== undefined && next !== '-' && next.startsWith('-')) return token;
///   }
/// }
/// ```
fn ambiguous_option_value(argv: &[String]) -> Option<&'static str> {
    // What: `index` is the current position in the argument slice.
    // Why:  Checking the next token needs its index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // What: `while` walks the arguments until the `--` separator.
    // Why:
    //  The rule applies only before the option terminator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < argv.length) { ... }
    // ```
    while index < argv.len() {
        // What: `token` borrows the current argument string.
        // Why:  The check compares exact option spellings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const token = argv[index];
        // ```
        let token: &str = argv[index].as_str();
        if token == "--" {
            // What: `None` means no ambiguous option appeared before `--`.
            // Why:  Words after `--` are positionals.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What: `option` maps an exact value option to its static name.
        // Why:  Only options taking one value can have an ambiguous value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const option = [REPOSITORY_OPTION, DEADLINE_OPTION].find(name => name === token);
        // ```
        let option: Option<&'static str> = match token {
            REPOSITORY_OPTION => {
                // What: `Some` marks the repository option.
                // Why:  It takes one value.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // REPOSITORY_OPTION
                // ```
                Some(REPOSITORY_OPTION)
            }
            DEADLINE_OPTION => {
                // What: `Some` marks the deadline option.
                // Why:  It takes one value.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // DEADLINE_OPTION
                // ```
                Some(DEADLINE_OPTION)
            }
            _ => {
                // What: `None` means this token takes no value.
                // Why:  Flags cannot have an ambiguous value token.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // undefined
                // ```
                None
            }
        };
        // What:
        //  `if let` checks whether this value option is followed by a
        //  dash-shaped value.
        // Why:
        //  Node `parseArgs` calls that ambiguous.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (option !== undefined && argv[index + 1]?.startsWith('-') && argv[index + 1] !== '-') return option;
        // ```
        if let Some(named) = option
            && let Some(next) = argv.get(index + 1)
            && next.as_str() != "-"
            && next.starts_with('-')
        {
            // What: `Some(named)` reports the option with the ambiguous value.
            // Why:  The refusal names that option.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return named;
            // ```
            return Some(named);
        }
        // What: Advance to the next argument.
        // Why:  The scan visits each argument once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // index += 1;
        // ```
        index += 1;
    }
    // What: `None` means no option had an ambiguous dash-shaped value.
    // Why:  Clap may parse the command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  `clap_refusal` turns one clap parse error into the captured refusal.
/// Why:
///  Unknown options,
///  missing values and other clap failures must not become a release
///  positional or an unrelated message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isParseArgsError(error): boolean { ... }
/// ```
fn clap_refusal(error: &clap::Error) -> InstallationGateError {
    // What: `kind` classifies the clap failure.
    // Why:  The captured sentences differ by failure branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = error.kind;
    // ```
    let kind: ErrorKind = error.kind();
    // What: `invalid` reads the argument name clap recorded, when present.
    // Why:  The refusal names the offending option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invalid = contextText(error, ContextKind.InvalidArg);
    // ```
    let invalid: String = context_text(error, ContextKind::InvalidArg).unwrap_or_default();
    // What: `token` is the first whitespace-delimited word of the invalid name.
    // Why:  Clap writes `--repository <path>` in some contexts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = invalid.split(/\s+/)[0] ?? '';
    // ```
    let token: &str = invalid.split_whitespace().next().unwrap_or("");
    if kind == ErrorKind::UnknownArgument && token.starts_with('-') {
        // What: `detail` is the captured unknown-option sentence.
        // Why:  Node's `parseArgs` refusal is the user-facing contract.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = unknownOptionDetail(token);
        // ```
        let detail: String = unknown_option_detail(token);
        // What: `Err` wraps the captured refusal with the accepted options.
        // Why:  The command reports the misuse and exits one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${detail} This command takes ...`);
        // ```
        return parse_options_refusal(detail.as_str());
    }
    if kind == ErrorKind::InvalidValue || kind == ErrorKind::MissingRequiredArgument {
        // What: `option_name` is the option without any value-name suffix.
        // Why:  The captured sentence names the option alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const optionName = token.split('=')[0];
        // ```
        let option_name: &str = token.split('=').next().unwrap_or(token);
        if EVERY_OPTION.contains(&option_name) {
            // What: `detail` is the captured missing-value sentence.
            // Why:  A value option with no value names the option as missing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const detail = `Option '${optionName} <value>' argument missing`;
            // ```
            let detail: String = format!("Option '{option_name} <value>' argument missing");
            // What: `Err` wraps the captured refusal with accepted options.
            // Why:  The command reports the missing value and exits one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`${detail} This command takes ...`);
            // ```
            return parse_options_refusal(detail.as_str());
        }
    }
    // What: `rendered` is clap's own diagnostic for an uncaptured branch.
    // Why:  An unexpected clap branch still names the problem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rendered = error.toString();
    // ```
    let rendered: String = error.to_string();
    // What: `Err` wraps clap's rendered text without trailing whitespace.
    // Why:  No captured branch matched this failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new NativeGateError(rendered.trimEnd());
    // ```
    return InstallationGateError::new(rendered.trim_end().to_string());
}

/// What:
///  `parse_install_options` parses `native:install` arguments with clap and
///  refuses repeated,
///  ambiguous or unknown options with the captured sentences.
/// Why:
///  The install flow reads one validated option record before any step runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateOptions({ argv, knownOptions, flagOptions }): GateOptions
/// ```
pub fn parse_install_options(
    argv: &[String]
) -> Result<InstallWrapperOptions, InstallationGateError> {
    // What: `known_options` lists the value options in refusal order.
    // Why:  Repeat detection and clap both use these names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const knownOptions = ['--repository', '--deadline-seconds'];
    // ```
    let known_options: [&str; 2] = [REPOSITORY_OPTION, DEADLINE_OPTION];
    // What: `repeated` holds every value option given more than once.
    // Why:  Which of two values names the gate would otherwise be unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repeated = repeatedFlags({ argv, knownOptions });
    // ```
    let repeated: Vec<String> = repeated_flags(argv, &known_options);
    if !repeated.is_empty() {
        // What: `Err` wraps the captured repeated-option refusal.
        // Why:  The repetition is refused before a parse can hide it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${repeated.join(', ')} is given twice, so which of the two values names the gate is unknown.`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{} is given twice, so which of the two values names the gate is unknown.",
            repeated.join(", ")
        )));
    }
    if let Some(option) = ambiguous_option_value(argv) {
        // What: `detail` is the captured ambiguous-value sentence.
        // Why:  Node refuses a dash-shaped separate option value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = `Option '${option}' argument is ambiguous.\nDid you forget to specify the option argument for '${option}'?\nTo specify an option argument starting with a dash use '${option}=-XYZ'.`;
        // ```
        let detail: String = format!(
            "Option '{option}' argument is ambiguous.\nDid you forget to specify the option argument for '{option}'?\nTo specify an option argument starting with a dash use '{option}=-XYZ'."
        );
        // What: `Err` returns the ambiguous-value refusal.
        // Why:  The command reports the option before clap consumes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${detail} This command takes ...`);
        // ```
        return Err(parse_options_refusal(detail.as_str()));
    }
    // What:
    //  `with_program` owns the program name followed by the command arguments
    //  (sibling slice borrows and clap requires the program first).
    // Why:
    //  `try_parse_from` takes the full process argument list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withProgram = ['native:install', ...argv];
    // ```
    let with_program: Vec<String> = std::iter::once(String::from("native:install"))
        .chain(argv.iter().cloned())
        .collect();
    // What: `parsed` is clap's typed grammar or a clap error.
    // Why:
    //  Every accepted form and separator is handled by clap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseArgs({ args: argv, options: specs, allowPositionals: true, strict: true });
    // ```
    let parsed: InstallWrapperArguments =
        match InstallWrapperArguments::try_parse_from(with_program) {
            Ok(value) => value,
            Err(error) => {
                // What: `Err` returns the translated captured refusal.
                // Why:  A rejected command line never runs a step.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw clapRefusal(error);
                // ```
                return Err(clap_refusal(&error));
            }
        };
    // What:
    //  `InstallWrapperOptions { .. }` returns the parsed values and
    //  positionals in the captured shape.
    // Why:
    //  The install flow validates the release count and deadline next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { repository: parsed.repository, deadlineSeconds: parsed['deadline-seconds'], dryRun: parsed['dry-run'] ?? false, positionals: parsed.positionals };
    // ```
    return Ok(InstallWrapperOptions {
        repository: parsed.repository,
        deadline_seconds: parsed.deadline_seconds,
        dry_run: parsed.dry_run,
        positionals: parsed.positionals,
    });
}

/// What:
///  `deadline_milliseconds_option` reads one deadline in seconds and converts
///  it to the milliseconds a step may run.
/// Why:
///  A zero deadline or one past the timer bound must refuse before the first
///  step,
///  and a missing option uses the captured default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function deadlineMillisecondsOption({ options, name, fallbackSeconds }): number {
///   const seconds = numberOption({ options, name, fallback: fallbackSeconds });
///   if (seconds === 0) throw new NativeGateError(...);
///   const milliseconds = seconds * millisecondsPerSecond;
///   if (milliseconds > largestTimerMilliseconds) throw new NativeGateError(...);
///   return milliseconds;
/// }
/// ```
pub fn deadline_milliseconds_option(
    given: Option<&str>,
    name: &str,
    fallback_seconds: u64,
) -> Result<u64, InstallationGateError> {
    // What: `seconds` is the given whole number or the captured fallback.
    // Why:
    //  Every check below works on the number of seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = given === undefined ? fallbackSeconds : wholeNumber({ text: given, name });
    // ```
    let seconds: u64 = match given {
        None => fallback_seconds,
        Some(text) => whole_number(text, name).map_err(|error| {
            // What: `InstallationGateError::new` converts the shared refusal
            // text to this package's installation refusal type.
            // Why:  The deadline reader returns one refusal type to its caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(error.message);
            // ```
            return InstallationGateError::new(error.message().to_owned());
        })?,
    };
    if seconds == 0 {
        // What: `Err` wraps the captured zero-deadline refusal.
        // Why:  A zero timeout would mean no timeout at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${name} 0 leaves a command with no deadline at all, so a step that never answers would hold the run forever; the shortest deadline is 1 second.`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{name} 0 leaves a command with no deadline at all, so a step that never answers would hold the run forever; the shortest deadline is 1 second."
        )));
    }
    // What: `milliseconds` converts seconds with saturation for huge input.
    // Why:  The captured check compares the converted value with the timer bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const milliseconds = seconds * millisecondsPerSecond;
    // ```
    let milliseconds: u64 = seconds.saturating_mul(MILLISECONDS_PER_SECOND);
    if milliseconds > LARGEST_TIMER_MILLISECONDS {
        // What: `largest_seconds` is the whole seconds the runtime honours.
        // Why:  The captured sentence names the largest accepted seconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const largestSeconds = Math.floor(largestTimerMilliseconds / millisecondsPerSecond);
        // ```
        let largest_seconds: u64 = LARGEST_TIMER_MILLISECONDS / MILLISECONDS_PER_SECOND;
        // What: `Err` wraps the captured oversized-deadline refusal.
        // Why:  A longer bound would stop the first step at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${name} ${seconds} is longer than ${largestSeconds} seconds, the longest delay this runtime honours; a longer one is cut to a millisecond, which would stop the first step at once.`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{name} {seconds} is longer than {largest_seconds} seconds, the longest delay this runtime honours; a longer one is cut to a millisecond, which would stop the first step at once."
        )));
    }
    // What: `Ok(milliseconds)` returns the bounded step deadline.
    // Why:
    //  The install flow passes it to every step runner call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return milliseconds;
    // ```
    return Ok(milliseconds);
}
