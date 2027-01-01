//! What:
//!     Answers `mvm --backend beam destroy <name>` from one Beam listing,
//!     one `beam vm rm` call,
//!     the gone reads,
//!     and the provider record today's wrapper removes afterwards,
//!     printing today's lines and exit status without starting Node.
//! Why:
//!     The plain case is a valid Beam name with no host folder,
//!     whose listing answer is complete,
//!     and whose delete answers within its own deadline.
//!     Every other case,
//!     such as `--all`,
//!     `--by`,
//!     a host folder,
//!     a verbose call or a name that
//!     another program would read differently,
//!     is handed over before anything changes on Beam or in a record.
//!
//! The order is today's TypeScript order:
//! `beamDestroy` lists Beam and matches the exact full name
//! (`package/mvm/cli/src/backend/beam/destroy-and-list.ts:178-185`),
//! asks for the templates when none matches (`:195`),
//! removes with `beam vm rm` and waits for two gone reads when one matches
//! (`:220-243`),
//! throws the no-machine sentence when neither a machine nor a folder stood
//! (`:255-260`),
//! and `processOwnedBackend.destroy` then removes a valid Beam record
//! (`package/mvm/cli/src/backend/end-with-process.ts:295-305`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/destroy-and-list.ts, machine-presence.ts,
//! // backend/end-with-process.ts and backend/provider-records.ts
//! ```

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The optional name word and the `--all` and `--by` options were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the JSON value type read from a template listing and a provider record.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses every unknown shape.
/// Why:
///     Today's template listing and provider-record reader check shapes by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentences quote the command's words and read the poll override after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the Beam runner helpers shared with the listing command.
/// What:
///     `names_host` and `names_verbose` spot calls today's program handles differently,
///     `parse_beam_command` reads the configured command once,
///     `run_with` runs one call with a chosen deadline,
///     `BeamAnswer` carries its streams and status,
///     `BeamCommand` carries the executable and leading words,
///     and `LIST_TIMEOUT_MS` is today's listing bound.
///     Their sibling is the template listing and the delete call this module adds.
/// Why:
///     Every Beam call of a destroy uses the same configured command and today's words and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use crate::beam_list_command::{
    BeamAnswer,
    BeamCommand,
    LIST_TIMEOUT_MS,
    names_host,
    names_verbose,
    parse_beam_command,
    run_with,
};

/// Import the machine listing reader shared with the listing command.
/// What:
///     `machines_from_list_answer` parses a machine listing answer into readable owned rows,
///     `beam_json` parses one Beam answer with today's failure sentences,
///     `ListFailure` says why a listing failed,
///     `Machine` is one readable row,
///     and `VM_PREFIX` is the prefix mvm adds to every name.
///     Their sibling is the display printer used only by `list`.
/// Why:
///     A destroy matches the exact full name and asks the same listing again until the machine is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
use crate::beam_list_reading::{
    ListFailure,
    Machine,
    VM_PREFIX,
    beam_json,
    machines_from_list_answer,
};

/// Import the masking of provider identifiers and addresses.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens and bounds long output.
///     Its sibling is the parser that quotes its result in failure sentences.
/// Why:
///     The failed delete's words are quoted masked,
/// as today's program prints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
use crate::beam_text_masking::mask_beam_text;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::gcloud_sizes_settings::SizesAnswer;

/// Import the provider-record reader shared with the listing command.
/// What:
///     `provider_records_dir` finds the record folder,
///     `record_of_value` validates one parsed record and reads the fields destroy needs,
///     and `RecordReading` says whether the value is a record,
/// no record,
/// or a record this reader will not judge.
///     Their sibling is the record writer that stays in TypeScript.
/// Why:
///     The wrapper reads the record after the destroy and removes it when its provider is Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::reading_provider_records::{
    RecordReading,
    provider_records_dir,
    record_of_value,
};

/// Import the UTC ISO 8601 timestamp formatter today's logger prints.
/// What:
///     `format_iso_millis` writes milliseconds since the epoch as `toISOString` does.
///     Its sibling is the parser that reads such a moment back.
/// Why:
///     Each info line starts with the moment it was logged at,
/// in today's exact shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date(Date.now()).toISOString();
/// ```
use crate::spot_machine_log::format_iso_millis;

