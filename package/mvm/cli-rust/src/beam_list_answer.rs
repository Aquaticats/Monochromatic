//! What:
//!     Answers `mvm --backend beam list` and its `ls` alias from one
//!     `beam vm list` call,
//!     printing today's rows,
//!     errors and exit status without starting Node.
//! Why:
//!     The listing reads one Beam answer and masks everything that looks like
//!     an address or identifier,
//!     and hands the call over before starting Beam when today's program reads
//!     provider records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts, backend/beam/destroy-and-list.ts and machine-presence.ts
//! ```

/// Import clap's parsed option values of the `list` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The optional `--prefix` was validated by clap and is read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the environment reader for the beam command and home folder.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The command,
///     its leading words and the provider-record folder come from the same variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the filesystem calls that find the provider-record folder and read
/// its metadata.
/// What:
///     `std::fs::metadata` reads one path's metadata without following a final symlink's content.
///     Its sibling `read_dir` lists entries.
/// Why:
///     An existing or unreadable provider-record folder makes the call hand over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the I/O traits and failure kind the runner and terminal width read.
/// What:
///     `ErrorKind` names a failure class such as `NotFound`,
///     `Read` collects pipe bytes,
///     and `IsTerminal` tells whether standard output is a terminal.
///     Their siblings are `io::Error` (a failure value) and `BufRead` (line reads).
/// Why:
///     An absent provider-record folder is no hand-over,
///     both pipes are drained while Beam runs,
///     and a terminal width chooses today's name column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable } from 'node:stream';
/// // Built in: process.stdout.isTTY and process.stdout.columns.
/// ```
use std::io::{
    ErrorKind,
    IsTerminal as _,
    Read,
};

/// Import the borrowed and owned filesystem path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The provider-record folder path is built from the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the process builder and stream kinds that start Beam.
/// What:
///     `Command` describes the program and its arguments,
///     `ExitStatus` is how it ended,
///     and `Stdio` wires its three streams.
///     Their sibling `Child` is the running process.
/// Why:
///     Beam starts with no standard input and captured output,
///     and is killed at its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};

/// Import the thread spawner that drains both output pipes.
/// What:
///     `std::thread::spawn` runs one closure on a new thread.
///     Its sibling `thread::scope` lends captured values instead of moving them.
/// Why:
///     Reading both pipes together keeps a large answer from blocking Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reads the pipes asynchronously, so no thread call is needed.
/// ```
use std::thread;

/// Import the clock and the pause between checks of Beam.
/// What:
///     `Instant` measures elapsed time and `Duration` names a span.
///     Their siblings are `SystemTime` (wall-clock time) and `u64` (a bare count of units).
/// Why:
///     One listing may run at most today's sixty seconds before it is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(60_000).
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the JSON value type read from Beam's answer.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every unknown shape with its own error.
/// Why:
///     Today's parser checks each listing row by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether a listing call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///which this one becomes when the listing answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
pub(crate) use crate::gcloud_sizes_settings::SizesAnswer;

//region Constants

/// Environment variable naming the command that runs Beam,
/// as a JSON array of non-empty strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_COMMAND_ENV = 'MVM_BEAM_COMMAND';
/// ```
const BEAM_COMMAND_ENV: &str = "MVM_BEAM_COMMAND";

/// Environment variable overriding the provider-record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_RECORDS_DIR_ENV = 'MVM_PROVIDER_RECORDS_DIR';
/// ```
const PROVIDER_RECORDS_DIR_ENV: &str = "MVM_PROVIDER_RECORDS_DIR";

/// Longest one Beam listing may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

/// Pause between two checks of whether Beam has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's child_process reports the close event itself.
/// ```
const POLL_MILLISECONDS: u64 = 10;

/// Prefix mvm gives every machine name it owns,
/// copied from `VM_PREFIX` in `package/mvm/cli/src/config.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
const VM_PREFIX: &str = "mvm-";

/// Mebibytes in one gibibyte,
/// the factor between Beam's `spec.memory` and GiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEBIBYTES_PER_GIBIBYTE = 1_024;
/// ```
const MEBIBYTES_PER_GIBIBYTE: f64 = 1_024.0;

/// Millicores in one virtual CPU,
/// the factor between Beam's `spec.cpu` and vCPUs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLICORES_PER_VCPU = 1_000;
/// ```
const MILLICORES_PER_VCPU: f64 = 1_000.0;

/// Smallest column width today's listing gives machine names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_COL_WIDTH = 24;
/// ```
const NAME_COL_WIDTH: usize = 24;

/// Columns today's listing keeps free beside the name column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHER_COLUMNS_WIDTH = 50;
/// ```
const OTHER_COLUMNS_WIDTH: usize = 50;

/// Terminal width assumed when standard output is not a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_TERMINAL_COLUMNS = 120;
/// ```
const DEFAULT_TERMINAL_COLUMNS: usize = 120;

/// Characters quoted from each end of a long command output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTED_END_CHARACTERS = 1_000;
/// ```
const QUOTED_END_CHARACTERS: usize = 1_000;

/// How many groups an IPv4 address has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IPV4_GROUP_COUNT = 4;
/// ```
const IPV4_GROUP_COUNT: usize = 4;

/// Longest one decimal group of an IPv4 address,
/// in digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IPV4_GROUP_MAX_DIGITS = 3;
/// ```
const IPV4_GROUP_MAX_DIGITS: usize = 3;

/// Shortest token treated as an address or UUID shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADDRESS_SHAPE_MIN_LENGTH = 8;
/// ```
const ADDRESS_SHAPE_MIN_LENGTH: usize = 8;

/// Fewest separators a token needs to look like an address or UUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADDRESS_SHAPE_MIN_SEPARATORS = 2;
/// ```
const ADDRESS_SHAPE_MIN_SEPARATORS: usize = 2;

