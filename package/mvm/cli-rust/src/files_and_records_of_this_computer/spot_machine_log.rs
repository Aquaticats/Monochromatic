//! What:
//!     Reads the spot-machine log files today's TypeScript program writes:
//!     their folder and override,
//!     their JSON line shape,
//!     and the lines that are skipped when torn or unknown.
//! Why:
//!     `spot-providers` and later commands answer from the same records without starting Node,
//!     and TypeScript stays the only writer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-report/spot-machine-log.ts
//! ```

/// Import the filesystem calls that read a log and build its folder path.
/// What:
///     `std::fs::read` reads a file's whole bytes and `std::path::PathBuf` owns a path.
///     Their siblings are `fs::read_to_string`,
/// which refuses bytes outside UTF-8,
/// and `&Path`,
/// which borrows.
/// Why:
///     Node's `readFile(path, 'utf8')` replaces invalid bytes and returns the empty string on any read failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The spot-machine log folder is found from the caller's environment and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import `serde_json::Value`,
/// the parsed JSON tree one line is read into.
/// What:
///     `Value` is one JSON value:
/// an object,
/// array,
/// string,
/// number,
/// boolean or null.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every unknown shape with its own error.
/// Why:
///     Today's `JSON.parse` gives an unknown value and then checks its fields;
///     `Value` lets this reader check the same fields and skip a line that lacks them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(line)
/// ```
use serde_json::Value;

/// Import the jiff timestamp type that parses and formats the log's moments.
/// What:
///     `jiff::Timestamp` is an instant with nanosecond precision and a UTC offset,
/// parsed from RFC 3339 text.
///     Its sibling `jiff::civil::DateTime` has no offset and so names no single instant.
/// Why:
///     Every log moment is an instant in ISO 8601 text,
/// and the naughty window prints one in `toISOString`'s shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(text) and new Date(ms).toISOString()
/// ```
use jiff::Timestamp;

/// Environment variable moving both log files to another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPOT_MACHINE_LOG_DIR_ENV = 'MVM_SPOT_MACHINE_LOG_DIR';
/// ```
const SPOT_MACHINE_LOG_DIR_ENV: &str = "MVM_SPOT_MACHINE_LOG_DIR";

/// Name of the current log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPOT_MACHINE_LOG_FILE_NAME = 'spot-machine-log.jsonl';
/// ```
pub(crate) const SPOT_MACHINE_LOG_FILE_NAME: &str = "spot-machine-log.jsonl";

/// Name of the older log file the current one is renamed to at its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPOT_MACHINE_LOG_OLDER_FILE_NAME = 'spot-machine-log.1.jsonl';
/// ```
const SPOT_MACHINE_LOG_OLDER_FILE_NAME: &str = "spot-machine-log.1.jsonl";

/// How recently a provider took a spot machine away for it to count as naughty.
/// What:
///     This is today's `SPOT_PROVIDER_NAUGHTY_WINDOW_MS`,
/// one hour in milliseconds.
///     Its siblings are the day's length in the summary and the window's end printed beside it.
/// Why:
///     A taken-away end inside this span makes its provider naughty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPOT_PROVIDER_NAUGHTY_WINDOW_MS = 3_600_000;
/// ```
pub(crate) const SPOT_PROVIDER_NAUGHTY_WINDOW_MS: i64 = 3_600_000;

/// The `jiff` pattern for JavaScript's `toISOString` shape:
/// UTC with exactly three fractional digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ISO_MILLIS_FORMAT = 'yyyy-MM-ddTHH:mm:ss.SSSZ';
/// ```
const ISO_MILLIS_FORMAT: &str = "%Y-%m-%dT%H:%M:%S.%3fZ";

/// One valid end line read from a spot-machine log.
/// What:
///     `SpotMachineEnd` holds the provider word,
///     the ended moment's original text and parsed milliseconds,
///     and whether the end was a taken-away one.
///     Its sibling is a line with no valid fields,
/// which this reader skips.
/// Why:
///     The summary needs the original text for its line and the parsed moment for its ages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpotMachineEnd = { provider: string; endedAt: string; endedAtMs: number; takenAway: boolean };
/// ```
pub(crate) struct SpotMachineEnd {
    /// The provider the line names.
    pub(crate) provider: String,
    /// The original `endedAt` text,
    /// printed as the writer wrote it.
    pub(crate) ended_at: String,
    /// The same moment in milliseconds since 1970,
    /// for ages and ordering.
    pub(crate) ended_at_ms: i64,
    /// Whether the line's `end` was `taken-away` rather than `kept`.
    pub(crate) taken_away: bool,
}