/// Import the environment reader for the command variable and the poll override.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The folder,
/// logging switches and poll delay come from the same variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the filesystem calls that read and remove paths and files.
/// What:
///     `std::fs` reads files,
/// checks paths and removes the record and its temporary files.
///     Its sibling `std::path` joins and names paths.
/// Why:
///     The host-folder check,
/// the provider record read and its removal all come from files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access, readFile, readdir, unlink } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the error kind that reports an absent path.
/// What:
///     `ErrorKind::NotFound` names a missing path,
/// and `NotADirectory` a parent that is a file.
///     Its sibling `ErrorKind::PermissionDenied` is a path the process may not read.
/// Why:
///     Today's program treats only those two kinds as nothing there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsent = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The record folder and the machine's record path are built by joining and borrowed by readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the sleep call that waits between two listing reads.
/// What:
///     `std::thread::sleep` stops this thread for a span of time.
///     Its sibling `tokio::time::sleep` awaits inside an async task,
/// which this synchronous answer is not.
/// Why:
///     Today's wait polls the listing an interval apart,
/// and this answer runs no second thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(pollMs);
/// ```
use std::thread;

/// Import the clock types for deadlines and logger timestamps.
/// What:
///     `Duration` is a span of time and `Instant` a monotonic moment,
///     while `SystemTime` is wall-clock time and `UNIX_EPOCH` names its zero.
///     Their sibling is a bare number whose unit the reader must remember.
/// Why:
///     The gone wait has a deadline and each info line prints the wall-clock moment it was logged at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() for the line's timestamp and Date.now() + timeoutMs for the deadline.
/// ```
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Provider word this module's wrapper checks on the provider record,
/// the backend kind word `beam`,
/// matching `processOwnedBackend({ kind: 'beam' })`
/// in `package/mvm/cli/src/backend/registry.ts:440`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_PROVIDER = 'beam';
/// ```
const BEAM_PROVIDER: &str = "beam";

/// Longest one `beam vm rm` may take before mvm treats the delete as unconfirmed,
/// copied from `RM_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:54`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RM_TIMEOUT_MS = 120_000;
/// ```
const RM_TIMEOUT_MS: u64 = 120_000;

/// How long a destroy keeps reading the listing for a machine its delete was accepted for,
/// copied from `DESTROY_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam-configuration.ts:253`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_TIMEOUT_MS = 120_000;
/// ```
const DESTROY_TIMEOUT_MS: u64 = 120_000;

/// Delay between two reads of the listing while a destroy waits,
/// copied from `DESTROY_POLL_MS` in `package/mvm/cli/src/backend/beam-configuration.ts:259`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_POLL_MS = 1_000;
/// ```
const DESTROY_POLL_MS: u64 = 1_000;

/// Environment variable overriding the poll delay,
/// copied from `DESTROY_POLL_ENV` in `package/mvm/cli/src/backend/beam-configuration.ts:266`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_POLL_ENV = 'MVM_BEAM_DESTROY_POLL_MS';
/// ```
const DESTROY_POLL_ENV: &str = "MVM_BEAM_DESTROY_POLL_MS";

/// How many reads in a row must find a machine gone,
/// copied from `SETTLED_GONE_READS` in `package/mvm/cli/src/backend/beam-configuration.ts:295`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLED_GONE_READS = 2;
/// ```
const SETTLED_GONE_READS: u32 = 2;

/// Longest full Beam machine name mvm may ask for,
/// copied from `BEAM_FULL_NAME_MAX_CHARS` in `package/mvm/cli/src/backend/machine-name-rules.ts:16`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_FULL_NAME_MAX_CHARS = 24;
/// ```
const BEAM_FULL_NAME_MAX_CHARS: usize = 24;

/// Longest Compute Engine instance name the provider-record path validator accepts,
/// copied from `MAX_GCLOUD_NAME_LENGTH` in `package/mvm/cli/src/backend/machine-name-rules.ts:146`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_GCLOUD_NAME_LENGTH = 63;
/// ```
const GCLOUD_NAME_MAX_LENGTH: usize = 63;

/// Prefix of a Beam dev-tools template name,
/// copied from `BEAM_DEVTOOLS_TEMPLATE_PREFIX` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:30`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_DEVTOOLS_TEMPLATE_PREFIX = 'mvm-dt-';
/// ```
const BEAM_DEVTOOLS_TEMPLATE_PREFIX: &str = "mvm-dt-";

/// Path parts of the account's `vms` folder under HOME,
/// copied from `DATA_DIR` and `VMS_DIR` in `package/mvm/cli/src/config.ts:25` and `:83`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MVM_VMS_FOLDER_PARTS = ['.local', 'share', 'mvm', 'vms'];
/// ```
const MVM_VMS_FOLDER_PARTS: [&str; 4] = [".local", "share", "mvm", "vms"];

/// Environment variable of the home folder today's `os.homedir` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.HOME;
/// ```
const HOME_ENV: &str = "HOME";

/// Env var today's logger probes for debug level,
/// copied from `detectVerbose` in `package/logger/core/src/sink/console.ts:76`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MONOCHROMATIC_VERBOSE === 'true';
/// ```
const VERBOSE_ENV: &str = "MONOCHROMATIC_VERBOSE";

