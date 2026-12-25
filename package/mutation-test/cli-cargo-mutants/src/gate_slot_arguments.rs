//! What:
//!  Gate slot command-line parsing,
//!  defaults and slot naming helpers.
//! Why:
//!  Options are accepted only before the command,
//!  validated with the launcher's positive-whole-number rules,
//!  and turned into one typed settings record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseGateSlotArguments, splitGateSlotArguments, slotClaimPrefix, slotLockPath } from './gate-slot.ts';
//! ```

/// Import the shared environment map type.
use crate::mutation_arguments_launcher_options::Environment;
/// Import the pure POSIX join and resolve helpers.
use crate::mutation_arguments_paths::{
    join_posix,
    resolve_posix,
};
/// Import the shared positive whole-number validator.
use crate::mutation_arguments_validate::positive_whole_number;
/// Import clap raw field parsing for the validated options.
use crate::gate_slot_cli_flags::{
    GateSlotFlags,
    parse_gate_slot_flags,
};
/// Import defaults,
/// environment names and the lock directory segment.
use crate::gate_slot_constants::{
    DEFAULT_NOTICE_INTERVAL_MS,
    DEFAULT_POLL_INTERVAL_MS,
    DEFAULT_SLOT_COUNT,
    GATE_SLOT_COUNT_VARIABLE,
    GATE_SLOT_DIRECTORY_VARIABLE,
    LOCK_DIRECTORY_SEGMENT,
};
/// Import the typed failure returned by every rejection.
use crate::gate_slot_errors::GateSlotError;
/// Import the exact usage text appended to option errors.
use crate::gate_slot_usage::GATE_SLOT_USAGE;
/// Import serialization for fixture comparison.
use serde::Serialize;
/// Import sorted maps for option values,
/// whose sibling `HashMap` has no stable order.
use std::collections::BTreeMap;

/// What:
///  Settings of one slot-limited run.
///  Counts are `u64` because parsed whole numbers use `u64` and durations are whole milliseconds.
/// Why:
///  Acquisition and running read one validated record instead of raw command-line text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateSlotOptions = {
///   readonly slotCount: number; readonly lockDirectory: string;
///   readonly pollIntervalMs: number; readonly noticeIntervalMs: number;
///   readonly command: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateSlotOptions {
    /// Number of host-wide slots.
    pub slot_count: u64,
    /// Resolved directory holding slot claims and legacy lock files.
    pub lock_directory: String,
    /// Longest wait between looks at the slots in milliseconds.
    pub poll_interval_ms: u64,
    /// Milliseconds between repeated waiting notices.
    pub notice_interval_ms: u64,
    /// Command and arguments run inside one slot.
    pub command: Vec<String>,
}

/// What:
///  Inputs of the gate slot option parser.
///  `argv` is borrowed `&[String]` (sibling of owned `Vec<String>`);
///  the environment and path texts are borrowed `&str` values.
/// Why:
///  Tests inject the environment,
///  home and working directory without changing process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { argv: readonly string[]; environment: Environment; home: string; workingDirectory: string }
/// ```
pub struct GateSlotParseInput<'a> {
    /// Arguments after the script path.
    pub argv: &'a [String],
    /// Injected process environment.
    pub environment: &'a Environment,
    /// Current user's home directory used by the default lock directory.
    pub home: &'a str,
    /// Working directory used to resolve relative lock directories.
    pub working_directory: &'a str,
}

/// What:
///  The limiter's options read so far and the command that follows them.
///  `options` maps each option flag to its last value;
///  `command` is the remaining command line.
/// Why:
///  Splitting first keeps option errors separate from command arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readonly options: ReadonlyMap<string, string>; readonly command: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GateSlotSplit {
    /// Option values by flag,
    /// where a repeated flag keeps its last value.
    pub options: BTreeMap<String, String>,
    /// Command and arguments after the options.
    pub command: Vec<String>,
}

