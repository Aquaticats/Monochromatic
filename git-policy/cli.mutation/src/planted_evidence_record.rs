//! The planted-controls record shape,
//! its definition digest and the controls key.
//!
//! What:
//!  Builds the record written once every planted control was noticed,
//!  hashes control definitions in sorted name order and names the sorted key.
//! Why:
//!  A later campaign accepts a record only for the same controls and image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-record.ts: constants, digest, key, passed record
//! ```

/// Import the shared SHA-256 lowercase hexadecimal encoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex')
/// ```
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import the collated string order the TypeScript `localeCompare` comparator uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left.localeCompare(right)
/// ```
use git_policy_cli_container_tests::sidecar_locks_collation::compare_collated;
/// Import the insertion-ordered JSON object and value types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsObject = Map<string, unknown>;
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the compact JavaScript-compatible JSON writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import the ordering type used by the stable name sort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ordering = -1 | 0 | 1
/// ```
use std::cmp::Ordering;

/// Name of the record inside a campaign's evidence directory.
///
/// What:
///  A static borrowed file name because the reader and writer share it unchanged.
/// Why:
///  The proof lookup addresses this exact file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const plantedControlsRecordName = 'planted-controls-passed.json';
/// ```
pub const PLANTED_CONTROLS_RECORD_NAME: &str = "planted-controls-passed.json";

/// One guard removal paired with the test that must notice it.
///
/// What:
///  `PlantedControl` owns the control name,
///  source file,
///  replaced text,
///  replacement text and required failing test.
/// Why:
///  The digest covers every field and a record lists every control name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControl = { name: string; file: string; from: string; to: string; failing: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantedControl {
    /// Name of the planted control.
    pub name: String,
    /// Path of the file the control edits.
    pub file: String,
    /// Text the control replaces in the source.
    pub from: String,
    /// Replacement text the control plants.
    pub to: String,
    /// Test name that must fail without the guard.
    pub failing: String,
}

/// What a record must say to prove a set of controls.
///
/// What:
///  `ControlsKey` holds the controls digest and their sorted names.
/// Why:
///  A status file keeps both so a later settlement matches the deferred control table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlsKey = { sha256: string; names: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlsKey {
    /// Hexadecimal digest of the sorted control definitions.
    pub sha256: String,
    /// Sorted control names.
    pub names: Vec<String>,
}

/// Sort controls by name in the captured locale order.
///
/// What:
///  Returns borrowed controls in stable sorted order.
/// Why:
///  Both the digest and the control key sort names the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controls.toSorted((left, right) => left.name.localeCompare(right.name))
/// ```
fn controls_sorted_by_name(controls: &[PlantedControl]) -> Vec<&PlantedControl> {
    let mut sorted: Vec<&PlantedControl> = Vec::new();
    for control in controls.iter() {
        sorted.push(control);
    }
    sorted.sort_by(
        |left: &&PlantedControl, right: &&PlantedControl| -> Ordering {
            return compare_collated(left.name.as_str(), right.name.as_str());
        },
    );
    return sorted;
}

/// Digest that identifies every full control definition in any table order.
///
/// What:
///  Serializes sorted `[name, file, from, to, failing]` arrays as compact JSON and hashes their bytes.
/// Why:
///  Editing any control field or adding or removing a control changes the digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedControlsDigest(controls): string
/// ```
pub fn planted_controls_digest(controls: &[PlantedControl]) -> String {
    let sorted: Vec<&PlantedControl> = controls_sorted_by_name(controls);
    let mut entries: Vec<JsValue> = Vec::new();
    for control in sorted.iter() {
        let fields: Vec<String> = vec![
            control.name.clone(),
            control.file.clone(),
            control.from.clone(),
            control.to.clone(),
            control.failing.clone(),
        ];
        entries.push(JsValue::strings(fields.as_slice()));
    }
    let text: String = stringify_compact(&JsValue::array(entries));
    return sha256_hex(text.as_bytes());
}

/// Build the digest and sorted names of one control table.
///
/// What:
///  Returns a `ControlsKey` naming the table and its sorted control names.
/// Why:
///  Records and obligations compare against this key rather than the asking process's table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controlsKeyOf(controls): ControlsKey
/// ```
pub fn controls_key_of(controls: &[PlantedControl]) -> ControlsKey {
    let mut names: Vec<String> = Vec::new();
    for control in controls.iter() {
        names.push(control.name.clone());
    }
    names.sort_by(|left: &String, right: &String| -> Ordering {
        return compare_collated(left.as_str(), right.as_str());
    });
    return ControlsKey {
        sha256: planted_controls_digest(controls),
        names,
    };
}

/// Build the record written once every planted control was noticed.
///
/// What:
///  Returns the record object with fields in the reference insertion order.
/// Why:
///  The written JSON bytes compare with the captured passed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedControlsPassedRecord({ image, limits, controls, harness })
/// ```
pub fn planted_controls_passed_record(
    image: &str,
    limits: &[String],
    controls: &[PlantedControl],
    harness: &str,
) -> JsValue {
    let mut names: Vec<String> = Vec::new();
    for control in controls.iter() {
        names.push(control.name.clone());
    }
    let mut record: JsObject = JsObject::new();
    record.set("plantedControls".to_string(), JsValue::Bool(true));
    record.set("image".to_string(), JsValue::string(image));
    record.set("limits".to_string(), JsValue::strings(limits));
    record.set("controls".to_string(), JsValue::strings(names.as_slice()));
    record.set(
        "controlsSha256".to_string(),
        JsValue::string(planted_controls_digest(controls).as_str()),
    );
    record.set("harnessId".to_string(), JsValue::string(harness));
    return JsValue::object(record);
}

/// Read the controls digest and names from a parsed key value.
///
/// What:
///  Accepts only an object holding a text `sha256` and a list of text `names`.
/// Why:
///  Proof fixtures pass keys through JSON and malformed keys must not be guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { sha256, names } = controls;
/// ```
pub fn controls_key_from_value(value: &JsValue) -> Option<ControlsKey> {
    let sha256: &str = match value.get("sha256") {
        Some(JsValue::String(text)) => text.as_str(),
        _other => return None,
    };
    let names_value: &JsValue = value.get("names")?;
    let entries: &[JsValue] = names_value.as_array()?;
    let mut names: Vec<String> = Vec::new();
    for entry in entries.iter() {
        let text: &str = entry.as_str()?;
        names.push(text.to_string());
    }
    return Some(ControlsKey {
        sha256: sha256.to_string(),
        names,
    });
}