/// Env var today's console sink reads for its destination,
/// copied from `consoleSinkDestination` in `package/logger/core/src/sink/console.ts:167`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MONOCHROMATIC_LOG_CONSOLE;
/// ```
const LOG_CONSOLE_ENV: &str = "MONOCHROMATIC_LOG_CONSOLE";

/// Whether the logger would print debug lines or route lines elsewhere,
/// in which case this module hands the call over.
/// What:
///     `fn logging_differs_from_plain() -> bool` checks `MONOCHROMATIC_VERBOSE` for `true`
///     and `MONOCHROMATIC_LOG_CONSOLE` for `off` or `stderr`.
///     Its sibling is `info_line`,
/// which prints only the plain stdout info line.
/// Why:
///     Debug lines and other destinations belong to today's logger,
/// so this program must not print its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loggingDiffersFromPlain(): boolean { return process.env.MONOCHROMATIC_VERBOSE === 'true' || ['off', 'stderr'].includes(process.env.MONOCHROMATIC_LOG_CONSOLE ?? ''); }
/// ```
fn logging_differs_from_plain() -> bool {
    // What: whether verbose mode was asked through the environment.
    // Why:  today's logger then prints debug lines this module does not build.
    if env::var(VERBOSE_ENV).as_deref() == Ok("true") {
        return true;
    }
    // What: the console destination setting, or an absent value.
    // Why:  only `off` and `stderr` send today's info lines somewhere else.
    return match env::var(LOG_CONSOLE_ENV) {
        Ok(setting) => setting == "off" || setting == "stderr",
        Err(_) => false,
    };
}

/// Whether today's `validateBeamName` accepts one name.
/// What:
///     `fn valid_beam_name(name: &str) -> bool` answers whether
///     `name` is non-empty,
///     only ASCII letters,
/// digits and hyphens,
///     does not start or end with a hyphen,
///     and `mvm-` plus `name` fits Beam's 24-character limit.
///     Its sibling is `validateBeamName`'s refusal sentences,
/// which this program leaves to a hand-over.
/// Why:
///     An invalid name changes nothing,
/// so the call is handed over before any Beam call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validBeamName(name: string): boolean { return name.length > 0 && name.length + 4 <= 24 && !/^-|-$/.test(name) && /^[A-Za-z0-9-]+$/.test(name); }
/// ```
fn valid_beam_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    if name.starts_with('-') || name.ends_with('-') {
        return false;
    }
    // What: whether every character is one a hostname label allows.
    // Why:  today's validator rejects underscores, periods and every other character.
    let all_hostname_chars: bool = name
        .bytes()
        .all(|byte| return byte.is_ascii_alphanumeric() || byte == b'-');
    if !all_hostname_chars {
        return false;
    }
    return VM_PREFIX.len() + name.len() <= BEAM_FULL_NAME_MAX_CHARS;
}

/// Whether today's `validateGcloudName` accepts one name for the provider-record path.
/// What:
///     `fn valid_record_name(name: &str) -> bool` answers whether
///     `name` is non-empty,
///     begins with a lowercase ASCII letter,
///     does not end with a hyphen,
///     holds only lowercase ASCII letters,
/// digits and hyphens,
///     and `mvm-` plus `name` fits 63 characters.
///     Its sibling is `providerRecordPath`'s own validation,
/// which this program avoids by handing over.
/// Why:
///     The wrapper reads the record by a path validated this way after the destroy,
///     so a name this check refuses is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validRecordName(name: string): boolean { return name.length > 0 && name.length + 4 <= 63 && /^[a-z]/.test(name) && !name.endsWith('-') && /^[a-z0-9-]+$/.test(name); }
/// ```
fn valid_record_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    // What: the name's bytes, read for its first character and its alphabet.
    // Why:  the validator's rules differ per position.
    let bytes: &[u8] = name.as_bytes();
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    if name.ends_with('-') {
        return false;
    }
    // What: whether every character is a lowercase letter, digit or hyphen.
    // Why:  uppercase letters are allowed in a Beam name but refused in the record path.
    let all_gcloud_chars: bool = bytes
        .iter()
        .all(|byte| return byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-');
    if !all_gcloud_chars {
        return false;
    }
    return VM_PREFIX.len() + name.len() <= GCLOUD_NAME_MAX_LENGTH;
}

