//! What:
//!  Reads the one path the release smoke command was handed and which way in
//!  named it,
//!  refusing every misuse before any build is read.
//! Why:
//!  `--binary` names the built executable and `--archive` names a release
//!  archive;
//!  exactly one way in is allowed and `--version` may be given at
//!  most once,
//!  so a call always answers about one build.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { parseArgs } from 'node:util';
//! import { NativeReleaseSmokeUsageError } from './native-release-smoke-error.ts';
//! ```

/// What:
///  Imports the refusal value and its misuse constructor.
///  The sibling `ReleaseSmokeErrorKind` is read by the top-level command,
///  not constructed here.
/// Why:
///  Every parse refusal is a `NativeReleaseSmokeUsageError`,
///  which this port
///  represents as `ReleaseSmokeError::misuse`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeReleaseSmokeUsageError } from './native-release-smoke-error.ts';
/// ```
use crate::release_smoke_error::ReleaseSmokeError;
/// What:
///  Imports the clap error kind enum so this module can turn unknown-argument
///  and invalid-value refusals into the TypeScript command's sentences.
///  The siblings are clap's own display kinds such as `DisplayHelp`,
///  which this command disables because the TypeScript has no help option.
/// Why:
///  The TypeScript diagnostics are the user-facing contract,
///  while clap's raw
///  message uses different wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Error as ClapError } from 'clap';
/// ```
use clap::error::ErrorKind;
/// What:
///  Imports clap's `Parser` trait and `ArgAction` so the declared fields become
///  a parser that collects repeated occurrences instead of rejecting them.
///  `ArgAction::Append` is the sibling of `Set`,
///  which keeps only the last
///  occurrence and would hide a repeated option.
/// Why:
///  The repository's chosen flag parser is clap;
///  using `Append` lets this module
///  apply the TypeScript rule that a repeated way in or version is a misuse
///  with its exact sentence.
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
///  `BINARY_OPTION` is the long option naming an executable built by the
///  release job.
/// Why:
///  Both parsing and the misuse sentences must spell the option identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binaryOption = 'binary';
/// ```
const BINARY_OPTION: &str = "--binary";

/// What:
///  `ARCHIVE_OPTION` is the long option naming a released archive to unpack.
/// Why:
///  It is the second and only other way in,
///  and its refusal text names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const archiveOption = 'archive';
/// ```
const ARCHIVE_OPTION: &str = "--archive";

/// What:
///  `VERSION_OPTION` is the long option naming the release this build must
///  report.
/// Why:
///  The root-mode routes compare this value,
///  and its name appears in refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionOption = 'version';
/// ```
const VERSION_OPTION: &str = "--version";

/// What:
///  `USAGE` is the one usage sentence every command-line refusal appends.
///  Its sibling form would be clap's auto-generated usage,
///  which names the
///  Rust example binary instead of the TypeScript program in captured logs.
/// Why:
///  The captured rejection cases quote this exact line,
///  including its `native-release-smoke.ts` program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native-release-smoke.ts (--binary <path> | --archive <path>) [--version <release>]';
/// ```
const USAGE: &str =
    "usage: native-release-smoke.ts (--binary <path> | --archive <path>) [--version <release>]";

/// What:
///  `SmokeInputKind` says whether the one path named a built executable or a
///  release archive.
///  Its sibling shape is two separate option booleans,
///  which could both be set.
/// Why:
///  The top-level command branches once on this typed kind to run the binary
///  directly or unpack the archive first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SmokeInputKind = 'binary' | 'archive';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SmokeInputKind {
    /// The path names an executable the build made.
    Binary,
    /// The path names a release archive to unpack.
    Archive,
}

/// What:
///  `SmokeInput` is the one input path,
///  its way in,
///  and the optional release
///  version the binary must report.
///  `String` owns the arguments parsed from the command line instead of
///  borrowing a temporary `&str`,
///  and `Option<String>` records the absent
///  version as a typed absence rather than an empty string.
/// Why:
///  The command line outlives parsing,
///  and the archive and route checks both
///  need the path and the expected version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SmokeInput =
///   | { kind: 'binary'; path: string; expectedVersion?: string }
///   | { kind: 'archive'; path: string; expectedVersion?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SmokeInput {
    /// The one way in this call named.
    pub kind: SmokeInputKind,
    /// The path that way in named.
    pub path: String,
    /// The release the build must report when `--version` was given.
    pub expected_version: Option<String>,
}