/// What:
///  Tests whether one argument is a known limiter option.
/// Why:
///  Unknown long options before the command are rejected with the usage text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// knownOptions.has(argument);
/// ```
fn is_known_option(argument: &str) -> bool {
    return matches!(
        argument,
        "--slot-count" | "--lock-dir" | "--poll-interval-ms" | "--notice-interval-ms"
    );
}

/// What:
///  Splits the limiter's command line into its options and the command.
/// Why:
///  Options are accepted only before the command so a flag the command takes is never read here;
///  `--` ends the options explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// splitGateSlotArguments(['--slot-count', '2', 'pants', '--no-pantsd', 'run']);
/// ```
pub fn split_gate_slot_arguments(argv: &[String]) -> Result<GateSlotSplit, GateSlotError> {
    // What: Store last values by flag in a sorted map.
    // Why: The TypeScript `Map.set` overwrites a repeated flag's earlier value.
    let mut options: BTreeMap<String, String> = BTreeMap::new();
    // What: Walk the arguments two at a time while they are options.
    // Why: Each known option takes exactly one following value, even one that looks like a flag.
    let mut index: usize = 0;
    while index < argv.len() {
        let argument: &str = argv[index].as_str();
        if argument == "--" {
            return Ok(GateSlotSplit {
                options,
                command: argv[index + 1..].to_vec(),
            });
        }
        if !argument.starts_with("--") {
            return Ok(GateSlotSplit {
                options,
                command: argv[index..].to_vec(),
            });
        }
        if !is_known_option(argument) {
            return Err(GateSlotError::tooling(format!(
                "Unknown option {argument}.\n\n{GATE_SLOT_USAGE}"
            )));
        }
        let value: &String = match argv.get(index + 1) {
            Some(found) => found,
            None => {
                return Err(GateSlotError::tooling(format!(
                    "{argument} needs a value.\n\n{GATE_SLOT_USAGE}"
                )));
            }
        };
        options.insert(String::from(argument), value.clone());
        index += 2;
    }
    return Ok(GateSlotSplit {
        options,
        command: Vec::new(),
    });
}

/// What:
///  Parses one validated whole-number option or applies its default.
/// Why:
///  Slot count and both intervals share the same positive whole-number rule and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// positiveWholeNumber({ option, value });
/// ```
fn whole_number_or(
    option: &str,
    value: Option<&str>,
    default_value: u64,
) -> Result<u64, GateSlotError> {
    return match value {
        Some(text) => {
            let parsed: Result<u64, crate::mutation_arguments_error::CargoMutantsToolingError> =
                positive_whole_number(option, text);
            match parsed {
                Ok(number) => Ok(number),
                Err(error) => Err(GateSlotError::tooling(error.message())),
            }
        }
        None => Ok(default_value),
    };
}

/// What:
///  Builds the canonical option and command words clap parses.
/// Why:
///  The splitter separates options from the command while clap reads the option values and trailing command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...options.entries().flat(), '--', ...command];
/// ```
pub fn canonical_arguments_for_clap(split: &GateSlotSplit) -> Vec<String> {
    // What: Start with an empty argument vector.
    // Why: Each option and value is appended in sorted flag order.
    let mut canonical: Vec<String> = Vec::new();
    for (flag, value) in &split.options {
        canonical.push(flag.clone());
        canonical.push(value.clone());
    }
    canonical.push(String::from("--"));
    canonical.extend(split.command.iter().cloned());
    return canonical;
}

