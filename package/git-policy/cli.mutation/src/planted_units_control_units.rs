//! The environment variable that names the controls unit another unit runs beside a campaign.
//!
//! What:
//!  Writes and reads a JSON list of planted controls units,
//!  keeping only entries whose four texts are non-empty.
//! Why:
//!  A campaign unit reads which running controls unit holds the proof for its image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-units.ts
//! // plantedUnitsEnvironmentVariable, PlantedUnit, plantedUnitsText, plantedUnitFor
//! ```

/// Import the ordered JSON value and object types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsValue = null | boolean | number | string | JsValue[] | Record<string, JsValue>;
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the JSON parser shared with campaign records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_parse::parse_json;
/// Import the compact JavaScript-compatible JSON writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(entries);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import the write trait for the non-throwing refusal line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(message);
/// ```
use std::io::Write;

/// Environment variable naming the controls units another unit runs beside a campaign.
///
/// What:
///  A static borrowed variable name because the launcher writes it and the campaign reads it.
/// Why:
///  The value is a JSON list of `{ image, unit, log, invocation }` entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const plantedUnitsEnvironmentVariable = 'NATIVE_MUTATION_PLANTED_UNITS';
/// ```
pub const PLANTED_UNITS_ENVIRONMENT_VARIABLE: &str = "NATIVE_MUTATION_PLANTED_UNITS";

/// Re-export the controls unit record from the planted evidence decision module.
///
/// What:
///  `PlantedUnit` owns the image,
///  unit name,
///  log path and systemd invocation.
/// Why:
///  The parallel launcher and the campaign decision share one record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type PlantedUnit = { image: string; unit: string; log: string; invocation: string };
/// ```
pub use crate::planted_evidence_ensure::PlantedUnit;

/// Render one controls unit as an ordered JSON value in the TypeScript field order.
///
/// What:
///  Builds an object with `image`,
///  `unit`,
///  `log` and `invocation` in that order.
/// Why:
///  `plantedUnitsText` must produce the exact JSON order the launcher writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { image: entry.image, unit: entry.unit, log: entry.log, invocation: entry.invocation }
/// ```
fn value_of_unit(unit: &PlantedUnit) -> JsValue {
    // What: Create an empty ordered JSON object.
    // Why: The four fields are inserted in the captured order.
    let mut object: JsObject = JsObject::new();
    object.set("image".to_string(), JsValue::string(unit.image.as_str()));
    object.set("unit".to_string(), JsValue::string(unit.unit.as_str()));
    object.set("log".to_string(), JsValue::string(unit.log.as_str()));
    object.set(
        "invocation".to_string(),
        JsValue::string(unit.invocation.as_str()),
    );
    // What: Wrap the ordered object as a JSON value.
    // Why: The array builder accepts JSON values.
    return JsValue::object(object);
}

/// Write the value of the coordination variable for the units that started.
///
/// What:
///  Serializes each entry as compact JSON with JavaScript string escaping.
/// Why:
///  A later campaign reads back which unit holds the proof for each image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedUnitsText(entries): string
/// ```
pub fn planted_units_text(entries: &[PlantedUnit]) -> String {
    // What: Create the ordered array of entry values.
    // Why: The JSON text keeps input order.
    let mut items: Vec<JsValue> = Vec::new();
    for entry in entries.iter() {
        items.push(value_of_unit(entry));
    }
    // What: Render the array with the shared JavaScript-compatible writer.
    // Why: The environment value compares byte for byte with the captured text.
    return stringify_compact(&JsValue::array(items));
}

/// Read one parsed JSON value as a controls unit entry when all four texts are non-empty.
///
/// What:
///  Accepts only an object whose `image`,
///  `unit`,
///  `log` and `invocation` members are non-empty strings.
/// Why:
///  Junk entries are set aside rather than trusted as a running unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPlantedUnit(value: unknown): value is PlantedUnit
/// ```
fn planted_unit_of_value(value: &JsValue) -> Option<PlantedUnit> {
    // What: Match only JSON objects and borrow their ordered members.
    // Why: Arrays and primitives cannot carry the four named fields.
    let object: &JsObject = match value {
        JsValue::Object(found) => found,
        _other => return None,
    };
    // What: Read each required text field.
    // Why: A missing or non-string or empty field disqualifies the entry.
    let image: &str = match object.get("image") {
        Some(JsValue::String(text)) if !text.is_empty() => text.as_str(),
        _other => return None,
    };
    let unit: &str = match object.get("unit") {
        Some(JsValue::String(text)) if !text.is_empty() => text.as_str(),
        _other => return None,
    };
    let log: &str = match object.get("log") {
        Some(JsValue::String(text)) if !text.is_empty() => text.as_str(),
        _other => return None,
    };
    let invocation: &str = match object.get("invocation") {
        Some(JsValue::String(text)) if !text.is_empty() => text.as_str(),
        _other => return None,
    };
    // What: Build the owned entry from the four accepted texts.
    // Why: The caller keeps the entry after the parsed document is dropped.
    return Some(PlantedUnit {
        image: image.to_string(),
        unit: unit.to_string(),
        log: log.to_string(),
        invocation: invocation.to_string(),
    });
}

/// Find the controls unit of one image in the variable's text and write parse refusals to a sink.
///
/// What:
///  Parses the JSON without throwing,
///  filters entries to valid unit records,
///  and returns the first entry whose image matches.
/// Why:
///  Each campaign unit reads its own image's controls unit from the shared variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedUnitFor({ image, text }): readonly PlantedUnit[]
/// ```
pub fn planted_unit_for_into(
    image: &str,
    text: &str,
    stderr: &mut dyn Write,
) -> Vec<PlantedUnit> {
    // What: Empty text means the variable is unset and yields no entry.
    // Why: No refusal line is printed for an unset variable.
    if text.is_empty() {
        return Vec::new();
    }
    // What: Parse the variable text as JSON.
    // Why: Torn text becomes no entry and one non-throwing diagnostic line.
    let value: JsValue = match parse_json(text) {
        Ok(parsed) => parsed,
        Err(error) => {
            let line: String = format!(
                "{PLANTED_UNITS_ENVIRONMENT_VARIABLE} is not JSON, so no controls unit is used: {}: {error}",
                error.name()
            );
            let _written: std::io::Result<()> = writeln!(stderr, "{line}");
            return Vec::new();
        }
    };
    // What: Accept only a JSON list of entries.
    // Why: An object or primitive is not the value the launcher writes.
    let entries: &[JsValue] = match value.as_array() {
        Some(found) => found,
        None => return Vec::new(),
    };
    // What: Keep only valid entries and return the first matching image.
    // Why: The TypeScript filter and slice select exactly one entry or none.
    for entry in entries.iter() {
        if let Some(unit) = planted_unit_of_value(entry)
            && unit.image == image
        {
            return vec![unit];
        }
    }
    return Vec::new();
}

/// Find the controls unit of one image and write parse refusals to process standard error.
///
/// What:
///  Calls `planted_unit_for_into` with the locked standard error sink.
/// Why:
///  Production callers see the same refusal line the TypeScript reader printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedUnitFor({ image, text: process.env.NATIVE_MUTATION_PLANTED_UNITS ?? '' })
/// ```
pub fn planted_unit_for(
    image: &str,
    text: &str,
) -> Vec<PlantedUnit> {
    // What: Lock standard error for the duration of the read.
    // Why: The parse refusal line belongs on standard error.
    let stderr_handle: std::io::Stderr = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    return planted_unit_for_into(image, text, &mut stderr);
}
