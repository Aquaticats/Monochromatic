//! What:
//!     Reads Beam's stored template listing into rows and stored dev-tools template views.
//! Why:
//!     The create sweeps expired dev-tools templates and chooses the newest fresh one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/stored-image-store.ts, stored-image-names.ts and records.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` trims as `String.prototype.trim` trims.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     A template creation-time string is trimmed as JavaScript trims it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON value type read from Beam's template listing.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`.
/// Why:
///     Today's template reader checks each row by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import one Beam answer and its JSON parser.
/// What:
///     `ProgramAnswer` holds a call's status and streams,
///     and `beam_json` parses an answer with today's failure sentences.
///     Their sibling is the template row this module reads.
/// Why:
///     The template listing answer is parsed with the same sentences as today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseBeamJson } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::beam_json;
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the RFC 3339 moment reader.
/// What:
///     `parse_moment` reads one RFC 3339 moment as milliseconds since 1970.
///     Its sibling `format_iso_millis` writes one back as text.
/// Why:
///     Template records may carry creation times as RFC 3339 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(text).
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

/// One template row a Beam template listing carries.
/// What:
///     `TemplateRecord` holds its name,
///     description and creation moment in milliseconds.
///     Its sibling is the stored-image view the lifetime rules read.
/// Why:
///     The template choice reads these rows and sweeps expired dev-tools templates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamTemplateRecord = { name: string; description: string; createdAtMs: number };
/// ```
pub(crate) struct TemplateRecord {
    /// Name Beam lists the template under.
    pub(crate) name: String,
    /// Description Beam stores with the template,
    /// empty when none.
    pub(crate) description: String,
    /// Creation time in milliseconds,
    /// or NaN when none can be read.
    pub(crate) created_at_ms: f64,
}

/// One stored dev-tools template the lifetime rules judge.
/// What:
///     `StoredImage` holds the template's name,
///     whether its name marks it as mvm's,
///     its made-at moment in milliseconds and its recipe digest.
///     Its sibling is the template record it was read from.
/// Why:
///     Fresh templates are chosen newest first and expired ones are removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredCloudImage = { name: string; madeByMvm: boolean; madeAtMs: number; digest: string };
/// ```
pub(crate) struct StoredImage {
    /// Template name Beam holds.
    pub(crate) name: String,
    /// Whether the name carries mvm's dev-tools template prefix.
    pub(crate) made_by_mvm: bool,
    /// Made-at moment in milliseconds since 1970.
    pub(crate) made_at_ms: f64,
    /// Recipe digest the name and description carry,
    /// empty when none.
    pub(crate) digest: String,
}

/// Read one template listing answer into its rows.
/// What:
///     `pub(crate) fn parse_template_list` parses the JSON list,
///     refuses a non-list or a row without a text name in today's words,
///     and reads each creation time from any of Beam's field names.
///     Its sibling is today's `listBeamTemplateRecords` with `recordCreatedAtMsOf`.
/// Why:
///     The template choice uses these rows and their moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTemplateList(answer) { ... }
/// ```
pub(crate) fn parse_template_list(answer: &ProgramAnswer) -> Result<Vec<TemplateRecord>, String> {
    // What: the parsed answer value, or today's failure sentence for vm template list.
    // Why:  every row is read from this list.
    let parsed: Value = beam_json(answer, "vm template list")?;
    // What: the listing's array rows, or today's not-a-list refusal.
    // Why:  only a JSON list is a template listing.
    let Some(rows) = parsed.as_array() else {
        return Err(String::from(
            "the beam command for vm template list answered no list",
        ));
    };
    // What: the rows read so far.
    // Why:  the caller sweeps and chooses from them in listing order.
    let mut records: Vec<TemplateRecord> = Vec::with_capacity(rows.len());
    for row in rows {
        // What: the row's object fields, or today's missing-name refusal.
        // Why:  a row that is not an object carries no readable name.
        let Some(object) = row.as_object() else {
            return Err(String::from(
                "the beam command for vm template list answered a record with no name",
            ));
        };
        // What: the row's name text, or today's missing-name refusal.
        // Why:  every template row must name its template.
        let Some(name) = object.get("name").and_then(Value::as_str) else {
            return Err(String::from(
                "the beam command for vm template list answered a record with no name",
            ));
        };
        // What: the row's description text, empty when it carries none.
        // Why:  the description may carry the full recipe digest.
        let description: String = object
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        // What: the row's creation moment in milliseconds, NaN when none can be read.
        // Why:  the lifetime rules age a template by this moment.
        let created_at_ms: f64 = record_created_at_ms(object);
        records.push(TemplateRecord {
            name: name.to_owned(),
            description,
            created_at_ms,
        });
    }
    return Ok(records);
}

/// Read one template row's creation moment under any field name Beam uses.
/// What:
///     `fn record_created_at_ms` checks today's five field names in order and answers the first finite moment,
///     or NaN when none is readable.
///     Its sibling is today's `recordCreatedAtMsOf` with `createdAtMsOf`.
/// Why:
///     Templates from different Beam versions carry the time in different fields and formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordCreatedAtMsOf(record) { ... }
/// ```
fn record_created_at_ms(object: &serde_json::Map<String, Value>) -> f64 {
    for key in [
        "created_at",
        "createdAt",
        "created",
        "created_at_ms",
        "created_at_unix_ms",
    ] {
        let Some(value) = object.get(key) else {
            continue;
        };
        // What: the moment read from this field, or NaN when it holds none.
        // Why:  the first finite moment wins.
        let milliseconds: f64 = created_at_ms_of(value);
        if milliseconds.is_finite() {
            return milliseconds;
        }
    }
    return f64::NAN;
}