/// Answer the folder both log files live in.
/// What:
///     `fn spot_machine_log_dir() -> PathBuf` reads `MVM_SPOT_MACHINE_LOG_DIR` when it is non-empty,
///     else `~/.local/share/mvm`,
/// the folder `DATA_DIR` names in today's `config.ts`.
///     Its sibling is `read_ends_from`,
/// which takes a file path inside that folder.
/// Why:
///     A test and a throwaway home move both files with one variable,
/// as today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spotMachineLogDir(): string {
///   const override = process.env.MVM_SPOT_MACHINE_LOG_DIR;
///   return override === undefined || override === '' ? join(os.homedir(), '.local/share/mvm') : override;
/// }
/// ```
pub(crate) fn spot_machine_log_dir() -> PathBuf {
    return spot_machine_log_dir_for(&WhoAsked::of_this_process());
}

/// Answer the folder both log files live in for who asked.
/// What:
///     `spot_machine_log_dir_for` reads the override from who asked or joins the caller's home and `.local/share/mvm`.
///     Its sibling `spot_machine_log_dir` keeps the process value for commands not moved yet.
/// Why:
///     Two commands in one server read spot logs from their own override and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spotMachineLogDirFor(who) { ... }
/// ```
pub(crate) fn spot_machine_log_dir_for(who: &WhoAsked) -> PathBuf {
    // What: the override variable's bytes as the caller's environment gave them.
    // Why:  a folder path may hold bytes outside UTF-8, as Node's `process.env` string would not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const override = who.environment.get(MVM_SPOT_MACHINE_LOG_DIR_ENV);
    // ```
    let override_value = who.environment_variable(SPOT_MACHINE_LOG_DIR_ENV);
    if let Some(value) = override_value
        && !value.is_empty()
    {
        // What: `PathBuf::from(value)` owns the folder path the variable named.
        // Why:  the caller joins the log file names onto it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return override;
        // ```
        return PathBuf::from(value);
    }
    // What: the caller's home folder for the default.
    // Why:  the default log folder sits under the home directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = homedir();
    // ```
    let home: PathBuf = match who.home() {
        // The caller's home folder is the base of the default.
        Some(value) => value.to_path_buf(),
        // Without HOME, this reader starts at the caller's folder instead.
        None => PathBuf::from("."),
    };
    // What: `.join` adds one path segment to the owned home folder.
    // Why:  the default is `~/.local/share/mvm`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(home, '.local', 'share', 'mvm');
    // ```
    return home.join(".local").join("share").join("mvm");
}

/// Read the valid end lines of both log files,
/// the older one first.
/// What:
///     `fn ends_in_folder(dir: &Path) -> Vec<SpotMachineEnd>` reads the older file and then the current one,
///     in the order today's `spotProviderSummaries` joins them.
///     Its sibling `read_ends_from` reads one file alone.
/// Why:
///     A newer line in the current file wins a tie against the older file,
/// as it does today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsInFolder(dir: string): SpotMachineEnd[] {
///   return [...readEndsFrom(join(dir, OLDER)), ...readEndsFrom(join(dir, CURRENT))];
/// }
/// ```
pub(crate) fn ends_in_folder(dir: &Path) -> Vec<SpotMachineEnd> {
    // What: `Vec::new()` starts an empty list of valid end lines.
    // Why:  both files' lines are appended in reading order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ends: SpotMachineEnd[] = [];
    // ```
    let mut ends: Vec<SpotMachineEnd> = Vec::new();
    ends.extend(read_ends_from(
        dir.join(SPOT_MACHINE_LOG_OLDER_FILE_NAME).as_path(),
    ));
    ends.extend(read_ends_from(
        dir.join(SPOT_MACHINE_LOG_FILE_NAME).as_path(),
    ));
    return ends;
}