/// Read the HOME folder both today's data folder and today's `os.homedir` use.
/// What:
///     `fn home_folder() -> Option<PathBuf>` answers HOME when it is set and not empty,
///     and nothing otherwise.
///     Its sibling is `provider_records_dir`,
/// which reads the same variable.
/// Why:
///     An unset HOME is not the plain case,
/// so the call is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function homeFolder(): string | undefined { const home = process.env.HOME ?? ''; return home === '' ? undefined : home; }
/// ```
fn home_folder() -> Option<PathBuf> {
    // What: the HOME value as text, or nothing when it is unset or not UTF-8.
    // Why:  an unset home leaves the host folder unknown.
    let home: String = env::var(HOME_ENV).ok()?;
    if home.is_empty() {
        return None;
    }
    // What: the home folder as a path.
    // Why:  the vms folder is joined under it.
    return Some(PathBuf::from(home));
}

/// Build today's logger info line for the destroy tag.
/// What:
///     `fn info_line(message: String) -> String` answers the one line and its newline
///     with the ISO moment,
/// the `mvm` tag and the `beamDestroy` tag.
///     Its sibling is the logger's `rl.info` call,
/// which prints the moment it logs at.
/// Why:
///     Today's destroy prints these lines on standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function infoLine(message: string): string { return `[info] [${new Date().toISOString()}] [mvm] [beamDestroy] ${message}\n`; }
/// ```
fn info_line(message: String) -> String {
    // What: milliseconds since the Unix epoch now, or zero on a clock before it.
    // Why:  today's logger formats its record's timestamp the same way.
    let millis: i64 = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(span) => i64::try_from(span.as_millis()).unwrap_or(i64::MAX),
        Err(_) => 0,
    };
    // What: the line's text with the moment in `toISOString`'s shape.
    // Why:  every other byte matches today's logged line.
    return format!(
        "[info] [{}] [mvm] [beamDestroy] {message}\n",
        format_iso_millis(millis)
    );
}

/// Build today's answer for a failure message with the output already printed.
/// What:
///     `fn refused(stdout: String, message: String) -> SizesAnswer` answers
///     exit status one with `mvm: ` and the message on standard error,
///     keeping the lines already printed on standard output.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(stdout: string, message: string): SizesAnswer { return { stdout, stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
fn refused(
    stdout: String,
    message: String,
) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout,
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

/// Build today's sentence for a destroy that did not confirm its machine gone.
/// What:
///     `fn destroy_not_confirmed(name: &str, reason: &str) -> String` names the full machine name,
///     the reason and both commands today's sentence gives.
///     Its sibling is `destroyNotConfirmedMessage` in the TypeScript program.
/// Why:
///     A failed or unanswered delete and a listing wait that runs out print the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyNotConfirmed(name: string, reason: string): string { return `the destroy of mvm-${name} did not confirm it gone: ${reason}. It may still stand and bill; check with \`mvm --backend beam list\` and end it with \`mvm --backend beam destroy ${name}\`.`; }
/// ```
fn destroy_not_confirmed(
    name: &str,
    reason: &str,
) -> String {
    return format!(
        "the destroy of {VM_PREFIX}{name} did not confirm it gone: {reason}. It may still stand and bill; check with `mvm --backend beam list` and end it with `mvm --backend beam destroy {name}`."
    );
}

/// Read the poll delay from the environment as today's `beamDestroyPollMs` does.
/// What:
///     `fn destroy_poll_ms() -> u64` reads `MVM_BEAM_DESTROY_POLL_MS`,
///     truncates its numeric value toward zero as JavaScript's `Math.trunc` does
///     and answers it when finite and positive,
///     else today's 1000 ms.
///     Its sibling is `beamDestroyPollMs` in `beam-configuration.ts:279`.
/// Why:
///     A test overrides the delay,
/// while an invalid or missing value keeps today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyPollMs(): number { const configured = Math.trunc(Number(process.env.MVM_BEAM_DESTROY_POLL_MS ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 1000; }
/// ```
fn destroy_poll_ms() -> u64 {
    // What: the variable's value as text, empty when unset.
    // Why:  an empty value parses to zero and keeps the default.
    let raw: String = env::var(DESTROY_POLL_ENV).unwrap_or_default();
    // What: the value with JavaScript's whitespace trimmed.
    // Why:  Number ignores that same whitespace around a number.
    let trimmed: &str = trim_javascript(raw.as_str());
    // What: the parsed number, or NaN when the text is not one.
    // Why:  a non-number keeps today's default.
    let parsed: f64 = if trimmed.is_empty() {
        0.0
    } else {
        trimmed.parse::<f64>().unwrap_or(f64::NAN)
    };
    // What: the number cut toward zero as `Math.trunc` does.
    // Why:  today's function truncates before testing positivity.
    let truncated: f64 = parsed.trunc();
    if truncated.is_finite() && truncated > 0.0 {
        return truncated as u64;
    }
    return DESTROY_POLL_MS;
}

