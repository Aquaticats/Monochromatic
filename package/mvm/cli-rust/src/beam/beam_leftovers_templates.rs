//! What:
//!     Reads Beam's template listing into records and stored-image facts,
//!     keeping today's digest,
//!     age and expiry words.
//! Why:
//!     Each template record prints one leftovers line whose digest and age match today's program,
//!     and an unreadable answer keeps today's failure sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/{stored-image-store,stored-image-names}.ts and stored-cloud-images/stored-image-lifetime.ts
//! ```

/// Import JavaScript's own text rules.
/// What:
///     `trim_javascript` trims as `String.prototype.trim` does
///     and `parse_javascript_number` reads `Number(text)` as JavaScript does.
///     Their siblings are `str::trim` and `str::parse`,
/// which differ on Unicode text.
/// Why:
///     Template timestamps must match today's program exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim(); Number(text);
/// ```
use monochromatic_javascript_text::{
    parse_javascript_number,
    trim_javascript,
};

/// Import the JSON value type that parses Beam's template answer.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling a typed struct deriving `Deserialize` refuses every unknown shape.
/// Why:
///     Today's template reader checks each row and field by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the Beam answer reader and its failure wording.
/// What:
///     `beam_json` parses a Beam answer with today's failures.
///     Its sibling is the shared runner that starts Beam.
/// Why:
///     A failed or non-JSON template listing keeps today's exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseBeamJson } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::beam_json;

/// Import one Beam call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's exit status,
/// streams and deadline flag.
///     Its sibling is the parsed template list built from it.
/// Why:
///     The template reader words failures from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the RFC 3339 moment parser.
/// What:
///     `parse_moment` parses RFC 3339 text to milliseconds,
/// or nothing when it is no timestamp.
///     Its sibling is the numeric timestamp reader beside it.
/// Why:
///     A template record's `created_at` text is read as `Date.parse` reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ms = Date.parse(text);
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// Prefix of every mvm dev-tools template name,
/// copied from `BEAM_DEVTOOLS_TEMPLATE_PREFIX` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:30`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_DEVTOOLS_TEMPLATE_PREFIX = 'mvm-dt-';
/// ```
const BEAM_DEVTOOLS_TEMPLATE_PREFIX: &str = "mvm-dt-";

/// How long a dev-tools template may be used before it expires,
/// copied from `STORED_IMAGE_LIFETIME_MS` in `package/mvm/cli/src/backend/stored-cloud-images/stored-image-lifetime.ts:29`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STORED_IMAGE_LIFETIME_MS = 86_400_000;
/// ```
const STORED_IMAGE_LIFETIME_MS: f64 = 86_400_000.0;

/// Milliseconds in one minute,
/// copied from `MS_PER_MINUTE` in `@monochromatic-dev/const-core`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MS_PER_MINUTE = 60_000;
/// ```
const MILLISECONDS_PER_MINUTE: f64 = 60_000.0;

/// Minutes in one hour,
/// copied from `MINUTES_PER_HOUR` in `@monochromatic-dev/const-core`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINUTES_PER_HOUR = 60;
/// ```
const MINUTES_PER_HOUR: f64 = 60.0;

/// Hours in one day,
/// copied from `HOURS_PER_DAY` in `@monochromatic-dev/const-core`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOURS_PER_DAY = 24;
/// ```
const HOURS_PER_DAY: f64 = 24.0;

/// Milliseconds in one second,
/// the factor of a numeric timestamp below the millisecond threshold,
/// copied from `MILLISECONDS_PER_SECOND` in `package/mvm/cli/src/backend/beam/stored-image-store.ts:75`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_SECOND = 1_000;
/// ```
const MILLISECONDS_PER_SECOND: f64 = 1_000.0;

/// Smallest numeric timestamp read as milliseconds rather than seconds,
/// copied from `MILLISECONDS_THRESHOLD` in `package/mvm/cli/src/backend/beam/stored-image-store.ts:81`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_THRESHOLD = 1_000_000_000_000;
/// ```
const MILLISECONDS_THRESHOLD: f64 = 1_000_000_000_000.0;

/// Base of the packed made-at time in a template name,
/// copied from `TIME_RADIX` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:43`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIME_RADIX = 36;
/// ```
const TIME_RADIX: f64 = 36.0;