/// Shortest token treated as a long provider identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTIFIER_MIN_LENGTH = 20;
/// ```
const IDENTIFIER_MIN_LENGTH: usize = 20;

/// Prefix of a Beam VM identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_IDENTIFIER_PREFIX = 'vm-';
/// ```
const VM_IDENTIFIER_PREFIX: &str = "vm-";

/// Shortest name after that prefix treated as an identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_IDENTIFIER_MIN_BODY = 8;
/// ```
const VM_IDENTIFIER_MIN_BODY: usize = 8;

/// Message today's incomplete listing prints,
/// built the way `IncompleteListingError` builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summary = `VM listing incomplete. Could not read ${unavailable}. Additional machines may exist. Retry the listing before relying on a name being free.`;
/// ```
const INCOMPLETE_PREFIX: &str = "VM listing incomplete. Could not read ";
/// Closing sentence of today's incomplete-listing summary.
const INCOMPLETE_SUFFIX: &str =
    ". Additional machines may exist. Retry the listing before relying on a name being free.";

//endregion Constants

//region Value types

/// What one run of the `beam` command answered.
/// What:
///     `BeamAnswer` holds the exit status when Beam ended by itself,
///     both streams and whether the deadline ended it.
///     Its sibling is the TypeScript `BeamAnswer` type.
/// Why:
///     The parser words a failure from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
struct BeamAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended Beam.
    status: Option<i32>,
    /// Everything Beam wrote on standard output.
    stdout: String,
    /// Everything Beam wrote on standard error.
    stderr: String,
    /// Whether this call's deadline ended Beam.
    timed_out: bool,
}

/// One mvm-owned Beam machine as the listing displays it.
/// What:
///     `Machine` holds the unprefixed name,
///     Beam's lower-cased state and the optional sizes read from its spec.
///     Its sibling is the TypeScript `VmInfo`,
/// which also carries fields Beam does not fill.
/// Why:
///     One machine record answers one printed row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { name: string; state: string; vcpus?: number; memoryGiB?: number };
/// ```
struct Machine {
    /// Full name before the mvm prefix is removed.
    full_name: String,
    /// State Beam reports,
    /// lower-cased.
    status: String,
    /// Virtual CPUs the machine has,
    /// or nothing when the spec carries none.
    vcpus: Option<f64>,
    /// Memory in gibibytes,
    /// or nothing when the spec carries none.
    memory_gib: Option<f64>,
}

/// Why one listing call did not produce a complete machine list.
/// What:
///     `Failed` carries today's error sentence for a whole failed listing,
///     and `Incomplete` carries readable machines beside today's safe summary.
///     Their sibling is the TypeScript `IncompleteListingError` and plain `Error` pair.
/// Why:
///     The display prints readable rows before an incomplete listing fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failure = { kind: 'failed'; message: string } | { kind: 'incomplete'; machines: Machine[]; summary: string };
/// ```
enum ListFailure {
    /// The listing could not be read at all.
    Failed(String),
    /// Some readable machines exist beside unreadable rows.
    Incomplete {
        /// Readable owned machines to display.
        machines: Vec<Machine>,
        /// Safe summary with no names or provider text.
        summary: String,
    },
}

//endregion Value types

//region Masking

/// Whether a character is a hexadecimal digit.
/// What:
///     `fn is_hex_digit(c: char) -> bool` accepts `0`-`9`,
///     `a`-`f` and `A`-`F`.
///     Its sibling is `is_decimal_digit`,
/// which accepts only `0`-`9`.
/// Why:
///     Address and identifier shapes are recognised by this alphabet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHexDigit = (c: string) => /^[0-9a-fA-F]$/.test(c);
/// ```
fn is_hex_digit(character: char) -> bool {
    return character.is_ascii_digit()
        || ('a'..='f').contains(&character)
        || ('A'..='F').contains(&character);
}

/// Whether a character belongs to an identifier's alphabet.
/// What:
///     `fn is_identifier_char(c: char) -> bool` accepts ASCII letters,
///     digits,
///     hyphen and underscore.
///     Its sibling is `is_token_separator`,
/// which ends a token.
/// Why:
///     A long token of this alphabet is masked as a provider identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isIdentifierChar = (c: string) => isHexDigit(c) || c === '-' || c === '_' || /[g-zG-Z]/.test(c);
/// ```
fn is_identifier_char(character: char) -> bool {
    return is_hex_digit(character)
        || character == '-'
        || character == '_'
        || ('g'..='z').contains(&character)
        || ('G'..='Z').contains(&character);
}

/// Whether a character separates words in Beam's output.
/// What:
///     `fn is_token_separator(c: char) -> bool` accepts whitespace and the
///     punctuation that ends a token.
///     Its sibling is `is_identifier_char`,
/// which continues one.
/// Why:
///     Masking scans one whole token at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTokenSeparator = (c: string) => ' \t\n\r"\'(),;<>[]{}'.includes(c);
/// ```
fn is_token_separator(character: char) -> bool {
    return matches!(
        character,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '"'
            | '\''
            | '('
            | ')'
            | ','
            | ';'
            | '<'
            | '>'
            | '['
            | ']'
            | '{'
            | '}'
    );
}

/// Whether a character is a decimal digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDecimalDigit = (c: string) => c >= '0' && c <= '9';
/// ```
fn is_decimal_digit(character: char) -> bool {
    return character.is_ascii_digit();
}