/// Read the command's failure words when its delete fails or never answers.
/// What:
///     `fn rm_failure_reason(answer: &BeamAnswer) -> String` builds the part of the sentence
///     after `beam vm rm `,
///     naming a timeout or the exit status and quoting the masked streams when there are words.
///     Its sibling is today's inline template at `destroy-and-list.ts:234-238`.
/// Why:
///     Both a failed and an unanswered delete print this exact reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rmFailureReason(answer: BeamAnswer): string { const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim()); return `beam vm rm ${answer.timedOut ? 'did not finish before its deadline' : `exited ${String(answer.status)}`}${said === '' ? '' : `: ${said}`}`; }
/// ```
fn rm_failure_reason(answer: &BeamAnswer) -> String {
    // What: both streams joined in today's order and JavaScript-trimmed.
    // Why:  the sentence quotes the command's words from the two streams masked.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    // What: the masked words, empty when the command said nothing.
    // Why:  no identifier or address may reach the sentence.
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    // What: what the status is printed as, `undefined` when a signal ended the command.
    // Why:  today's template interpolates `String(undefined)` in that case.
    let status_text: String = match answer.status {
        Some(code) => format!("{code}"),
        None => String::from("undefined"),
    };
    // What: the timeout phrase or the exit phrase.
    // Why:  today's program words the two apart.
    let how: String = if answer.timed_out {
        String::from("did not finish before its deadline")
    } else {
        format!("exited {status_text}")
    };
    if said.is_empty() {
        return format!("beam vm rm {how}");
    }
    return format!("beam vm rm {how}: {said}");
}

/// Read one machine listing for the gone wait,
/// answering its rows or today's failure detail.
/// What:
///     `fn read_listing(command: &BeamCommand) -> Result<Vec<Machine>, String>` runs one
///     `beam vm list` call and turns a start,
/// deadline,
/// status,
/// JSON or incomplete-listing failure
///     into the text today's `waitUntilBeamGone` keeps in its last failure.
///     Its sibling is `readListing` in `machine-presence.ts:137-157`.
/// Why:
///     A failed listing read resets the gone reads and is quoted in the timeout sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readListing(command): Promise<Machine[] | ErrorDetail> { try { return await listBeamMachines(); } catch (error) { return caughtValueText(error); } }
/// ```
fn read_listing(command: &BeamCommand) -> Result<Vec<Machine>, String> {
    // What: the listing command's answer, or the missing-program sentence.
    // Why:  a command that cannot start is today's caught error detail.
    let answer: BeamAnswer = match run_with(command, &["vm", "list"], LIST_TIMEOUT_MS) {
        Ok(found) => found,
        Err(sentence) => return Err(sentence),
    };
    // What: the readable machines or the failure detail.
    // Why:  an incomplete listing's message is its safe summary, as today's caught error text is.
    return match machines_from_list_answer(&answer) {
        Ok(machines) => Ok(machines),
        Err(ListFailure::Failed {
            message,
        }) => Err(message),
        Err(ListFailure::Incomplete {
            summary,
            ..
        }) => Err(summary),
    };
}

/// Wait until two listing reads in a row find the machine gone,
/// or answer today's timeout sentence.
/// What:
///     `fn wait_until_gone(command: &BeamCommand, name: &str, full_name: &str) -> Result<(), String>`
///     reads the listing in a loop until `DESTROY_TIMEOUT_MS`,
///     returning when two reads in a row omit the full name,
///     sleeping the poll delay after each read,
///     and answering the masked failure sentence at the deadline.
///     Its sibling is `waitUntilBeamGone` in `machine-presence.ts:176-270`.
/// Why:
///     A destroy returns only once Beam's listing lets the machine go twice in a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitUntilBeamGone(command, name, fullName): Promise<void> { ... }
/// ```
fn wait_until_gone(
    command: &BeamCommand,
    name: &str,
    full_name: &str,
) -> Result<(), String> {
    // What: when this wait gives up.
    // Why:  today's two-minute bound limits the polling.
    let deadline: Instant = Instant::now() + Duration::from_millis(DESTROY_TIMEOUT_MS);
    // What: reads in a row that found the machine absent.
    // Why:  two in a row are today's confirmation.
    let mut gone_reads: u32 = 0;
    // What: the last state Beam reported while it still listed the machine.
    // Why:  the timeout sentence names it when no listing read failed.
    let mut last_status: String = String::new();
    // What: the last failure that kept a listing from being read.
    // Why:  the timeout sentence quotes it first when it is present.
    let mut last_failure: String = String::new();
    while Instant::now() < deadline {
        // What: this turn's listing read.
        // Why:  a failure resets the gone reads, and a found machine resets both fields.
        match read_listing(command) {
            Err(detail) => {
                last_failure = detail;
                last_status = String::new();
                gone_reads = 0;
            }
            Ok(machines) => {
                // What: the machine this listing names, when it still holds it.
                // Why:  the wait ends only after two reads omit it.
                let listed: Option<&Machine> = machines
                    .iter()
                    .find(|machine| return machine.full_name == full_name);
                match listed {
                    Some(machine) => {
                        last_status = machine.status.clone();
                        last_failure = String::new();
                        gone_reads = 0;
                    }
                    None => {
                        gone_reads += 1;
                        last_failure = String::new();
                        if gone_reads >= SETTLED_GONE_READS {
                            return Ok(());
                        }
                    }
                }
            }
        }
        // What: the deliberate pause between two listing reads.
        // Why:  today's wait sleeps after every read that did not confirm the machine gone.
        thread::sleep(Duration::from_millis(destroy_poll_ms()));
    }
    // What: what the bound ended on, in today's words.
    // Why:  a failed read, a still-listed state and no answer each have their own reason.
    let reason: String = if !last_failure.is_empty() {
        format!("the listing could not be read ({last_failure})")
    } else if !last_status.is_empty() {
        format!("the listing still showed it as {last_status} after {DESTROY_TIMEOUT_MS}ms")
    } else {
        format!("the listing gave no confirming answer within {DESTROY_TIMEOUT_MS}ms")
    };
    return Err(destroy_not_confirmed(name, reason.as_str()));
}