/// Characters the packed made-at time fills in a template name,
/// copied from `TEMPLATE_TIME_DIGITS` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:49`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPLATE_TIME_DIGITS = 8;
/// ```
const TEMPLATE_TIME_DIGITS: usize = 8;

/// Characters the digest fills in a template name,
/// copied from `TEMPLATE_DIGEST_DIGITS` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPLATE_DIGEST_DIGITS = 8;
/// ```
const TEMPLATE_DIGEST_DIGITS: usize = 8;

/// Longest recipe digest a template description may carry,
/// copied from `MAX_DIGEST_CHARS` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:67`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_DIGEST_CHARS = 64;
/// ```
const MAX_DIGEST_CHARS: usize = 64;

/// Wording every template description mvm writes before the digest,
/// copied from `descriptionDigestOf` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:411`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marker = 'recipe digest ';
/// ```
const DESCRIPTION_DIGEST_MARKER: &str = "recipe digest ";

/// Field names a template listing may carry its creation time under,
/// copied from `recordCreatedAtMsOf` in `package/mvm/cli/src/backend/beam/stored-image-store.ts:223`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keys = ['created_at', 'createdAt', 'created', 'created_at_ms', 'created_at_unix_ms'];
/// ```
const TEMPLATE_CREATED_AT_FIELDS: [&str; 5] = [
    "created_at",
    "createdAt",
    "created",
    "created_at_ms",
    "created_at_unix_ms",
];

/// One template record Beam's listing answered.
/// What:
///     `TemplateRecord` holds the name,
/// the description text and the creation time in milliseconds,
///     or nothing when no field carried a readable time (today's `NaN`).
///     Its sibling is the TypeScript `BeamTemplateRecord`.
/// Why:
///     Each record prints one leftovers line or one stored image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TemplateRecord = { name: string; description: string; createdAtMs: number };
/// ```
pub(super) struct TemplateRecord {
    /// Name Beam lists.
    pub(super) name: String,
    /// Description text Beam lists,
    /// empty when none.
    description: String,
    /// Creation time in milliseconds since 1970,
    /// or nothing when unread.
    created_at_ms: Option<f64>,
}

/// One template record as the stored-image lifetime rules read it.
/// What:
///     `StoredImage` holds the template's name,
///     whether it carries mvm's dev-tools prefix,
///     its made-at time in milliseconds and its recipe digest.
///     Its sibling is the TypeScript `StoredCloudImage`.
/// Why:
///     The line prints the digest and age,
/// and expiry depends on the prefix and made-at time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredImage = { name: string; madeByMvm: boolean; madeAtMs: number; digest: string };
/// ```
pub(super) struct StoredImage {
    /// Template name.
    pub(super) name: String,
    /// Whether the name carries mvm's dev-tools prefix.
    pub(super) made_by_mvm: bool,
    /// Made-at time in milliseconds,
    /// or nothing when unread.
    made_at_ms: Option<f64>,
    /// Full recipe digest,
    /// empty when neither description nor name carried one.
    pub(super) digest: String,
}

/// Read a numeric timestamp field as milliseconds since 1970.
/// What:
///     `fn timestamp_ms_of(value: &Value) -> Option<f64>` reads a finite JSON number or numeric text,
///     scaling a magnitude below `MILLISECONDS_THRESHOLD` from seconds to milliseconds,
///     and parses other text as an RFC 3339 moment.
///     Its sibling is today's `createdAtMsOf`.
/// Why:
///     Beam and its stand-ins have carried both seconds and milliseconds,
/// numeric and textual.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createdAtMsOf(value) { if (typeof value === 'number') return isFinite(value) ? (Math.abs(value) < THRESHOLD ? value * 1000 : value) : NaN; if (typeof value === 'string') { const text = value.trim(); if (text === '') return NaN; const n = Number(text); if (isFinite(n)) return Math.abs(n) < THRESHOLD ? n * 1000 : n; return Date.parse(text); } return NaN; }
/// ```
fn timestamp_ms_of(value: &Value) -> Option<f64> {
    // What: the numeric value when the field is a finite JSON number.
    // Why:  a number is already a timestamp, scaled by its magnitude.
    if let Some(number) = value.as_f64() {
        if !number.is_finite() {
            return None;
        }
        return Some(if number.abs() < MILLISECONDS_THRESHOLD {
            number * MILLISECONDS_PER_SECOND
        } else {
            number
        });
    }
    // What: the field text when the field is a JSON string.
    // Why:  text is trimmed, read as a number or parsed as a date.
    let text: &str = value.as_str()?;
    // What: the text with JavaScript whitespace trimmed from both ends.
    // Why:  today's reader trims before it tests emptiness.
    let trimmed: &str = trim_javascript(text);
    if trimmed.is_empty() {
        return None;
    }
    // What: the text read as a JavaScript number.
    // Why:  numeric text may carry milliseconds or seconds.
    let numeric: f64 = parse_javascript_number(trimmed);
    if numeric.is_finite() {
        return Some(if numeric.abs() < MILLISECONDS_THRESHOLD {
            numeric * MILLISECONDS_PER_SECOND
        } else {
            numeric
        });
    }
    // What: the text parsed as an RFC 3339 moment, or nothing when it is no date.
    // Why:  today's fallback is `Date.parse`.
    let millis: i64 = parse_moment(trimmed)?;
    return Some(millis as f64);
}