/// Whether a token looks like an IPv4 address.
/// What:
///     `fn looks_like_an_ipv4(token: &str) -> bool` requires four dot-separated
///     groups of one to three decimal digits.
///     Its sibling is `looks_like_an_address_or_uuid`,
/// which matches IPv6 and UUID shapes.
/// Why:
///     Such a token is masked before it can reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeAnIpv4 = (token) => { const groups = token.split('.'); ... };
/// ```
fn looks_like_an_ipv4(token: &str) -> bool {
    // What: the dot-separated groups of the token, collected once.
    // Why:  the count and each group's shape decide the answer.
    let groups: Vec<&str> = token.split('.').collect();
    if groups.len() != IPV4_GROUP_COUNT {
        return false;
    }
    for group in groups {
        // What: this group's length in characters.
        // Why:  an empty group or one over three digits is not an IPv4 address.
        let length: usize = group.chars().count();
        if length == 0 || length > IPV4_GROUP_MAX_DIGITS {
            return false;
        }
        for character in group.chars() {
            if !is_decimal_digit(character) {
                return false;
            }
        }
    }
    return true;
}

/// Whether a token looks like an IPv6 address or a UUID.
/// What:
///     `fn looks_like_an_address_or_uuid(token: &str) -> bool` requires at least
///     eight characters,
///     two separators and only hexadecimal digits,
///     separators and dots.
///     Its sibling is `looks_like_an_ipv4`,
/// which matches dotted decimal groups.
/// Why:
///     Such a token is masked before it can reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeAddressOrUuid = (token) => { ... };
/// ```
fn looks_like_an_address_or_uuid(token: &str) -> bool {
    // What: the token's length in UTF-16 code units, as JavaScript counts it.
    // Why:  today's minimum is measured in the same units.
    let length: usize = utf16_length(token);
    if length < ADDRESS_SHAPE_MIN_LENGTH {
        return false;
    }
    // What: how many `:` or `-` characters the token holds.
    // Why:  at least two separators are required.
    let mut separators: usize = 0;
    for character in token.chars() {
        if character == ':' || character == '-' {
            separators += 1;
        }
    }
    if separators < ADDRESS_SHAPE_MIN_SEPARATORS {
        return false;
    }
    for character in token.chars() {
        if is_hex_digit(character) || character == ':' || character == '-' || character == '.' {
            continue;
        }
        return false;
    }
    return true;
}

/// Whether a token looks like a long provider identifier or secret.
/// What:
///     `fn looks_like_an_identifier(token: &str) -> bool` matches a name beginning
///     `vm-` with a long identifier body,
///     or any identifier-shaped token of at least twenty characters holding a digit.
///     Its sibling is `looks_like_an_address_or_uuid`,
/// which matches address punctuation.
/// Why:
///     Such a token is masked before it can reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeAnIdentifier = (token) => { ... };
/// ```
fn looks_like_an_identifier(token: &str) -> bool {
    if token.starts_with(VM_IDENTIFIER_PREFIX)
        && utf16_length(token) > (VM_IDENTIFIER_PREFIX.len() + VM_IDENTIFIER_MIN_BODY)
    {
        // What: the token's characters after the `vm-` prefix.
        // Why:  every one must belong to the identifier alphabet.
        let body: &str = &token[VM_IDENTIFIER_PREFIX.len()..];
        for character in body.chars() {
            if !is_identifier_char(character) {
                return false;
            }
        }
        return true;
    }
    if utf16_length(token) < IDENTIFIER_MIN_LENGTH {
        return false;
    }
    // What: whether the token carries a decimal digit.
    // Why:  today's shape requires at least one digit.
    let mut has_digit: bool = false;
    for character in token.chars() {
        if !is_identifier_char(character) {
            return false;
        }
        if is_decimal_digit(character) {
            has_digit = true;
        }
    }
    return has_digit;
}

/// Count a text's UTF-16 code units.
/// What:
///     `fn utf16_length(text: &str) -> usize` counts the units JavaScript's
///     `string.length` counts.
///     Its sibling is `text.len()`,
/// which counts UTF-8 bytes.
/// Why:
///     Today's threshold checks and padding measure JavaScript string lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const utf16Length = (text) => text.length;
/// ```
fn utf16_length(text: &str) -> usize {
    return text.encode_utf16().count();
}

/// Quote a long command output's two ends without exceeding today's size.
/// What:
///     `fn excerpt_of_command_output(text: &str) -> String` returns a short text
///     unchanged,
///     or its first and last thousand UTF-16 units with the left-out byte count between.
///     Its sibling is today's `excerptOfCommandOutput`.
/// Why:
///     A huge Beam error must stay readable and bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excerptOfCommandOutput(text) { ... }
/// ```
fn excerpt_of_command_output(text: &str) -> String {
    // What: the text's UTF-16 units, the unit JavaScript slices count.
    // Why:  the two quoted ends are cut on the same boundaries today's code uses.
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS {
        return text.to_owned();
    }
    // What: the quoted beginning and end as text.
    // Why:  both are printed around the left-out byte count.
    let beginning: String = String::from_utf16_lossy(&units[..QUOTED_END_CHARACTERS]);
    let end: String = String::from_utf16_lossy(&units[units.len() - QUOTED_END_CHARACTERS..]);
    // What: bytes quoted at both ends and bytes in the whole text.
    // Why:  today's message states how many bytes the middle lost.
    let quoted_bytes: usize = beginning.len() + end.len();
    let total_bytes: usize = text.len();
    return format!(
        "{beginning}\n[... {} of {total_bytes} bytes left out ...]\n{end}",
        total_bytes - quoted_bytes
    );
}