/// Whether the provider record standing under one machine name is a Beam record today's wrapper removes.
/// What:
///     `fn record_wants_removal(records_dir: &Path, name: &str) -> bool` reads
///     `<records_dir>/<name>.json`,
///     parses it and answers whether today's `isProviderRecord` accepts it and its provider is `beam`.
///     Its sibling is `records.read` and the provider check in `end-with-process.ts:302-304`.
/// Why:
///     The wrapper removes a valid Beam record after a confirmed destroy and leaves every other file alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordWantsRemoval(recordsDir: string, name: string): boolean { try { const value = JSON.parse(readFileSync(join(recordsDir, `${name}.json`), 'utf8')); return isProviderRecord(value) && value.provider === 'beam'; } catch { return false; } }
/// ```
fn record_wants_removal(
    records_dir: &Path,
    name: &str,
) -> bool {
    // What: the record file's path.
    // Why:  the record's name is the machine's name with `.json`.
    let path: PathBuf = records_dir.join(format!("{name}.json"));
    // What: the file's bytes, or no record when it cannot be read.
    // Why:  today's read turns every read failure into "no record".
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(found) => found,
        Err(_) => return false,
    };
    // What: the file's text, decoded as Node decodes it with replacement.
    // Why:  JSON.parse sees the same text today's program parses.
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    // What: the parsed JSON value, or no record when it is not JSON.
    // Why:  today's read catches a parse failure as no record.
    let value: Value = match serde_json::from_str(text.as_str()) {
        Ok(parsed) => parsed,
        Err(_) => return false,
    };
    return match record_of_value(&value) {
        // A plain valid record: only a Beam provider's record is removed.
        RecordReading::Plain {
            record,
        } => record.provider == BEAM_PROVIDER,
        // A value today's `isProviderRecord` refuses is no record.
        RecordReading::NotARecord => false,
        // A valid record in a shape the listing reader will not judge keeps its provider word for this check.
        RecordReading::Uncertain => {
            value.get("provider").and_then(Value::as_str) == Some(BEAM_PROVIDER)
        }
    };
}

/// Remove one machine's provider record and its temporary files as today's store does.
/// What:
///     `fn remove_record(records_dir: &Path, name: &str) -> Result<(), std::io::Error>` unlinks
///     `<name>.json`,
/// ignoring an absent file,
///     then unlinks every `.name.*.tmp` file in the folder and ignores an absent folder or file.
///     Its sibling is `records.remove` in `provider-records.ts:312-330` and `removeTemps` at `:93-109`.
/// Why:
///     The wrapper leaves no record of the machine it just destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeRecord(recordsDir: string, name: string): Promise<void> { try { await unlink(join(recordsDir, `${name}.json`)); } catch (error) { if (error.code === 'ENOENT') return; throw error; } ... removeTemps(name); }
/// ```
fn remove_record(
    records_dir: &Path,
    name: &str,
) -> Result<(), std::io::Error> {
    // What: the record file's path.
    // Why:  this is the file today's remove unlinks first.
    let path: PathBuf = records_dir.join(format!("{name}.json"));
    match fs::remove_file(path.as_path()) {
        Ok(()) => {}
        // An already absent record ends today's remove before its temporary files are looked for.
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }
    // What: the record folder's entries.
    // Why:  a crash before a rename may have left temporary files to remove.
    let entries = match fs::read_dir(records_dir) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    // What: the beginning of a temporary file for this machine.
    // Why:  only this machine's temporary files are removed.
    let prefix: String = format!(".{name}.");
    for entry in entries {
        // What: one folder entry, or its read failure.
        // Why:  a folder read failure is reported as today's loop reports it.
        let item = entry?;
        // What: the entry's file name as text.
        // Why:  the prefix and suffix patterns are text.
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if text.starts_with(prefix.as_str()) && text.ends_with(".tmp") {
            match fs::remove_file(item.path()) {
                Ok(()) => {}
                // An already absent temporary file is swallowed and ends today's loop.
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
                Err(error) => return Err(error),
            }
        }
    }
    return Ok(());
}