/// Read the creation time a template record carries under any field Beam uses.
/// What:
///     `fn record_created_at_ms(object: &Map<String, Value>) -> Option<f64>` answers the first
///     field of `TEMPLATE_CREATED_AT_FIELDS` whose value reads as a finite timestamp.
///     Its sibling is today's `recordCreatedAtMsOf`.
/// Why:
///     A template record's age is read from whichever creation field it carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordCreatedAtMsOf(record) { for (const key of keys) { if (!(key in record)) continue; const ms = createdAtMsOf(record[key]); if (isFinite(ms)) return ms; } return NaN; }
/// ```
fn record_created_at_ms(object: &serde_json::Map<String, Value>) -> Option<f64> {
    for key in TEMPLATE_CREATED_AT_FIELDS {
        // What: the field's value, or nothing when the record lacks the field.
        // Why:  an absent field falls through to the next name.
        let Some(value) = object.get(key) else {
            continue;
        };
        // What: the field read as milliseconds, when it reads as a finite time.
        // Why:  today's reader takes the first field that yields a real time.
        if let Some(millis) = timestamp_ms_of(value) {
            return Some(millis);
        }
    }
    return None;
}

/// Read every template record a `beam vm template list` answer holds.
/// What:
///     `pub(super) fn template_records(answer: &ProgramAnswer) -> Result<Vec<TemplateRecord>, String>`
///     parses the JSON list and answers one record per row,
///     or today's failure sentence when the answer or any row is not readable.
///     Its sibling is today's `listBeamTemplateRecords`.
/// Why:
///     Unlike the machine listing,
/// one unreadable template row fails the whole leftovers call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function templateRecords(answer) { const parsed = parseBeamJson({ answer, what: 'vm template list' }); if (!Array.isArray(parsed)) throw new Error('the beam command for vm template list answered no list'); return parsed.map((row) => { if (!isRecord(row) || typeof row.name !== 'string') throw new Error('the beam command for vm template list answered a record with no name'); return { name: row.name, description: typeof row.description === 'string' ? row.description : '', createdAtMs: recordCreatedAtMsOf(row) }; }); }
/// ```
pub(super) fn template_records(answer: &ProgramAnswer) -> Result<Vec<TemplateRecord>, String> {
    // What: the parsed answer value, or today's failure sentence.
    // Why:  every later check reads the JSON tree.
    let parsed: Value = beam_json(answer, "vm template list")?;
    // What: the array of template rows, or today's not-a-list failure.
    // Why:  only a JSON list is a template listing.
    let rows = match parsed.as_array() {
        Some(found) => found,
        None => {
            return Err(String::from(
                "the beam command for vm template list answered no list",
            ));
        }
    };
    // What: records read from the rows.
    // Why:  each row prints one leftovers line at most.
    let mut records: Vec<TemplateRecord> = Vec::with_capacity(rows.len());
    for row in rows {
        // What: the row's object fields, or today's malformed-row failure.
        // Why:  a row that is not an object carries no readable name.
        let Some(object) = row.as_object() else {
            return Err(String::from(
                "the beam command for vm template list answered a record with no name",
            ));
        };
        // What: the row's name text, or today's malformed-row failure.
        // Why:  every template must carry a text name.
        let Some(name) = object.get("name").and_then(Value::as_str) else {
            return Err(String::from(
                "the beam command for vm template list answered a record with no name",
            ));
        };
        // What: the description text, empty when the field is absent or not text.
        // Why:  today's reader keeps an empty description for any other shape.
        let description: &str = object
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("");
        records.push(TemplateRecord {
            name: name.to_owned(),
            description: description.to_owned(),
            created_at_ms: record_created_at_ms(object),
        });
    }
    return Ok(records);
}