/// Replace what looks like a provider's address,
/// identifier,
/// link or account in
/// one output with `<masked>`,
/// and cut a long output to its two ends.
/// What:
///     `pub(crate) fn mask_beam_text(text: &str) -> String` scans once,
///     masks URLs whole and every token matching an address,
///     UUID,
///     email or long identifier.
///     Its sibling is today's `maskBeamText`.
/// Why:
///     No identifier or address may reach a listing line or an error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskBeamText(text: string): string { ... }
/// ```
pub(crate) fn mask_beam_text(text: &str) -> String {
    // What: the output pieces collected in order.
    // Why:  each piece is the original text or one `<masked>` marker.
    let mut output: Vec<String> = Vec::new();
    // What: where the scan stands, as a byte index in `text`.
    // Why:  every token starts and ends on character boundaries.
    let mut index: usize = 0;
    while index < text.len() {
        // What: the rest of the text from the scan cursor.
        // Why:  a URL is recognised by its leading `https://` or `http://`.
        let rest: &str = &text[index..];
        let url_start: bool = rest.starts_with("https://") || rest.starts_with("http://");
        if url_start {
            index += if rest.starts_with("https://") {
                "https://".len()
            } else {
                "http://".len()
            };
            // What: advance through every character until a token separator.
            // Why:  a URL is masked whole, including its path and query.
            while let Some(character) = text[index..].chars().next() {
                if is_token_separator(character) {
                    break;
                }
                index += character.len_utf8();
            }
            output.push(String::from("<masked>"));
            continue;
        }
        // What: the character at the scan cursor.
        // Why:  a separator stays as it is and everything else starts a token.
        let character: char = match text[index..].chars().next() {
            Some(found) => found,
            None => break,
        };
        if is_token_separator(character) {
            output.push(character.to_string());
            index += character.len_utf8();
            continue;
        }
        // What: where this token starts.
        // Why:  its slice is tested once its end is known.
        let token_start: usize = index;
        while index < text.len() {
            // What: the character now at the cursor.
            // Why:  a separator ends the token without belonging to it.
            let next_character: char = match text[index..].chars().next() {
                Some(found) => found,
                None => break,
            };
            if is_token_separator(next_character) {
                break;
            }
            index += next_character.len_utf8();
        }
        // What: the complete token.
        // Why:  its shape decides whether it is masked.
        let token: &str = &text[token_start..index];
        let masked: bool = looks_like_an_ipv4(token)
            || looks_like_an_address_or_uuid(token)
            || looks_like_an_identifier(token)
            || (token.contains('@') && token.contains('.'));
        output.push(if masked {
            String::from("<masked>")
        } else {
            token.to_owned()
        });
    }
    // What: all pieces joined into one text.
    // Why:  the excerpt judges and cuts the masked whole.
    let joined: String = output.concat();
    return excerpt_of_command_output(joined.as_str());
}

//endregion Masking

//region Provider records and command

/// Find the provider-record folder today's program reads.
/// What:
///     `fn provider_records_dir() -> Option<PathBuf>` answers the trimmed
///     `MVM_PROVIDER_RECORDS_DIR` override,
///     else `~/.local/share/mvm/provider-records`,
///     and nothing when HOME is unset or empty.
///     Its sibling is today's `providerRecordsDir`.
/// Why:
///     The Rust program hands over before starting Beam whenever that folder exists or cannot be checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerRecordsDir(): string { const override = (process.env.MVM_PROVIDER_RECORDS_DIR ?? '').trim(); return override !== '' ? override : join(DATA_DIR, 'provider-records'); }
/// ```
fn provider_records_dir() -> Option<PathBuf> {
    // What: the override variable's trimmed value.
    // Why:  a non-empty override replaces the folder under HOME.
    let override_text: String = env::var(PROVIDER_RECORDS_DIR_ENV).unwrap_or_default();
    let trimmed: &str = override_text.trim();
    if !trimmed.is_empty() {
        return Some(PathBuf::from(trimmed));
    }
    // What: the home folder's text value.
    // Why:  today's data folder stands under it.
    let home: String = env::var("HOME").ok()?;
    if home.is_empty() {
        return None;
    }
    return Some(
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("mvm")
            .join("provider-records"),
    );
}

/// Whether today's program would read provider records or sweep them for this call.
/// What:
///     `fn reads_provider_records() -> bool` answers true when the folder cannot be
///     located,
///     exists,
///     or fails metadata for any reason other than absence.
///     Its sibling is today's `sweepEndedRunMachines` and `printListing` store reads.
/// Why:
///     Any read of those records may sweep machines or print lines,
/// so the call hands over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readsProviderRecords = () => { const dir = providerRecordsDir(); return statSync(dir, { throwIfNoEntry: false }) !== undefined; };
/// ```
fn reads_provider_records() -> bool {
    // What: the provider-record folder, absent when HOME cannot name one.
    // Why:  an unknown folder is handed over so today's program decides what it holds.
    let Some(directory) = provider_records_dir() else {
        return true;
    };
    return match fs::metadata(directory.as_path()) {
        Ok(_) => true,
        Err(error) => error.kind() != ErrorKind::NotFound,
    };
}

/// Whether the call named `--verbose` before its `--` boundary.
/// What:
///     `fn names_verbose(words: &[String]) -> bool` checks the words before the
///     first `--`.
///     Its sibling is today's `reportCliFailure` verbose check.
/// Why:
///     A verbose failure prints Node's inspected error,
/// which this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesVerbose = (rawArgs) => rawArgs.slice(0, boundary).includes('--verbose');
/// ```
fn names_verbose(words: &[String]) -> bool {
    // What: the index of `--`, or the list's end when absent.
    // Why:  only words before the boundary are infrastructure flags.
    let boundary: usize = match words.iter().position(|word| return word == "--") {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--verbose" {
            return true;
        }
    }
    return false;
}

/// Whether the call named `--host` before its `--` boundary.
/// What:
///     `fn names_host(words: &[String]) -> bool` checks the words before the
///     first `--`.
///     Its sibling is today's `hostAliasForKind` refusal.
/// Why:
///     Beam refuses a host alias,
/// so the call hands over before starting Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesHost = (rawArgs) => rawArgs.slice(0, boundary).some((w) => w === '--host' || w.startsWith('--host='));
/// ```
fn names_host(words: &[String]) -> bool {
    let boundary: usize = match words.iter().position(|word| return word == "--") {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--host" || word.starts_with("--host=") {
            return true;
        }
    }
    return false;
}