/// Read the valid end lines of one log file.
/// What:
///     `fn read_ends_from(path: &Path) -> Vec<SpotMachineEnd>` reads the file's bytes,
///     splits them on newlines,
///     skips empty lines and lines that are torn or not a known end line,
///     and answers the valid lines in file order.
///     Its sibling is `ends_in_folder`,
/// which reads both files.
/// Why:
///     An unreadable file reads as empty and a broken line is skipped without failing,
/// as today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readEndsFrom(path: string): Promise<SpotMachineEnd[]> {
///   let text = '';
///   try { text = await readFile(path, 'utf8'); } catch { text = ''; }
///   return text.split('\n').filter((line) => line !== '').flatMap((line) => parseLine(line) ?? []);
/// }
/// ```
pub(crate) fn read_ends_from(path: &Path) -> Vec<SpotMachineEnd> {
    // What: `fs::read` reads the file's whole bytes, or gives an error for a missing or unreadable file.
    // Why:  today's `readFile` turns any error into the empty text, and its UTF-8 decoder replaces invalid bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes: Buffer;
    // try { bytes = await readFile(path); } catch { return []; }
    // ```
    let bytes: Vec<u8> = match fs::read(path) {
        // `Ok(read)` holds the bytes the file answered.
        Ok(read) => read,
        // `Err(_)` is every OS read failure; today's reader returns no lines for each.
        Err(_) => return Vec::new(),
    };
    // What: `String::from_utf8_lossy` decodes the bytes and replaces invalid sequences with U+FFFD.
    // Why:  Node's `readFile(path, 'utf8')` does the same instead of failing the whole file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = bytes.toString('utf8');
    // ```
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    // What: `Vec::new()` starts the list of valid lines this file holds.
    // Why:  every valid line is kept in file order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ends: SpotMachineEnd[] = [];
    // ```
    let mut ends: Vec<SpotMachineEnd> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        // What: `if let Some(end)` runs only when this line parsed as a known end line.
        // Why:  a torn or unknown line contributes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = parseLine(line);
        // if (end !== undefined) ends.push(end);
        // ```
        if let Some(end) = parse_line(line) {
            ends.push(end);
        }
    }
    return ends;
}

/// Parse one log line as a known spot-machine end line.
/// What:
///     `fn parse_line(line: &str) -> Option<SpotMachineEnd>` parses JSON and checks today's fields:
///     a non-empty provider text,
///     two parseable moments,
///     `end` being `kept` or `taken-away`,
///     and a non-empty reason for `taken-away`.
///     Its sibling is `Value`,
/// which holds a valid JSON value of another shape.
/// Why:
///     Every torn or unknown line is skipped with no output,
/// as today's `readEndsFrom` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseLine(line: string): SpotMachineEnd | undefined { ... }
/// ```
fn parse_line(line: &str) -> Option<SpotMachineEnd> {
    // What: `serde_json::from_str` parses one JSON value, answering `Err` for torn text.
    // Why:  a torn line is skipped, just as today's `JSON.parse` catch does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value: unknown;
    // try { value = JSON.parse(line); } catch { return undefined; }
    // ```
    let value: Value = serde_json::from_str(line).ok()?;
    // What: `.as_object()` borrows the JSON object's fields, or gives nothing for a non-object.
    // Why:  today's `isRecord` rejects arrays, null and every non-object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value !== 'object' || value === null || Array.isArray(value)) return undefined;
    // ```
    let object = value.as_object()?;
    // What: `object.get("provider").and_then(Value::as_str)` requires the field to be text.
    // Why:  a missing, non-text or empty provider fails today's check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const provider = object.provider;
    // if (typeof provider !== 'string' || provider === '') return undefined;
    // ```
    let provider: &str = match object.get("provider").and_then(Value::as_str) {
        // `Some(text)` is the provider word when it is non-empty text.
        Some(text) if !text.is_empty() => text,
        // Anything else is not a known line.
        _ => return None,
    };
    // What: `readyAt` must be text that parses as a moment, though the summary never reads it again.
    // Why:  today's `isSpotMachineEndLine` rejects a line whose ready moment is not parseable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof object.readyAt !== 'string' || !Number.isFinite(Date.parse(object.readyAt))) return undefined;
    // ```
    let ready_at: &str = object.get("readyAt").and_then(Value::as_str)?;
    parse_moment(ready_at)?;
    // What: `endedAt` must be text and parse as milliseconds since 1970.
    // Why:  the summary ages every line from this instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endedAt = object.endedAt;
    // if (typeof endedAt !== 'string') return undefined;
    // const endedAtMs = Date.parse(endedAt);
    // if (!Number.isFinite(endedAtMs)) return undefined;
    // ```
    let ended_at: &str = object.get("endedAt").and_then(Value::as_str)?;
    let ended_at_ms: i64 = parse_moment(ended_at)?;
    // What: `end` must be the text `kept` or `taken-away`.
    // Why:  other words are unknown lines, as today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = object.end;
    // if (end !== 'kept' && end !== 'taken-away') return undefined;
    // ```
    let end: &str = object.get("end").and_then(Value::as_str)?;
    // What: a taken-away line additionally needs a non-empty text reason.
    // Why:  today's check rejects a taken-away line without one, and ignores a kept line's reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let takenAway = false;
    // if (end === 'taken-away') {
    //   if (typeof object.reason !== 'string' || object.reason === '') return undefined;
    //   takenAway = true;
    // }
    // ```
    let taken_away: bool = if end == "taken-away" {
        let reason: &str = object.get("reason").and_then(Value::as_str)?;
        if reason.is_empty() {
            return None;
        }
        true
    } else if end == "kept" {
        false
    } else {
        return None;
    };
    // What: `Some(SpotMachineEnd { ... })` constructs the present variant holding this line's fields.
    // Why:  the caller keeps each valid line in file order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { provider, endedAt, endedAtMs, takenAway };
    // ```
    return Some(SpotMachineEnd {
        provider: provider.to_owned(),
        ended_at: ended_at.to_owned(),
        ended_at_ms,
        taken_away,
    });
}