/// Whether every character of a text lies between two bounds inclusive.
/// What:
///     `fn all_between(text: &str, low: char, high: char) -> bool` answers false for empty text
///     and true when each character compares within the bounds.
///     Its sibling is today's `allBetween`.
/// Why:
///     A dev-tools template name carries a base-36 time and a hexadecimal digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allBetween({ high, low, text }) { if (text === '') return false; for (const c of text) if (c < low || c > high) return false; return true; }
/// ```
fn all_between(
    text: &str,
    low: char,
    high: char,
) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if character < low || character > high {
            return false;
        }
    }
    return true;
}

/// Read a base-36 number as JavaScript's `Number.parseInt(text, 36)` does.
/// What:
///     `fn parse_base_36(text: &str) -> Option<f64>` reads the leading base-36 digits
///     and stops at the first other character,
/// answering nothing when it read none.
///     Its sibling is today's `Number.parseInt(timeText, TIME_RADIX)`.
/// Why:
///     A malformed template name falls back to the listing's creation time instead of failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = Number.parseInt(timeText, 36);
/// ```
fn parse_base_36(text: &str) -> Option<f64> {
    // What: the value accumulated from the leading base-36 digits.
    // Why:  the time is packed in base 36 in the template name.
    let mut value: f64 = 0.0;
    // What: how many digits have been read.
    // Why:  no digit at all means `NaN`.
    let mut digits: usize = 0;
    for character in text.chars() {
        // What: this character's digit value, or nothing when it ends the number.
        // Why:  JavaScript's integer parsing stops at the first non-digit.
        let digit: u32 = match character {
            '0'..='9' => character as u32 - '0' as u32,
            'a'..='z' => character as u32 - 'a' as u32 + 10,
            'A'..='Z' => character as u32 - 'A' as u32 + 10,
            _ => break,
        };
        value = value * TIME_RADIX + f64::from(digit);
        digits += 1;
    }
    if digits == 0 {
        return None;
    }
    return Some(value);
}

/// Read the made-at time and leading digest out of one dev-tools template name.
/// What:
///     `fn name_parts_of(name: &str) -> Option<(f64, String)>` answers the packed made-at time
///     in milliseconds and the leading digest when the name carries `mvm-dt-`,
/// an eight-digit base-36 time,
/// a hyphen and eight hexadecimal digest characters,
///     and nothing otherwise.
///     Its sibling is today's `namePartsOf`.
/// Why:
///     The name carries the exact made-at time,
/// and its digest is the fallback when the description has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namePartsOf(name) { if (!name.startsWith(PREFIX)) return NO_NAME_PARTS; const rest = name.slice(PREFIX.length); if (rest.length !== 17) return NO_NAME_PARTS; const timeText = rest.slice(0, 8); if (rest[8] !== '-') return NO_NAME_PARTS; const digest = rest.slice(9); if (!allBetween('0','z',timeText) || !allBetween('0','f',digest)) return NO_NAME_PARTS; const madeAtMs = Number.parseInt(timeText, 36); if (!Number.isSafeInteger(madeAtMs)) return NO_NAME_PARTS; return { digest, madeAtMs }; }
/// ```
fn name_parts_of(name: &str) -> Option<(f64, String)> {
    // What: the part of the name after mvm's dev-tools prefix.
    // Why:  the time and digest sit there.
    let rest: &str = name.strip_prefix(BEAM_DEVTOOLS_TEMPLATE_PREFIX)?;
    // What: the rest's characters in order.
    // Why:  today's slices count UTF-16 units and the allowed characters are all ASCII.
    let characters: Vec<char> = rest.chars().collect();
    if characters.len() != ((2 * TEMPLATE_DIGEST_DIGITS) + 1) {
        return None;
    }
    // What: the packed time text before the separator.
    // Why:  the time is read in base 36 from it.
    let time_text: String = characters[..TEMPLATE_TIME_DIGITS].iter().collect();
    // What: the separator character between time and digest.
    // Why:  a name whose separator is not a hyphen is malformed.
    let separator: char = characters[TEMPLATE_TIME_DIGITS];
    if separator != '-' {
        return None;
    }
    // What: the leading digest characters after the separator.
    // Why:  they are the digest fallback when the description carries none.
    let digest: String = characters[TEMPLATE_TIME_DIGITS + 1..].iter().collect();
    if !all_between(time_text.as_str(), '0', 'z') || !all_between(digest.as_str(), '0', 'f') {
        return None;
    }
    // What: the decoded made-at time in milliseconds.
    // Why:  a name whose time is not a number is malformed.
    let made_at_ms: f64 = parse_base_36(time_text.as_str())?;
    return Some((made_at_ms, digest));
}