/// Read the `beam` command and its leading arguments from the environment.
/// What:
///     `fn beam_command() -> Option<(String, Vec<String>)>` answers `beam` alone
///     when the variable is unset or empty,
///     or the parsed JSON array's first word and the rest.
///     Its sibling is today's `beamCommand` and `parseToolCommand`.
/// Why:
///     A malformed variable is handed over to today's precise refusal before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamCommand(): readonly [string, ...string[]] { ... }
/// ```
fn beam_command() -> Option<(String, Vec<String>)> {
    // What: the variable's text value, empty when unset.
    // Why:  empty means the bare `beam` name on PATH.
    let value: String = env::var(BEAM_COMMAND_ENV).unwrap_or_default();
    if value.is_empty() {
        return Some((String::from("beam"), Vec::new()));
    }
    // What: the parsed JSON array value, or nothing when it is not JSON.
    // Why:  a malformed variable is today's refusal to print.
    let parsed: Value = serde_json::from_str(value.as_str()).ok()?;
    // What: the array elements.
    // Why:  every element must be a non-empty string.
    let elements = parsed.as_array()?;
    if elements.is_empty() {
        return None;
    }
    // What: the array's words collected in order.
    // Why:  the first is the executable and the rest lead its arguments.
    let mut words: Vec<String> = Vec::with_capacity(elements.len());
    for element in elements {
        // What: this element as text, or a hand-over for any other JSON shape.
        // Why:  today's parser accepts only non-empty strings.
        let word: &str = element.as_str()?;
        if word.is_empty() {
            return None;
        }
        words.push(word.to_owned());
    }
    // What: the words split into executable and leading arguments.
    // Why:  Command::new takes only the executable.
    let mut iterator = words.into_iter();
    let executable: String = iterator.next()?;
    let leading: Vec<String> = iterator.collect();
    return Some((executable, leading));
}

/// Replace this process's answer on systems where the terminal width is unknown.
/// What:
///     `fn terminal_columns() -> usize` answers standard output's terminal width
///     when it is a terminal,
///     else today's default of 120.
///     Its sibling is Node's `process.stdout.columns ?? 120`.
/// Why:
///     Today's name column width depends on the terminal's width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terminalColumns = process.stdout.columns ?? 120;
/// ```
fn terminal_columns() -> usize {
    if !std::io::stdout().is_terminal() {
        return DEFAULT_TERMINAL_COLUMNS;
    }
    // What: a zeroed terminal-size structure filled by the ioctl call.
    // Why:  the kernel writes the terminal's rows and columns into it.
    let mut size: libc::winsize = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `size` is a valid writable winsize for this process's standard output,
    // and TIOCGWINSZ only writes that structure.
    let result: i32 = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) };
    if result == 0 && size.ws_col > 0 {
        return usize::from(size.ws_col);
    }
    return DEFAULT_TERMINAL_COLUMNS;
}

//endregion Provider records and command

//region Running

/// Read every byte one pipe writes.
/// What:
///     `fn read_all_bytes(mut stream: impl Read) -> Vec<u8>` reads until end of
///     file and answers the bytes.
///     Its sibling is Node's `for await` over a readable stream.
/// Why:
///     The reader thread drains Beam's pipe while the main thread waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readAllBytes = async (stream) => { const chunks = []; for await (const chunk of stream) chunks.push(chunk); return Buffer.concat(chunks); };
/// ```
fn read_all_bytes(mut stream: impl Read) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    return bytes;
}