/// What:
///  `ReleaseSmokeArguments` is the clap grammar this command accepts:
///  repeatable `--binary`,
///  `--archive` and `--version` values plus a trailing
///  positional list kept only so the post-parse check can report the first
///  bare word with the TypeScript sentence.
///  `Vec<String>` keeps every occurrence instead of a single `String`,
///  so a repeated option is detected rather than silently overwritten.
/// Why:
///  Clap parses accepted forms,
///  equals forms and unknown or missing tokens;
///  the `Vec` fields let this module enforce the one-way-in and once-only rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = parseArgs({
///   args: [...argv],
///   options: { binary: { type: 'string' }, archive: { type: 'string' }, version: { type: 'string' } },
///   allowPositionals: false,
///   strict: true,
///   tokens: true,
/// });
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "native-release-smoke.ts",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct ReleaseSmokeArguments {
    /// All occurrences of `--binary`,
    /// including the equals form.
    #[arg(long, action = ArgAction::Append, allow_hyphen_values = true)]
    binary: Vec<String>,
    /// All occurrences of `--archive`,
    /// including the equals form.
    #[arg(long, action = ArgAction::Append, allow_hyphen_values = true)]
    archive: Vec<String>,
    /// All occurrences of `--version`,
    /// including the equals form.
    #[arg(long, action = ArgAction::Append, allow_hyphen_values = true)]
    version: Vec<String>,
    /// Bare words clap accepted,
    /// reported afterwards with the TypeScript sentence.
    #[arg(hide = true)]
    trailing: Vec<String>,
}

/// What:
///  `usage_refusal` builds a misuse whose first line is `first_line` followed
///  by the shared usage sentence.
///  The sibling shape would embed `USAGE` at each call site and risk drift.
/// Why:
///  Every captured command-line refusal ends with the same usage text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usageRefusal(firstLine: string) {
///   return new NativeReleaseSmokeUsageError(`${firstLine}\n${usage}`);
/// }
/// ```
fn usage_refusal(first_line: &str) -> ReleaseSmokeError {
    // `format!` places the first line and usage with the newline the TS uses.
    return ReleaseSmokeError::misuse(format!("{first_line}\n{USAGE}"));
}

/// What:
///  `ambiguous_option_value` checks the token after an exact `--binary`,
///  `--archive` or `--version` option.
///  Its sibling rule is `clap`'s own hyphen-value handling,
///  which accepts `-a` as a value,
///  while Node's `parseArgs` refuses an option-like value
///  unless it is a lone `-` or was supplied with `=`.
/// Why:
///  The captured TypeScript rejects `--binary -a`,
///  `--binary --archive` and
///  `--binary --` as ambiguous for that option before parsing anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ambiguousOptionValue(argv: readonly string[]): string | undefined {
///   for (let i = 0; i < argv.length; i++) {
///     if (argv[i] === '--') return undefined;
///     if (['--binary', '--archive', '--version'].includes(argv[i])) {
///       const next = argv[i + 1];
///       if (next !== undefined && next !== '-' && next.startsWith('-')) return argv[i];
///     }
///   }
///   return undefined;
/// }
/// ```
fn ambiguous_option_value(argv: &[String]) -> Option<&'static str> {
    // `usize` is the index type for slicing and indexing a `Vec`; the siblings
    // `u32` and `i32` would need conversion for indexing.
    let mut index: usize = 0;
    // `while` walks the argument list once until the option terminator.
    while index < argv.len() {
        // `&argv[index]` borrows the current argument without moving it.
        let token: &str = argv[index].as_str();
        if token == "--" {
            // `None` means no ambiguous option was seen before the terminator.
            return None;
        }
        // `match` maps the three exact option tokens to their constant names.
        let option: Option<&'static str> = match token {
            "--binary" => Some(BINARY_OPTION),
            "--archive" => Some(ARCHIVE_OPTION),
            "--version" => Some(VERSION_OPTION),
            _ => None,
        };
        if let Some(named) = option
            && let Some(next) = argv.get(index + 1)
            && next.as_str() != "-"
            && next.starts_with('-')
        {
            // `Some` reports the option whose value looked like another option.
            return Some(named);
        }
        index += 1;
    }
    // `None` means every separate option value was ordinary or absent.
    return None;
}