/// Read the full recipe digest a template description carries.
/// What:
///     `fn description_digest_of(description: &str) -> String` finds the marker `recipe digest `
///     case-insensitively and collects the hexadecimal characters after it,
///     answering the digest when its length is between eight and sixty-four characters.
///     Its sibling is today's `descriptionDigestOf`.
/// Why:
///     The sealed template name keeps only eight digest characters while the description keeps the whole digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function descriptionDigestOf(description) { const at = description.toLowerCase().indexOf('recipe digest '); if (at === -1) return ''; let digest = ''; for (const c of description.slice(at + 14).toLowerCase()) { if (c < '0' || (c > '9' && c < 'a') || c > 'f') break; digest += c; } return digest.length < 8 || digest.length > 64 ? '' : digest; }
/// ```
fn description_digest_of(description: &str) -> String {
    // What: the description in lower case, where the marker is searched.
    // Why:  today's program finds the marker case-insensitively.
    let lower: String = description.to_lowercase();
    // What: where the marker starts in the lower-cased description.
    // Why:  the digest follows it.
    let Some(at) = lower.find(DESCRIPTION_DIGEST_MARKER) else {
        return String::new();
    };
    // What: the text after the marker.
    // Why:  the leading hexadecimal characters of it are the digest.
    let rest: &str = &lower[at + DESCRIPTION_DIGEST_MARKER.len()..];
    // What: the hexadecimal characters collected so far.
    // Why:  the first non-hexadecimal character ends the digest.
    let mut digest: String = String::new();
    for character in rest.chars() {
        if character.is_ascii_digit() || ('a'..='f').contains(&character) {
            digest.push(character);
        } else {
            break;
        }
    }
    let length: usize = digest.chars().count();
    if !(TEMPLATE_DIGEST_DIGITS..=MAX_DIGEST_CHARS).contains(&length) {
        return String::new();
    }
    return digest;
}

/// Turn one listed template into the stored-image facts the line and lifetime rules read.
/// What:
///     `pub(super) fn stored_image_of(record: &TemplateRecord) -> StoredImage` marks a dev-tools name as mvm's,
///     reads its digest from the description or the name and its made-at time from the name or record.
///     Its sibling is today's `storedImageOfBeamTemplateRecord`.
/// Why:
///     A template without mvm's prefix is never aged out or called a stored dev-tools image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedImageOfBeamTemplateRecord(record) { const madeByMvm = isBeamDevToolsTemplateName(record.name); const parts = madeByMvm ? namePartsOf(record.name) : NO_NAME_PARTS; const describedDigest = descriptionDigestOf(record.description); const digest = describedDigest !== '' ? describedDigest : (parts === NO_NAME_PARTS ? '' : parts.digest); const madeAtMs = parts === NO_NAME_PARTS ? record.createdAtMs : parts.madeAtMs; return { name: record.name, madeByMvm, madeAtMs, digest }; }
/// ```
pub(super) fn stored_image_of(record: &TemplateRecord) -> StoredImage {
    // What: whether the template name carries mvm's dev-tools prefix.
    // Why:  only mvm's own dev-tools templates are aged and expired.
    let made_by_mvm: bool = record.name.starts_with(BEAM_DEVTOOLS_TEMPLATE_PREFIX);
    // What: the time and leading digest the name carries, when it is well-formed.
    // Why:  the description's digest and the name's time take precedence over the record's.
    let parts: Option<(f64, String)> = if made_by_mvm {
        name_parts_of(record.name.as_str())
    } else {
        None
    };
    // What: the digest the description carries, empty when none.
    // Why:  it is the full digest the line prints when present.
    let described: String = description_digest_of(record.description.as_str());
    // What: the full digest from the description or the name.
    // Why:  the line prints an empty digest when neither carried one.
    let digest: String = if described.is_empty() {
        match &parts {
            Some((_, from_name)) => from_name.clone(),
            None => String::new(),
        }
    } else {
        described
    };
    // What: the made-at time in milliseconds, or nothing when unread.
    // Why:  a well-formed name's packed time is exact, else the record's creation time is used.
    let made_at_ms: Option<f64> = match parts {
        Some((from_name, _)) => Some(from_name),
        None => record.created_at_ms,
    };
    return StoredImage {
        name: record.name.clone(),
        made_by_mvm,
        made_at_ms,
        digest,
    };
}