/// Read one creation-time field in milliseconds.
/// What:
///     `fn created_at_ms_of` reads a finite number,
///     a numeric string or an RFC 3339 moment,
///     and multiplies a value under a billion by one thousand as seconds.
///     Its sibling is today's `createdAtMsOf`.
/// Why:
///     The stand-in and real Beam page different spellings and units of the same moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createdAtMsOf(value) { ... }
/// ```
fn created_at_ms_of(value: &Value) -> f64 {
    if let Some(number) = value.as_f64() {
        if !number.is_finite() {
            return f64::NAN;
        }
        if number.abs() < 1_000_000_000_000.0 {
            return number * 1_000.0;
        }
        return number;
    }
    if let Some(text_value) = value.as_str() {
        let text: &str = trim_javascript(text_value);
        if text.is_empty() {
            return f64::NAN;
        }
        if let Ok(numeric) = text.parse::<f64>()
            && numeric.is_finite()
        {
            if numeric.abs() < 1_000_000_000_000.0 {
                return numeric * 1_000.0;
            }
            return numeric;
        }
        return match parse_moment(text) {
            Some(moment) => moment as f64,
            None => f64::NAN,
        };
    }
    return f64::NAN;
}

/// Turn one template row into the stored-image view the lifetime rules read.
/// What:
///     `fn stored_image_of_record` reads mvm's name and digest,
///     the description's full digest when one stands and the name's parts otherwise,
///     and the made-at time.
///     Its sibling is today's `storedImageOfBeamTemplateRecord`.
/// Why:
///     Only templates carrying mvm's dev-tools prefix are aged,
/// chosen or removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedImageOfBeamTemplateRecord(record) { ... }
/// ```
pub(crate) fn stored_image_of_record(record: &TemplateRecord) -> StoredImage {
    // What: whether the name carries mvm's dev-tools template prefix.
    // Why:  another template is never aged, chosen or removed.
    let made_by_mvm: bool = record.name.starts_with(BEAM_DEVTOOLS_TEMPLATE_PREFIX);
    // What: the time and leading digest the name carries, when it is well formed.
    // Why:  the name's time wins over the listing's own time.
    let name_parts: Option<(f64, String)> = if made_by_mvm {
        name_parts_of(record.name.as_str())
    } else {
        None
    };
    // What: the full digest the description carries, empty when none.
    // Why:  the description may carry the full digest.
    let described_digest: String = description_digest_of(record.description.as_str());
    // What: the digest this template carries.
    // Why:  the description's digest wins, then the name's leading digest.
    let digest: String = if !described_digest.is_empty() {
        described_digest
    } else {
        match name_parts.as_ref() {
            Some((_, name_digest)) => name_digest.clone(),
            None => String::new(),
        }
    };
    // What: the made-at moment in milliseconds.
    // Why:  a malformed name falls back to the listing's own creation time.
    let made_at_ms: f64 = match name_parts {
        Some((moment, _)) => moment,
        None => record.created_at_ms,
    };
    return StoredImage {
        name: record.name.clone(),
        made_by_mvm,
        made_at_ms,
        digest,
    };
}

/// Read the made-at time and leading digest out of one dev-tools template name.
/// What:
///     `fn name_parts_of` requires the eight-character base-36 time and eight-character hex digest
///     after mvm's prefix and answers the time in milliseconds and digest,
///     or nothing when the name is malformed.
///     Its sibling is today's `namePartsOf`.
/// Why:
///     A well-formed dev-tools template name carries its exact made-at time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namePartsOf(name) { ... }
/// ```
fn name_parts_of(name: &str) -> Option<(f64, String)> {
    let rest: &str = name.strip_prefix(BEAM_DEVTOOLS_TEMPLATE_PREFIX)?;
    if rest.len() != 17 || !rest.is_ascii() {
        return None;
    }
    let time_text: &str = &rest[0..8];
    let separator: &str = &rest[8..9];
    let digest: String = rest[9..].to_owned();
    if separator != "-" {
        return None;
    }
    for character in time_text.chars() {
        if !('0'..='z').contains(&character) {
            return None;
        }
    }
    for character in digest.chars() {
        if !('0'..='f').contains(&character) {
            return None;
        }
    }
    // What: the base-36 time decoded as a whole millisecond count.
    // Why:  a name that does not decode is malformed.
    let made_at_ms: i64 = i64::from_str_radix(time_text, 36).ok()?;
    return Some((made_at_ms as f64, digest));
}

/// Read the full recipe digest out of one template description.
/// What:
///     `fn description_digest_of` finds `recipe digest ` case-insensitively
///     and reads lower-case hexadecimal characters after it,
///     answering empty text unless the digest has today's length.
///     Its sibling is today's `descriptionDigestOf`.
/// Why:
///     A stored template's description carries the full digest the name truncates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function descriptionDigestOf(description) { ... }
/// ```
fn description_digest_of(description: &str) -> String {
    let marker: &str = "recipe digest ";
    let lowered: String = description.to_lowercase();
    let Some(at) = lowered.find(marker) else {
        return String::new();
    };
    // What: the digest characters read after the marker.
    // Why:  only lower-case hex digits belong to a digest.
    let mut digest: String = String::new();
    for character in lowered[at + marker.len()..].chars() {
        if !(character.is_ascii_digit() || ('a'..='f').contains(&character)) {
            break;
        }
        digest.push(character);
    }
    if digest.len() < 8 || digest.len() > 64 {
        return String::new();
    }
    return digest;
}