/// Read one moment from the log's text as milliseconds since 1970.
/// What:
///     `fn parse_moment(text: &str) -> Option<i64>` parses RFC 3339 text with `jiff` and answers milliseconds,
///     or nothing when the text is not a timestamp.
///     Its sibling `format_iso_millis` writes the same moments back as text.
/// Why:
///     A log moment that cannot be parsed makes its line unknown,
/// as today's `Date.parse` check does,
/// and the kept machine types and price lists read their times through this same parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMoment(text: string): number | undefined {
///   const ms = Date.parse(text);
///   return Number.isFinite(ms) ? ms : undefined;
/// }
/// ```
pub(crate) fn parse_moment(text: &str) -> Option<i64> {
    // What: `text.parse::<Timestamp>()` parses the RFC 3339 timestamp, answering `Ok` or `Err`.
    // Why:  the log's moments are RFC 3339 text, and an unparseable text makes the line unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = text.parseTimestamp();
    // ```
    let instant: Timestamp = text.parse::<Timestamp>().ok()?;
    // What: `.as_millisecond()` converts the instant to whole milliseconds since 1970.
    // Why:  ages and ordering compare milliseconds, as `Date.parse` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return instant.epochMilliseconds;
    // ```
    return Some(instant.as_millisecond());
}

/// Write one moment as UTC ISO 8601 text with milliseconds,
/// like JavaScript's `toISOString`.
/// What:
///     `fn format_iso_millis(millis: i64) -> String` builds a timestamp from milliseconds since 1970
///     and formats it with three fractional digits and `Z`.
///     Its sibling `parse_moment` reads that text back.
/// Why:
///     The naughty-window line prints its end in this exact shape,
/// as `new Date(...).toISOString()` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatIsoMillis(millis: number): string {
///   return new Date(millis).toISOString();
/// }
/// ```
pub(crate) fn format_iso_millis(millis: i64) -> String {
    // What: `Timestamp::from_millisecond` builds the instant for that count, or an error outside the calendar.
    // Why:  the count comes from a parsed log moment plus the window, so it is inside the calendar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const instant = new Date(millis);
    // ```
    let instant: Timestamp = match Timestamp::from_millisecond(millis) {
        // `Ok(value)` is the instant the count names.
        Ok(value) => value,
        // An out-of-calendar count cannot come from a valid log line; the epoch keeps the formatter total.
        Err(_) => Timestamp::UNIX_EPOCH,
    };
    // What: `.strftime(ISO_MILLIS_FORMAT)` lays the instant out by the pattern.
    // Why:  one pattern keeps the printed text in `toISOString`'s shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return instant.toISOString();
    // ```
    return instant.strftime(ISO_MILLIS_FORMAT).to_string();
}

/// Find the newest end one provider has in the lines read.
/// What:
///     `fn newest_end_of(ends: &[SpotMachineEnd], provider: &str) -> Option<&SpotMachineEnd>` keeps the line
///     whose provider is the asked one and whose ended moment is newest,
///     with a tie going to the later line.
///     Its sibling is the whole list of a provider's ends.
/// Why:
///     The verdict rests on the newest line,
/// and later lines are read from the current file after the older one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newestEndOf(ends: SpotMachineEnd[], provider: string): SpotMachineEnd | undefined {
///   return ends.filter((end) => end.provider === provider).reduce((best, end) =>
///     best === undefined || end.endedAtMs >= best.endedAtMs ? end : best, undefined);
/// }
/// ```
pub(crate) fn newest_end_of<'a>(
    ends: &'a [SpotMachineEnd],
    provider: &str,
) -> Option<&'a SpotMachineEnd> {
    // What: `None` starts as "no line seen yet".
    // Why:  the first matching line becomes the newest until a newer one arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let best: SpotMachineEnd | undefined;
    // ```
    let mut best: Option<&SpotMachineEnd> = None;
    for end in ends {
        if end.provider != provider {
            continue;
        }
        // What: `best.is_none()` checks the empty case before borrowing `best`.
        // Why:  a line at the same millisecond replaces the one before it, as today's `>=` does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (best === undefined || end.endedAtMs >= best.endedAtMs) best = end;
        // ```
        if let Some(found) = best
            && end.ended_at_ms < found.ended_at_ms
        {
            continue;
        }
        best = Some(end);
    }
    return best;
}