/// What:
///  `ambiguous_refusal` renders the Node `parseArgs` sentence for an option
///  whose separate value started with a dash.
/// Why:
///  The three captured ambiguous cases assert these exact four lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ambiguousRefusal(option: string) {
///   return new NativeReleaseSmokeUsageError(
///     `Option '${option}' argument is ambiguous.\n`
///     + `Did you forget to specify the option argument for '${option}'?\n`
///     + `To specify an option argument starting with a dash use '${option}=-XYZ'.\n`
///     + usage,
///   );
/// }
/// ```
fn ambiguous_refusal(option: &str) -> ReleaseSmokeError {
    // `format!` repeats the option name in each of the three sentences.
    let first_lines: String = format!(
        "Option '{option}' argument is ambiguous.\nDid you forget to specify the option argument for '{option}'?\nTo specify an option argument starting with a dash use '{option}=-XYZ'."
    );
    return usage_refusal(first_lines.as_str());
}

/// What:
///  `invalid_argument_name` reads clap's invalid-argument context as the bare
///  option or word for a TypeScript diagnostic.
///  `&str` borrows the context text;
///  the sibling `String` would copy it only to
///  print it right away.
/// Why:
///  Clap reports unknown and missing arguments by context,
///  and this module turns
///  them into the captured wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalidArgumentName(error: ClapError): string | undefined
/// ```
fn invalid_argument_name(error: &clap::Error) -> Option<String> {
    // `get` asks clap for one context entry by its kind.
    let context: Option<&clap::error::ContextValue> =
        error.get(clap::error::ContextKind::InvalidArg);
    // `match` extracts only a string context; other context shapes carry no name.
    return match context {
        Some(clap::error::ContextValue::String(text)) => {
            // `split_whitespace().next()` takes the first token of an argument
            // display that may include its value name.
            let first: Option<&str> = text.split_whitespace().next();
            if let Some(name) = first {
                // `split('=').next()` drops a possible `=value` suffix.
                let bare: &str = name.split('=').next().unwrap_or(name);
                // `Some` owns the bare option name for the error message.
                return Some(bare.to_owned());
            }
            // `None` means the context held no token.
            None
        }
        _ => None,
    };
}

/// What:
///  `clap_refusal` turns a clap parse error into the TypeScript misuse error.
///  Its sibling fallback appends clap's own rendered message so an unexpected
///  clap branch still names the problem;
///  the captured branches use the exact
///  TypeScript sentences.
/// Why:
///  Option parsing must refuse unknown options,
///  bare words and missing values
///  with the same text as the captured TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clapRefusal(error: ClapError) {
///   if (error.kind === 'unknown-argument') { ... }
///   if (error.kind === 'invalid-value') { ... }
///   return new NativeReleaseSmokeUsageError(`${error}\n${usage}`);
/// }
/// ```
fn clap_refusal(error: &clap::Error) -> ReleaseSmokeError {
    // `kind()` classifies the clap failure before this module formats it.
    let kind: ErrorKind = error.kind();
    // `invalid_argument_name` supplies the option or word clap named.
    let named: Option<String> = invalid_argument_name(error);
    if kind == ErrorKind::UnknownArgument
        && let Some(name) = named.as_deref()
    {
        if name.starts_with('-') {
            // `format!` builds the captured unknown-option first line.
            let line: String = format!("Unknown option '{name}'");
            return usage_refusal(line.as_str());
        }
        // `format!` builds the captured bare-word sentence.
        let line: String = format!(
            "Unexpected argument '{name}'. This command does not take positional arguments"
        );
        return usage_refusal(line.as_str());
    }
    if kind == ErrorKind::InvalidValue
        && let Some(name) = named.as_deref()
        && (name == BINARY_OPTION || name == ARCHIVE_OPTION || name == VERSION_OPTION)
    {
        // `format!` builds the captured missing-value sentence.
        let line: String = format!("Option '{name} <value>' argument missing");
        return usage_refusal(line.as_str());
    }
    // `to_string()` renders clap's diagnostic for any uncaptured clap branch.
    let rendered: String = error.to_string();
    // `format!` appends the shared usage line so the reader still sees the call shape.
    return ReleaseSmokeError::misuse(format!("{}\n{USAGE}", rendered.trim_end()));
}