/// Start Beam with today's words,
/// environment and deadline and keep its answer.
/// What:
///     `fn run_beam(...) -> Option<BeamAnswer>` runs the executable with leading
///     arguments followed by `--no-input --json vm list`,
///     kills it at the deadline and answers its streams and status.
///     Its sibling is today's `runBeam` with `listBeamMachines`.
/// Why:
///     One listing is one Beam call with these exact words and limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBeamList(executable, leading) { ... }
/// ```
fn run_beam(listing: &BeamListing) -> Option<BeamAnswer> {
    // What: the complete command builder with the executable and leading words.
    // Why:  the rest adds today's flags and captured streams.
    let mut command: Command = Command::new(listing.executable.as_str());
    command.args(listing.leading.as_slice());
    command.args(["--no-input", "--json", "vm", "list"]);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // What: the moment the deadline counts from.
    // Why:  a program that never answers must be stopped after sixty seconds.
    let started: Instant = Instant::now();
    // What: the started Beam process, or a hand-over when it cannot start.
    // Why:  today's program prints the precise missing-program refusal.
    let mut child = match command.spawn() {
        Ok(started_child) => started_child,
        Err(_) => return None,
    };
    // What: the reader thread for standard output, when the pipe exists.
    // Why:  draining both pipes together avoids filling one and blocking Beam.
    let stdout_reader = child.stdout.take().map(|pipe| {
        return thread::spawn(move || {
            return read_all_bytes(pipe);
        });
    });
    // What: the reader thread for standard error, when the pipe exists.
    // Why:  the error stream is part of today's masked failure text.
    let stderr_reader = child.stderr.take().map(|pipe| {
        return thread::spawn(move || {
            return read_all_bytes(pipe);
        });
    });
    // What: how Beam finished, or the deadline that stopped it.
    // Why:  the parser's wording depends on both.
    let mut exit_status: Option<ExitStatus> = None;
    let mut timed_out: bool = false;
    loop {
        match child.try_wait() {
            Ok(Some(finished)) => {
                exit_status = Some(finished);
                break;
            }
            Ok(None) => {
                if started.elapsed() >= Duration::from_millis(LIST_TIMEOUT_MS) {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                thread::sleep(Duration::from_millis(POLL_MILLISECONDS));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
    // What: the bytes both pipes wrote before Beam ended.
    // Why:  the parser reads them as UTF-8 text like Node's stream collector.
    let stdout_bytes: Vec<u8> = match stdout_reader {
        Some(reader) => reader.join().unwrap_or_default(),
        None => Vec::new(),
    };
    let stderr_bytes: Vec<u8> = match stderr_reader {
        Some(reader) => reader.join().unwrap_or_default(),
        None => Vec::new(),
    };
    // What: the exit status when Beam ended by itself.
    // Why:  an absent status means a signal or the deadline ended it.
    let status: Option<i32> = match exit_status {
        Some(finished) => finished.code(),
        None => None,
    };
    return Some(BeamAnswer {
        status,
        stdout: String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned(),
        stderr: String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned(),
        timed_out,
    });
}

/// The command words one Beam listing starts with.
/// What:
///     `BeamListing` holds the executable and its leading arguments.
///     Its sibling is the parsed words from the stand-in command variable.
/// Why:
///     The runner needs both parts separately to build a `Command`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamListing = { executable: string; leading: string[] };
/// ```
struct BeamListing {
    /// Executable name or path of Beam.
    executable: String,
    /// Arguments placed before today's own words.
    leading: Vec<String>,
}

//endregion Running

//region Parsing

/// Build the error sentence for a failed Beam command answer.
/// What:
///     `fn parse_beam_error(answer: &BeamAnswer) -> String` checks the deadline,
///     nonzero status and JSON parse in today's order and returns the first
///     failure sentence.
///     Its sibling is today's `parseBeamJson` and the returned JSON value pair.
/// Why:
///     The failure wording and masking must match today's program exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBeamJson({ answer, what }) { ... }
/// ```
fn parse_beam_json(answer: &BeamAnswer) -> Result<Value, String> {
    // What: the command's own words masked before any message quotes them.
    // Why:  no identifier or address may reach an error line.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let said: String = mask_beam_text(combined.trim());
    // What: the closing clause that names what Beam said, empty when it said nothing.
    // Why:  today's sentences add it only when there are words.
    let said_clause: String = if said.is_empty() {
        String::new()
    } else {
        format!(": {said}")
    };
    if answer.timed_out {
        let deadline_clause: String = if said.is_empty() {
            String::new()
        } else {
            format!("; it said: {said}")
        };
        return Err(format!(
            "the beam command for vm list did not finish before its deadline{deadline_clause}"
        ));
    }
    if let Some(status) = answer.status
        && status != 0
    {
        return Err(format!(
            "the beam command for vm list exited {status}{said_clause}"
        ));
    }
    return match serde_json::from_str::<Value>(answer.stdout.as_str()) {
        Ok(parsed) => Ok(parsed),
        Err(_) => {
            let no_json_clause: String = if said.is_empty() {
                String::new()
            } else {
                format!("; it said: {said}")
            };
            Err(format!(
                "the beam command for vm list printed no JSON{no_json_clause}"
            ))
        }
    };
}

/// Read one owned Beam record into the fields the listing displays.
/// What:
///     `fn machine_of_record` reads `name`,
///     `status` and the optional `spec.cpu` and `spec.memory`,
///     ignoring every provider identifier or address.
///     Its sibling is today's `machineOfRecord` and `beamVmInfoOf` pair.
/// Why:
///     No provider identifier or address can reach a listing row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineOfRecord(value) { ... }
/// ```
fn machine_of_record(value: &Value) -> Machine {
    // What: the record's object fields, which the caller has already checked.
    // Why:  name and status are read by their keys.
    let object = match value.as_object() {
        Some(found) => found,
        None => {
            return Machine {
                full_name: String::new(),
                status: String::new(),
                vcpus: None,
                memory_gib: None,
            };
        }
    };
    // What: the record's name as Beam printed it, empty when it carries no text.
    // Why:  every owned row begins with the mvm prefix.
    let name: &str = object
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    // What: the spec block, empty when the record carries no object there.
    // Why:  a record without a spec reports no size fields.
    let empty_map = serde_json::Map::new();
    let spec = match object.get("spec") {
        Some(Value::Object(found)) => found,
        _ => &empty_map,
    };
    // What: CPU in millicores when the spec carries a number.
    // Why:  vCPUs are printed only when this is a positive number.
    let vcpus: Option<f64> = match spec.get("cpu").and_then(Value::as_f64) {
        Some(cpu) => {
            let converted: f64 = cpu / MILLICORES_PER_VCPU;
            if converted > 0.0 {
                Some(converted)
            } else {
                None
            }
        }
        None => None,
    };
    // What: memory in gibibytes when the spec carries a number.
    // Why:  memory is printed only when this is a positive number.
    let memory_gib: Option<f64> = match spec.get("memory").and_then(Value::as_f64) {
        Some(memory) => {
            let converted: f64 = memory / MEBIBYTES_PER_GIBIBYTE;
            if converted > 0.0 {
                Some(converted)
            } else {
                None
            }
        }
        None => None,
    };
    // What: the status lower-cased, empty when the record carries no text.
    // Why:  today's listing prints Beam's state in lower case.
    let status: String = match object.get("status").and_then(Value::as_str) {
        Some(text) => text.to_lowercase(),
        None => String::new(),
    };
    return Machine {
        full_name: name.to_owned(),
        status,
        vcpus,
        memory_gib,
    };
}

/// Build the summary today's incomplete listing prints.
/// What:
///     `fn incomplete_summary(unreadable: usize) -> String` names one or some
///     unreadable Beam machine rows and gives today's retry advice.
///     Its sibling is the TypeScript `IncompleteListingError` summary.
/// Why:
///     The summary is safe to print with a round's prefix and never names a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summary = `VM listing incomplete. Could not read ${unreadable === 1 ? 'one Beam machine row' : 'some Beam machine rows'}. Additional machines may exist. Retry the listing before relying on a name being free.`;
/// ```
fn incomplete_summary(unreadable: usize) -> String {
    // What: the words naming how many rows could not be read.
    // Why:  today's summary says one or some without a count.
    let unavailable: &str = if unreadable == 1 {
        "one Beam machine row"
    } else {
        "some Beam machine rows"
    };
    return format!("{INCOMPLETE_PREFIX}{unavailable}{INCOMPLETE_SUFFIX}");
}

/// Read the machine rows a Beam listing answer carries.
/// What:
///     `fn machines_from_list_answer` parses the JSON list,
///     drops foreign names before their fields are read,
///     keeps readable owned machines and classifies failures.
///     Its sibling is today's `machinesFromListAnswer`.
/// Why:
///     Readable owned rows survive one broken row while a full failure keeps today's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machinesFromListAnswer({ answer }) { ... }
/// ```
fn machines_from_list_answer(answer: &BeamAnswer) -> Result<Vec<Machine>, ListFailure> {
    // What: the parsed answer value, or today's failure sentence.
    // Why:  every later check reads the parsed JSON tree.
    let parsed: Value = match parse_beam_json(answer) {
        Ok(value) => value,
        Err(message) => return Err(ListFailure::Failed(message)),
    };
    // What: the array of machine rows, or today's not-a-list failure.
    // Why:  only a JSON list is a Beam machine listing.
    let rows = match parsed.as_array() {
        Some(found) => found,
        None => {
            return Err(ListFailure::Failed(String::from(
                "the beam command for vm list answered JSON that is not a list",
            )));
        }
    };
    // What: readable owned machines collected so far.
    // Why:  an incomplete listing displays them.
    let mut verified: Vec<Machine> = Vec::new();
    // What: how many rows could not be read.
    // Why:  a pure foreign listing is not incomplete.
    let mut unreadable: usize = 0;
    // What: the first failure sentence of an unreadable row.
    // Why:  a listing with no readable owned row keeps that existing failure.
    let mut first_failure: Option<String> = None;
    for row in rows {
        // What: the row's object fields, or an unreadable row.
        // Why:  a row that is not an object counts as unreadable.
        let object = match row.as_object() {
            Some(found) => found,
            None => {
                unreadable += 1;
                if first_failure.is_none() {
                    first_failure = Some(String::from(
                        "the beam command for vm list answered a record that is not an object",
                    ));
                }
                continue;
            }
        };
        // What: the row's name when it is text.
        // Why:  a foreign name is dropped before any other field is read.
        let name: &str = match object.get("name").and_then(Value::as_str) {
            Some(text) => text,
            None => {
                unreadable += 1;
                if first_failure.is_none() {
                    first_failure = Some(String::from(
                        "the beam command for vm list answered a record with no name",
                    ));
                }
                continue;
            }
        };
        if !name.starts_with(VM_PREFIX) {
            continue;
        }
        verified.push(machine_of_record(row));
    }
    if unreadable == 0 {
        return Ok(verified);
    }
    if verified.is_empty() {
        return Err(ListFailure::Failed(match first_failure {
            Some(message) => message,
            None => String::from("the beam command for vm list answered no readable record"),
        }));
    }
    return Err(ListFailure::Incomplete {
        machines: verified,
        summary: incomplete_summary(unreadable),
    });
}

//endregion Parsing

//region Display

/// Pad a name cell to a column width,
/// measuring JavaScript string length.
/// What:
///     `fn pad_name(name: &str, width: usize) -> String` adds spaces until the
///     name's UTF-16 length reaches `width`,
///     or leaves it whole when it is longer.
///     Its sibling is JavaScript's `string.padEnd`.
/// Why:
///     Today's rows align names in the column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const padName = (name, width) => name.padEnd(width);
/// ```
fn pad_name(
    name: &str,
    width: usize,
) -> String {
    // What: how many UTF-16 units the name occupies.
    // Why:  padding adds spaces to reach the chosen column width.
    let length: usize = utf16_length(name);
    if length >= width {
        return name.to_owned();
    }
    // What: the name with the needed trailing spaces appended.
    // Why:  every name cell in the listing has the same width.
    let mut padded: String = String::with_capacity(name.len() + (width - length));
    padded.push_str(name);
    for _ in 0..(width - length) {
        padded.push(' ');
    }
    return padded;
}

/// Print one listing's rows and side lines in today's words.
/// What:
///     `fn show_rows` applies the prefix rule,
///     pads names to today's column,
///     prints one row per machine and the left-out count when a prefix hid machines.
///     Its sibling is TypeScript's `showRows` for the fields Beam fills.
/// Why:
///     A listing with a prefix names only this round's machines and counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showRows({ vms, prefix, complete }) { ... }
/// ```
fn show_rows(
    machines: &[Machine],
    prefix: Option<&str>,
    complete: bool,
) -> Result<(String, String), String> {
    // What: the machines this listing shows and how many the prefix left out.
    // Why:  every printed row and the count come from these.
    let (shown, left_out): (Vec<&Machine>, usize) = match prefix {
        Some(word) => {
            if word.is_empty() {
                return Err(String::from(
                    "the prefix is empty, and an empty prefix shows every round's machines: name the two letters and the hyphen your machines begin with, as yd-",
                ));
            }
            // What: the machines whose unprefixed name begins the prefix.
            // Why:  a round reads only its own machines from a shared listing.
            let mut matching: Vec<&Machine> = Vec::new();
            for machine in machines {
                // What: this machine's display name, without the mvm prefix.
                // Why:  round prefixes stand after the tool's own prefix.
                let display_name: &str = machine
                    .full_name
                    .strip_prefix(VM_PREFIX)
                    .unwrap_or(machine.full_name.as_str());
                if display_name.starts_with(word) {
                    matching.push(machine);
                }
            }
            let omitted: usize = machines.len() - matching.len();
            (matching, omitted)
        }
        None => {
            let mut every: Vec<&Machine> = Vec::with_capacity(machines.len());
            for machine in machines {
                every.push(machine);
            }
            (every, 0)
        }
    };
    if shown.is_empty() {
        if !complete {
            return Ok((String::new(), String::new()));
        }
        let line: &str = if prefix.is_none() {
            "no VMs found\n"
        } else {
            "no VM begins this round's prefix\n"
        };
        return Ok((String::new(), String::from(line)));
    }
    // What: the widest machine name plus one space.
    // Why:  today's name column is at least this wide when the terminal has room.
    let mut natural_width: usize = 0;
    for machine in shown.iter() {
        // What: this row's name length plus the separating space.
        // Why:  the column fits every printed name.
        let length: usize = utf16_length(
            machine
                .full_name
                .strip_prefix(VM_PREFIX)
                .unwrap_or(machine.full_name.as_str()),
        ) + 1;
        if length > natural_width {
            natural_width = length;
        }
    }
    // What: the width the terminal leaves for this listing.
    // Why:  a narrow terminal uses a one-space name column.
    let terminal_width: usize = terminal_columns();
    let name_col_width: usize = if terminal_width >= (natural_width + OTHER_COLUMNS_WIDTH) {
        if natural_width > NAME_COL_WIDTH {
            natural_width
        } else {
            NAME_COL_WIDTH
        }
    } else {
        1
    };
    // What: the standard output lines accumulated for every row.
    // Why:  the caller prints them all at once.
    let mut stdout: String = String::new();
    for machine in shown {
        // What: this machine's prefixed display name without the mvm prefix.
        // Why:  its cell and size clauses use the unprefixed name.
        let display_name: &str = machine
            .full_name
            .strip_prefix(VM_PREFIX)
            .unwrap_or(machine.full_name.as_str());
        // What: the name cell, padded in a wide terminal and one space wide in a narrow one.
        // Why:  the name stays the row's first column.
        let name_cell: String = if name_col_width == 1 {
            format!("{display_name} ")
        } else {
            pad_name(display_name, name_col_width)
        };
        // What: the size clauses joined by a comma and space.
        // Why:  today's row prints each positive size and nothing for an absent one.
        let mut size_parts: Vec<String> = Vec::new();
        if let Some(vcpus) = machine.vcpus {
            size_parts.push(format!("{} vCPUs", vcpus));
        }
        if let Some(memory_gib) = machine.memory_gib {
            size_parts.push(format!("{} GiB", memory_gib));
        }
        let size: String = size_parts.join(", ");
        // What: the size clause with parentheses, empty when there is no size.
        // Why:  today's row omits the clause when Beam gave neither number.
        let size_clause: String = if size.is_empty() {
            String::new()
        } else {
            format!("  ({size})")
        };
        stdout.push_str(format!("{name_cell}{}{size_clause}\n", machine.status).as_str());
    }
    // What: the side line counting machines the prefix hid, empty when none were hidden.
    // Why:  a round reads the count without any other round's name.
    let stderr: String = if left_out > 0 {
        format!(
            "other rounds' machines are not shown: their names do not begin this round's prefix ({left_out} left out)\n"
        )
    } else {
        String::new()
    };
    return Ok((stdout, stderr));
}

/// Build today's refusal answer for a message.
/// What:
///     `fn refusal(message: String) -> SizesAnswer` answers exit status one
///     with `mvm: ` and the message on standard error and nothing on standard output.
///     Its sibling is the answered listing with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
fn refusal(message: String) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

//endregion Display

//region Answering

/// Answer a `list` or `ls` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer`
///     reads the optional prefix,
///     hands over before starting Beam when today's program reads provider records or a verbose failure,
///     runs one listing and prints today's rows or failure.
///     Its sibling is today's `printListing` with `beamList`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamList(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    // What: the optional prefix clap validated.
    // Why:  a listing with it names only one round's machines.
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if reads_provider_records() {
        return SizesAnswer::HandOver;
    }
    // What: the executable and leading words of Beam, or a hand-over for a malformed command variable.
    // Why:  today's program prints the precise configuration refusal.
    let Some((executable, leading)) = beam_command() else {
        return SizesAnswer::HandOver;
    };
    // What: the command words one listing starts with.
    // Why:  the runner takes both parts together.
    let listing: BeamListing = BeamListing {
        executable,
        leading,
    };
    // What: Beam's answer, or a hand-over when it could not start.
    // Why:  no Beam call is repeated by today's program after a hand-over.
    let Some(answer) = run_beam(&listing) else {
        return SizesAnswer::HandOver;
    };
    // What: the readable machines or the listing failure.
    // Why:  failures use today's words and an incomplete listing shows its readable rows first.
    let outcome: Result<Vec<Machine>, ListFailure> = machines_from_list_answer(&answer);
    match outcome {
        Ok(machines) => {
            return match show_rows(machines.as_slice(), prefix.as_deref(), true) {
                Ok((stdout, stderr)) => SizesAnswer::Answered {
                    stdout,
                    stderr,
                    status: 0,
                },
                Err(message) => refusal(message),
            };
        }
        Err(ListFailure::Failed(message)) => return refusal(message),
        Err(ListFailure::Incomplete {
            machines,
            summary,
        }) => {
            // What: the rows and side lines the incomplete listing prints before its failure.
            // Why:  today's program shows readable rows before it exits one.
            let (stdout, rows_stderr) =
                match show_rows(machines.as_slice(), prefix.as_deref(), false) {
                    Ok(printed) => printed,
                    Err(message) => return refusal(message),
                };
            // What: today's failure line after any rows side line.
            // Why:  the listing ends nonzero with the safe summary.
            let stderr: String = format!("{rows_stderr}mvm: {summary}\n");
            return SizesAnswer::Answered {
                stdout,
                stderr,
                status: 1,
            };
        }
    }
}

//endregion Answering
