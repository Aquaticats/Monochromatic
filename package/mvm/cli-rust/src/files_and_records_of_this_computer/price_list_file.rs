//! What:
//!     Reads a provider's dated price-list copy from disk:
//!     the file's shape,
//!     its read date and whether the copy is young enough to use.
//! Why:
//!     `sizes` prices its rows from the copy without starting Node,
//!     and other backends read their own price lists through the same module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/price-lists/dated-price-copy.ts
//! ```

/// Import the filesystem call that reads one dated copy and the path type.
/// What:
///     `std::fs::read` reads a file's whole bytes and `Path` borrows its path.
///     Their siblings are `fs::read_to_string`,
///which refuses bytes outside UTF-8,
/// and `PathBuf`,
///which owns a path.
/// Why:
///     Node's `readFile(path, 'utf8')` replaces invalid bytes before parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::{
    fs,
    path::Path,
};

/// Import `serde_json::Value`,
/// the parsed JSON tree of the dated copy.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which would refuse every unknown shape with its own error.
/// Why:
///     Today's reader checks each top-level field by hand and then asks the backend
///     whether the entries have a readable shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the shared RFC 3339 moment reader.
/// What:
///     `parse_moment` parses one timestamp text into milliseconds since 1970.
///     Its sibling `format_iso_millis` writes moments back as text.
/// Why:
///     The copy's `savedAt` text is compared with the current moment in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(text).
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// Longest a dated price copy stays fresh,
/// in milliseconds:
/// one day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRICE_LIST_MAX_AGE_MS = 86_400_000;
/// ```
pub(crate) const PRICE_LIST_MAX_AGE_MS: i64 = 86_400_000;

/// One dated price-list copy read from disk.
/// What:
///     `DatedPriceList` holds the calendar day it was read,
/// the moment it was saved when that text parses,
/// and its normalized entries in the backend's own shape.
///     Its sibling is a copy whose entries the backend refuses,
///which reads as no copy at all.
/// Why:
///     The listing names the read day and judges whether the copy is fresh from its saved moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DatedPriceListFile<Entries> = { version: 1; source: string; readOn: string; savedAt: string; entries: Entries };
/// ```
pub(crate) struct DatedPriceList<Entries> {
    /// Calendar day the price list was read,
    /// as `YYYY-MM-DD`.
    pub(crate) read_on: String,
    /// The `savedAt` moment in milliseconds,
    /// absent when the text is not a moment.
    pub(crate) saved_at_ms: Option<i64>,
    /// Normalized entries in the backend's own shape.
    pub(crate) entries: Entries,
}

/// Read one dated price-list copy from disk.
/// What:
///     `fn read_dated_price_list(path: &Path, entries_of: fn(&Value) -> Option<Entries>) -> Option<DatedPriceList<Entries>>`
///     reads and parses the file,
///     requires format version 1 with text source,
///`readOn` and `savedAt`,
///     and hands the entries to the backend's own reader.
///     Its sibling is the freshness check of the copy it answers.
/// Why:
///     Today's reader reads any other file as no copy,
/// and a copy whose entries are not whole as no copy too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readDatedCopyFile<Entries>({ isEntries, path }): Promise<{ file?: DatedPriceListFile<Entries> }> { ... }
/// ```
pub(crate) fn read_dated_price_list<Entries>(
    path: &Path,
    entries_of: fn(&Value) -> Option<Entries>,
) -> Option<DatedPriceList<Entries>> {
    // What: `fs::read` gives the file's bytes, or an error when it is absent or unreadable.
    // Why:  today's reader treats any read failure as no copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes;
    // try { bytes = await readFile(path); } catch { return undefined; }
    // ```
    let bytes: Vec<u8> = fs::read(path).ok()?;
    // What: `String::from_utf8_lossy` decodes the bytes and replaces invalid sequences.
    // Why:  Node's `readFile(path, 'utf8')` does the same before `JSON.parse`.
    //
    // In TS you'd write (pseudocode):
    // const text = bytes.toString('utf8');
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    // What: `serde_json::from_str` parses the text into a JSON value, or an error for torn text.
    // Why:  a file that is not JSON is no copy.
    //
    // In TS you'd write (pseudocode):
    // let parsed;
    // try { parsed = JSON.parse(text); } catch { return undefined; }
    let parsed: Value = serde_json::from_str(text.as_str()).ok()?;
    // What: `.as_object()` borrows the top-level fields, or gives nothing for any other shape.
    // Why:  the dated copy is one JSON object.
    //
    // In TS you'd write (pseudocode):
    // if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return undefined;
    let top = parsed.as_object()?;
    // What: `version` must be the whole number 1.
    // Why:  today's reader refuses a copy of another shape.
    //
    // In TS you'd write (pseudocode):
    // if (parsed.version !== 1) return undefined;
    if top.get("version").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    // What: `source`, `readOn` and `savedAt` must all be text.
    // Why:  the copy names where it came from, the day it was read and when it was saved.
    //
    // In TS you'd write (pseudocode):
    // if (typeof parsed.source !== 'string' || typeof parsed.readOn !== 'string' || typeof parsed.savedAt !== 'string') return undefined;
    top.get("source").and_then(Value::as_str)?;
    let read_on: &str = top.get("readOn").and_then(Value::as_str)?;
    let saved_at: &str = top.get("savedAt").and_then(Value::as_str)?;
    // What: `entries_of(entries)?` reads the saved entries, or gives nothing when their shape is not whole.
    // Why:  each backend knows its own price entries.
    //
    // In TS you'd write (pseudocode):
    // const entriesValue = parsed.entries; if (!isEntries(entriesValue)) return undefined;
    let entries_value: &Value = top.get("entries")?;
    let entries: Entries = entries_of(entries_value)?;
    return Some(DatedPriceList {
        read_on: read_on.to_owned(),
        saved_at_ms: parse_moment(saved_at),
        entries,
    });
}

/// Whether a dated price copy is fresh enough to use at one moment.
/// What:
///     `fn dated_price_list_is_fresh(saved_at_ms: Option<i64>, now_ms: i64) -> bool` answers true when the copy
///     was saved at or before `now_ms` and no more than a day earlier,
///     and false for an unreadable saved time or one in the future.
///     Its sibling is the reading that answered the saved time.
/// Why:
///     Today's program refreshes an older copy,
/// which this program cannot do without the provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFreshDatedCopy({ now, savedAt }) {
///   const savedAtMs = Date.parse(savedAt);
///   if (!Number.isFinite(savedAtMs)) return false;
///   const age = now.getTime() - savedAtMs;
///   return age >= 0 && age <= PRICE_LIST_MAX_AGE_MS;
/// }
/// ```
pub(crate) fn dated_price_list_is_fresh(
    saved_at_ms: Option<i64>,
    now_ms: i64,
) -> bool {
    let Some(saved_moment_ms) = saved_at_ms else {
        return false;
    };
    // What: `now_ms - saved_moment_ms` is the copy's age, negative for a moment in the future.
    // Why:  only ages from zero up to a day count as fresh.
    //
    // In TS you'd write (pseudocode):
    // const age = now.getTime() - savedAtMs;
    let age_ms: i64 = now_ms.saturating_sub(saved_moment_ms);
    return (0..=PRICE_LIST_MAX_AGE_MS).contains(&age_ms);
}