/// What:
///  `command_line` parses the words after the program name into the one way in
///  and its optional expected release,
///  or a misuse error.
///  Its sibling shape would parse straight into `SmokeInput`,
///  which cannot report the captured Node diagnostics for repeated or ambiguous options.
/// Why:
///  Both the binary and archive ways in share these checks,
///  and every refusal
///  happens before any program is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function commandLine(argv: readonly string[]): SmokeInput {
///   const parsed = parseWords({ argv });
///   const named = parsed.tokens.filter(token => token.kind === 'option');
///   const waysIn = named.filter(token => token.name === 'binary' || token.name === 'archive');
///   if (waysIn.length !== 1) throw new NativeReleaseSmokeUsageError(...);
///   const versions = named.filter(token => token.name === 'version');
///   if (versions.length > 1) throw new NativeReleaseSmokeUsageError(...);
///   return { kind: optionName === 'binary' ? 'binary' : 'archive', path, ...(expectedVersion) };
/// }
/// ```
pub fn command_line(argv: &[String]) -> Result<SmokeInput, ReleaseSmokeError> {
    // `ambiguous_option_value` checks the one Node rule clap cannot express by
    // taking `-a` for a value; return before clap consumes it as one.
    if let Some(option) = ambiguous_option_value(argv) {
        // `Err` returns the captured misuse error.
        return Err(ambiguous_refusal(option));
    }
    // `try_parse_from` gives clap the program name first and then the words.
    let with_program_name: Vec<String> = std::iter::once(String::from("native-release-smoke.ts"))
        .chain(argv.iter().cloned())
        .collect();
    // `parse` is clap's result: the typed fields or a clap error.
    let parsed: ReleaseSmokeArguments =
        match ReleaseSmokeArguments::try_parse_from(with_program_name) {
            Ok(value) => value,
            Err(error) => {
                // `Err` returns the translated misuse error.
                return Err(clap_refusal(&error));
            }
        };
    // `first` borrows the first trailing bare word, when there is one.
    if let Some(word) = parsed.trailing.first() {
        // `format!` builds the captured positional refusal first line.
        let line: String = format!(
            "Unexpected argument '{word}'. This command does not take positional arguments"
        );
        // `Err` returns the positional misuse.
        return Err(usage_refusal(line.as_str()));
    }
    // `len` counts how many occurrences of the two ways in were named.
    let ways_in: usize = parsed.binary.len() + parsed.archive.len();
    if ways_in != 1 {
        // `Err` returns the one-way-in misuse.
        return Err(usage_refusal(
            "name one of --binary and --archive, and one only",
        ));
    }
    if parsed.version.len() > 1 {
        // `Err` returns the repeated-version misuse.
        return Err(usage_refusal("name --version at most once"));
    }
    // `into_iter().next()` takes the one path without borrowing parsed again.
    let binary_path: Option<String> = parsed.binary.into_iter().next();
    // `into_iter().next()` takes the one archive path, if this was that way in.
    let archive_path: Option<String> = parsed.archive.into_iter().next();
    // `first().cloned()` owns the optional expected release.
    let expected_version: Option<String> = parsed.version.into_iter().next();
    if let Some(path) = binary_path {
        // `Ok` returns the binary way in with its path and version.
        return Ok(SmokeInput {
            kind: SmokeInputKind::Binary,
            path,
            expected_version,
        });
    }
    if let Some(path) = archive_path {
        // `Ok` returns the archive way in with its path and version.
        return Ok(SmokeInput {
            kind: SmokeInputKind::Archive,
            path,
            expected_version,
        });
    }
    // `Err` covers the impossible no-way branch after the count check.
    return Err(usage_refusal(
        "name one of --binary and --archive, and one only",
    ));
}

/// What:
///  Declares the sibling tests for the captured option-parsing cases.
/// Why:
///  Every accepted form and every captured rejection path is held by a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-release-smoke-arguments.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_arguments_tests.rs"]
mod release_smoke_arguments_tests;