/// Whether one stored image is a day old or older at the listing moment.
/// What:
///     `pub(super) fn is_expired(image: &StoredImage, now_ms: f64) -> bool` answers true when the image is mvm's,
/// its made-at time is known and at least `STORED_IMAGE_LIFETIME_MS` has passed.
///     Its sibling is today's `isStoredCloudImageExpired`.
/// Why:
///     An expired dev-tools template's line says the next create or update removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isStoredCloudImageExpired({ image, nowMs }) { if (!image.madeByMvm) return false; if (!Number.isFinite(image.madeAtMs)) return false; return nowMs - image.madeAtMs >= STORED_IMAGE_LIFETIME_MS; }
/// ```
pub(super) fn is_expired(
    image: &StoredImage,
    now_ms: f64,
) -> bool {
    if !image.made_by_mvm {
        return false;
    }
    // What: the made-at time, or nothing when the listing carried none.
    // Why:  an unread time is never expired.
    let Some(made_at_ms) = image.made_at_ms else {
        return false;
    };
    return now_ms - made_at_ms >= STORED_IMAGE_LIFETIME_MS;
}

/// Say how old one stored image is in today's words.
/// What:
///     `pub(super) fn stored_image_age_words(image: &StoredImage, now_ms: f64) -> String` answers "of unknown age",
/// "less than a minute old",
/// or whole minutes,
/// hours or days old.
///     Its sibling is today's `storedImageAgeWords`.
/// Why:
///     Each template line prints this age beside its digest or description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedImageAgeWords({ image, nowMs }) { if (!Number.isFinite(image.madeAtMs)) return 'of unknown age'; const elapsed = Math.max(0, nowMs - image.madeAtMs); const minutes = Math.floor(elapsed / 60_000); if (minutes < 1) return 'less than a minute old'; if (minutes < 60) return `${minutes} minute${minutes === 1 ? '' : 's'} old`; const hours = Math.floor(minutes / 60); if (hours < 24) return `${hours} hour${hours === 1 ? '' : 's'} old`; const days = Math.floor(hours / 24); return `${days} day${days === 1 ? '' : 's'} old`; }
/// ```
pub(super) fn stored_image_age_words(
    image: &StoredImage,
    now_ms: f64,
) -> String {
    // What: the made-at time, or nothing when unread.
    // Why:  an unread time prints "of unknown age".
    let Some(made_at_ms) = image.made_at_ms else {
        return String::from("of unknown age");
    };
    // What: whole elapsed milliseconds, never negative for a timestamp ahead of this clock.
    // Why:  today's words measure from a zero floor.
    let elapsed: f64 = (now_ms - made_at_ms).max(0.0);
    // What: whole minutes elapsed.
    // Why:  the words step from minutes to hours to days.
    let minutes: f64 = (elapsed / MILLISECONDS_PER_MINUTE).floor();
    if minutes < 1.0 {
        return String::from("less than a minute old");
    }
    if minutes < MINUTES_PER_HOUR {
        return format!(
            "{} minute{} old",
            minutes as i64,
            if minutes == 1.0 { "" } else { "s" }
        );
    }
    // What: whole hours elapsed.
    // Why:  an age under a day prints hours.
    let hours: f64 = (minutes / MINUTES_PER_HOUR).floor();
    if hours < HOURS_PER_DAY {
        return format!(
            "{} hour{} old",
            hours as i64,
            if hours == 1.0 { "" } else { "s" }
        );
    }
    // What: whole days elapsed.
    // Why:  an age of a day or more prints days.
    let days: f64 = (hours / HOURS_PER_DAY).floor();
    return format!(
        "{} day{} old",
        days as i64,
        if days == 1.0 { "" } else { "s" }
    );
}

/// Tests of the sentence a timed-out template listing prints.
#[cfg(test)]
#[path = "beam_leftovers_templates_tests.rs"]
mod beam_leftovers_templates_tests;