/// Answer a `destroy` or `rm` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer`
///     reads the one name word,
///     hands over every form outside the plain case before any Beam call or output,
///     lists Beam to find the exact full name,
///     asks the template listing when no machine matches,
///     deletes with today's words and deadline,
///     waits for two gone reads,
///     removes a Beam provider record after a confirmed destroy,
///     and prints today's info lines,
/// refusal and status.
///     Its sibling is today's `runDestroy` with `beamDestroy` and `processOwnedBackend`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every machine is not this module's plain case.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether `--all` was written beside no name word.
    // Why:  today's destroyAll sweeps folders and names every failure differently.
    if matches.get_flag("all") {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  `--by id` refuses and `--by name` keeps today's option handling, which a hand-over gives.
    if matches.get_one::<String>("by").is_some() {
        return SizesAnswer::HandOver;
    }
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose report and host-alias refusal are handed over before Beam starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or another destination.
    // Why:  this module prints only the plain stdout info lines.
    if logging_differs_from_plain() {
        return SizesAnswer::HandOver;
    }
    // What: whether the name is valid for Beam's machine rules and for the record path.
    // Why:  an invalid name changes nothing, and the record path is validated only after the destroy.
    if !valid_beam_name(name.as_str()) || !valid_record_name(name.as_str()) {
        return SizesAnswer::HandOver;
    }
    // What: the provider-record folder both today's wrapper and this module read.
    // Why:  an unresolvable folder is handed over before anything changes.
    let Some(records_dir) = provider_records_dir() else {
        return SizesAnswer::HandOver;
    };
    // What: the home folder holding the host's `vms` directory.
    // Why:  the folder under the machine's name decides between the plain case and a hand-over.
    let Some(home) = home_folder() else {
        return SizesAnswer::HandOver;
    };
    // What: the host folder this machine's name has.
    // Why:  a folder that stands there is today's folder-removal or local-machine case.
    let mut folder: PathBuf = home;
    for part in MVM_VMS_FOLDER_PARTS {
        folder.push(part);
    }
    folder.push(name.as_str());
    match fs::metadata(folder.as_path()) {
        // Any folder that stands there belongs to today's folder removal, which this module does not copy.
        Ok(_) => return SizesAnswer::HandOver,
        // An absent path (or one whose parent is a file) is today's "no folder" answer.
        Err(error)
            if error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory => {}
        // A probe that cannot tell whether a folder stands there is handed over.
        Err(_) => return SizesAnswer::HandOver,
    }
    // What: the parsed Beam command words, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's config refusal, printed after a hand-over before any output.
    let Some(command) = parse_beam_command() else {
        return SizesAnswer::HandOver;
    };
    // What: Beam's machine listing answer.
    // Why:  the exact full name decides whether anything is removed.
    let list_answer: BeamAnswer = match run_with(&command, &["vm", "list"], LIST_TIMEOUT_MS) {
        Ok(found) => found,
        Err(sentence) => return refused(String::new(), sentence),
    };
    // What: the readable owned machines, or today's listing failure.
    // Why:  a failed or incomplete listing never decides that a name is free.
    let machines: Vec<Machine> = match machines_from_list_answer(&list_answer) {
        Ok(found) => found,
        Err(ListFailure::Failed {
            message,
        }) => return refused(String::new(), message),
        Err(ListFailure::Incomplete {
            summary,
            ..
        }) => return refused(String::new(), summary),
    };
    // What: the full name Beam knows this machine by.
    // Why:  today's matcher compares the full name exactly.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: whether the listing holds any machine under that exact full name.
    // Why:  zero matches asks the templates, while one or more takes the delete path.
    let machine_found: bool = machines
        .iter()
        .any(|machine| return machine.full_name == full_name);
    // What: every line this command prints on standard output so far.
    // Why:  a later failure keeps the info lines already printed.
    let mut stdout = String::new();
    if !machine_found {
        // What: Beam's template listing answer.
        // Why:  a template name must be refused as a template, not as a missing machine.
        let template_answer: BeamAnswer =
            match run_with(&command, &["vm", "template", "list"], LIST_TIMEOUT_MS) {
                Ok(found) => found,
                Err(sentence) => return refused(stdout, sentence),
            };
        // What: the parsed template listing value, or today's failure sentence.
        // Why:  today's parse names the operation `vm template list`.
        let parsed: Value = match beam_json(&template_answer, "vm template list") {
            Ok(value) => value,
            Err(message) => return refused(stdout, message),
        };
        // What: the template rows, or today's not-a-list refusal.
        // Why:  only a JSON list is a template listing.
        let rows = match parsed.as_array() {
            Some(found) => found,
            None => {
                return refused(
                    stdout,
                    String::from("the beam command for vm template list answered no list"),
                );
            }
        };
        // What: every template name the answer carries, in order.
        // Why:  today's reader checks every row before the name is looked up.
        let mut template_names: Vec<String> = Vec::with_capacity(rows.len());
        for row in rows {
            // What: the row's object fields, or today's malformed-row refusal.
            // Why:  a row that is not an object has no readable name.
            let Some(object) = row.as_object() else {
                return refused(
                    stdout,
                    String::from(
                        "the beam command for vm template list answered a record with no name",
                    ),
                );
            };
            // What: the row's name text, or today's malformed-row refusal.
            // Why:  every template row must carry a text name.
            let Some(text) = object.get("name").and_then(Value::as_str) else {
                return refused(
                    stdout,
                    String::from(
                        "the beam command for vm template list answered a record with no name",
                    ),
                );
            };
            template_names.push(text.to_owned());
        }
        if template_names
            .iter()
            .any(|candidate| return candidate == name)
        {
            // What: the kind and the removal command today's sentence names for this template name.
            // Why:  dev-tools templates are removed by remove-image, every other template by remove-template.
            let (kind, remove_command): (&str, String) =
                if name.starts_with(BEAM_DEVTOOLS_TEMPLATE_PREFIX) {
                    (
                        "kept Beam dev-tools template",
                        format!("mvm --backend beam remove-image {name}"),
                    )
                } else {
                    (
                        "kept Beam run-commit template",
                        format!("mvm --backend beam remove-template {name}"),
                    )
                };
            return refused(
                stdout,
                format!(
                    "the name {name} is a {kind}, not a machine: remove it with `{remove_command}`"
                ),
            );
        }
        // What: today's info line saying the full name is no longer listed.
        // Why:  today's program logs it before the no-machine refusal.
        stdout.push_str(info_line(format!(
            "no Beam machine is named {full_name} any more"
        )));
        // What: today's refusal when no machine matched and no folder stood.
        // Why:  the sentence names the exact folder path this host would keep.
        return refused(
            stdout,
            format!(
                "no mvm-managed Beam machine named {name}, and this host keeps no folder for it either: {} does not exist",
                folder.display()
            ),
        );
    }
    // What: today's info line saying which full name is being destroyed.
    // Why:  today's program logs it before asking Beam to delete.
    stdout.push_str(info_line(format!("destroying {full_name}")));
    // What: what `beam vm rm` answered, or the missing-program sentence.
    // Why:  a failed or unanswered delete is reported with today's not-confirmed sentence.
    let remove_answer: BeamAnswer =
        match run_with(&command, &["vm", "rm", full_name.as_str()], RM_TIMEOUT_MS) {
            Ok(found) => found,
            Err(sentence) => return refused(stdout, sentence),
        };
    if remove_answer.timed_out || remove_answer.status != Some(0) {
        return refused(
            stdout,
            destroy_not_confirmed(name.as_str(), rm_failure_reason(&remove_answer).as_str()),
        );
    }
    // What: whether two reads in a row saw the machine gone before the wait ran out.
    // Why:  the destroy returns only after this confirmation.
    let waited: Result<(), String> = wait_until_gone(&command, name.as_str(), full_name.as_str());
    if let Err(message) = waited {
        return refused(stdout, message);
    }
    // What: today's info line saying the machine is destroyed.
    // Why:  today's program logs it just after the confirmation.
    stdout.push_str(info_line(format!(
        "VM {name} destroyed: Beam's listing no longer names {full_name}"
    )));
    // What: whether a valid provider record of this backend stands under the name.
    // Why:  today's wrapper reads the record after the destroy and removes only a Beam record.
    if record_wants_removal(records_dir.as_path(), name.as_str()) {
        match remove_record(records_dir.as_path(), name.as_str()) {
            Ok(()) => {}
            Err(error) => return refused(stdout, format!("{error}")),
        }
    }
    return SizesAnswer::Answered {
        stdout,
        stderr: String::new(),
        status: 0,
    };
}