/// What:
///  Reads the limiter's command line and applies defaults and environment fallbacks.
/// Why:
///  Every option is checked before a single slot is taken and nothing waits in this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseGateSlotArguments({ argv: ['pants', '--no-pantsd', 'run'], environment: {}, home: '/h' });
/// ```
pub fn parse_gate_slot_arguments(
    input: &GateSlotParseInput<'_>,
) -> Result<GateSlotOptions, GateSlotError> {
    // What: Split and validate the raw grammar first.
    // Why: Unknown options and missing values must produce the exact tooling sentences with usage.
    let split: GateSlotSplit = split_gate_slot_arguments(input.argv)?;
    if split.command.is_empty() {
        return Err(GateSlotError::tooling(format!(
            "A command is required.\n\n{GATE_SLOT_USAGE}"
        )));
    }
    // What: Feed the validated options and command to clap for the typed raw fields.
    // Why: The command-line contract is declared once as clap arguments and stays open to additions.
    let canonical: Vec<String> = canonical_arguments_for_clap(&split);
    let flags: GateSlotFlags = match parse_gate_slot_flags(canonical.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => return Err(GateSlotError::tooling(error.to_string())),
    };
    return options_from_flags(
        &flags,
        input.environment,
        input.home,
        input.working_directory,
    );
}

/// What:
///  Applies defaults and environment fallbacks to clap's raw option fields.
/// Why:
///  The CLI frontend parses its command line with clap and the tests share the same validation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseGateSlotArguments({ argv, environment, home });
/// ```
pub fn options_from_flags(
    flags: &GateSlotFlags,
    environment: &Environment,
    home: &str,
    working_directory: &str,
) -> Result<GateSlotOptions, GateSlotError> {
    // What: Read the slot count from the flag, then the environment, then the default.
    // Why: TypeScript uses nullish coalescing so an empty value is kept and rejected later.
    let slot_count_text: Option<&str> = match flags.slot_count.as_deref() {
        Some(value) => Some(value),
        None => environment
            .get(GATE_SLOT_COUNT_VARIABLE)
            .map(String::as_str),
    };
    let slot_count: u64 =
        whole_number_or("--slot-count", slot_count_text, DEFAULT_SLOT_COUNT)?;
    // What: Validate the poll interval option when present.
    // Why: The wait fallback must be a positive number of milliseconds.
    let poll_interval_ms: u64 = whole_number_or(
        "--poll-interval-ms",
        flags.poll_interval_ms.as_deref(),
        DEFAULT_POLL_INTERVAL_MS,
    )?;
    // What: Validate the notice interval option when present.
    // Why: Repeated waits must be spaced by a positive number of milliseconds.
    let notice_interval_ms: u64 = whole_number_or(
        "--notice-interval-ms",
        flags.notice_interval_ms.as_deref(),
        DEFAULT_NOTICE_INTERVAL_MS,
    )?;
    // What: Choose the lock directory from the flag, environment or home scratch path.
    // Why: Every launcher on the host shares the same default slot directory.
    let chosen_lock_directory: String = match flags.lock_dir.as_deref() {
        Some(value) => String::from(value),
        None => match environment
            .get(GATE_SLOT_DIRECTORY_VARIABLE)
        {
            Some(value) => value.clone(),
            None => join_posix(&[home, "temp", "agent", LOCK_DIRECTORY_SEGMENT]),
        },
    };
    let lock_directory: String =
        resolve_posix(working_directory, chosen_lock_directory.as_str());
    return Ok(GateSlotOptions {
        slot_count,
        lock_directory,
        poll_interval_ms,
        notice_interval_ms,
        command: flags.command.clone(),
    });
}

/// What:
///  Name of the numbered claim series for one slot.
/// Why:
///  Slot claims live under `<prefix>.<generation>`,
///  apart from the earlier release's lock file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `slot-${String(slot)}.owner`;
/// ```
pub fn slot_claim_prefix(slot: u64) -> String {
    return format!("slot-{slot}.owner");
}

/// What:
///  Path of the earlier release's lock file for one slot.
/// Why:
///  The file is only probed and kept for compatibility with waiting earlier-release gates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(lockDirectory, `slot-${slot}.lock`);
/// ```
pub fn slot_lock_path(lock_directory: &str, slot: u64) -> String {
    let name: String = format!("slot-{slot}.lock");
    return join_posix(&[lock_directory, name.as_str()]);
}
