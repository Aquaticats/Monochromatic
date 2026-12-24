//! Reading and identifying one planted-controls obligation from a manifest field.
//!
//! What:
//!  Validates every field and type,
//!  reads the memory and process bounds,
//!  and renders the canonical obligation identity.
//! Why:
//!  No field is coerced or dropped,
//!  and the same implementation serves proof and fixture diagnostics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-manifest.ts: obligationOf, obligationIdentity
//! ```

/// What:
/// `ControlsKey` identifies one set of planted controls the campaign ran;
/// its sibling a bare string would allow an unshaped key.
/// Why:
/// the parsed obligation carries its controls key in this type.
use crate::planted_evidence_record::ControlsKey;
/// What:
/// `ExecutionLimits` is the shared record of one container's CPU and memory limits;
/// its sibling two bare numbers would lose which limit is which.
/// Why:
/// the parsed obligation carries its limits in this record.
use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
/// What:
/// `JsNumber`,
/// `JsObject` and `JsValue` are the shared JSON number,
/// object and value types the manifest is read from;
/// their sibling `serde_json::Value` is not the type the shared record crate exposes.
/// Why:
/// the obligation reader walks the manifest's JavaScript-shaped JSON with these types.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsNumber,
    JsObject,
    JsValue,
};
/// What:
/// `stringify_compact` writes a JSON value the way JavaScript's `JSON.stringify` does with no spaces;
/// its sibling `serde_json::to_string` would order fields differently.
/// Why:
/// the obligation identity renders its field array through this writer.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// What:
/// `memory_bytes` parses one memory limit word into bytes the way the container options do;
/// its sibling a hand parser here would drift from the container's accepted spellings.
/// Why:
/// the obligation reader converts the manifest's memory word through the shared parser.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::memory_bytes;
/// What:
/// `Write` is the trait that lets a diagnostic writer take rendered refusal lines;
/// its sibling a plain `String` return would make every caller print itself.
/// Why:
/// the obligation renderer writes its refusal detail into the caller's stream.
use std::io::Write;

/// Name of the manifest field that holds an obligation.
///
/// What:
///  A static borrowed field name because the reader and writer share it.
/// Why:
///  A manifest without the field defers nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const obligationField = 'plantedControlsDeferred';
/// ```
pub const OBLIGATION_FIELD: &str = "plantedControlsDeferred";

/// Everything a campaign deferred under.
///
/// What:
///  `PlantedObligation` owns the image,
///  unit,
///  log path,
///  invocation,
///  limits,
///  controls key and harness identity.
/// Why:
///  A record and obligations compare every field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedObligation = {
///   image: string; unit: string; log: string; invocation: string;
///   limits: ExecutionLimits; controls: ControlsKey; harness: string
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantedObligation {
    /// Full image ID of the controls run.
    pub image: String,
    /// Controls unit name.
    pub unit: String,
    /// Log path of the controls unit.
    pub log: String,
    /// Systemd invocation the campaign deferred to.
    pub invocation: String,
    /// Memory and process bounds the campaign ran under.
    pub limits: ExecutionLimits,
    /// Digest and sorted names of the controls table.
    pub controls: ControlsKey,
    /// Identity of the runner and judge.
    pub harness: String,
}

/// Borrow the object map when the JSON value is an object.
///
/// What:
///  Mirrors the reference `isFields` check for non-null non-array objects.
/// Why:
///  Every manifest or obligation field is read only from an object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFields(value: unknown): value is Record<string, unknown>
/// ```
pub(crate) fn object_of(value: &JsValue) -> Option<&JsObject> {
    match value {
        JsValue::Object(object) => return Some(object),
        _other => return None,
    }
}

/// Read one required string field from an object.
///
/// What:
///  Returns the text when the named field is a JSON string.
/// Why:
///  Missing or non-string fields make the obligation incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value.image === 'string' ? value.image : undefined
/// ```
fn text_field<'a>(
    object: &'a JsObject,
    name: &str,
) -> Option<&'a str> {
    match object.get(name) {
        Some(JsValue::String(text)) => return Some(text.as_str()),
        _other => return None,
    }
}

/// Read a positive whole process bound from a JSON value.
///
/// What:
///  Accepts a JSON number whose value is an integer of at least one and fits `u64`.
/// Why:
///  Zero,
///  negative and fractional bounds cannot be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof pidsLimit === 'number' && Number.isInteger(pidsLimit) && pidsLimit >= 1
/// ```
fn pids_limit_of(value: &JsValue) -> Option<u64> {
    match value {
        JsValue::Number(JsNumber::Integer(number)) => {
            let nonnegative: u64 = u64::try_from(*number).ok()?;
            if nonnegative < 1 {
                return None;
            }
            return Some(nonnegative);
        }
        JsValue::Number(JsNumber::Float(number)) => {
            if !number.is_finite() || number.trunc() != *number || *number < 1.0 {
                return None;
            }
            if *number > (u64::MAX as f64) {
                return None;
            }
            return Some(*number as u64);
        }
        JsValue::Null
        | JsValue::Bool(_)
        | JsValue::String(_)
        | JsValue::Array(_)
        | JsValue::Object(_) => return None,
    }
}

/// Read the `controls` key of one obligation from its parsed field.
///
/// What:
///  Requires an object holding a text `sha256` and a list of text `names`.
/// Why:
///  A malformed key makes the obligation incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { sha256, names } = controls;
/// ```
fn controls_of(value: &JsValue) -> Option<ControlsKey> {
    let object: &JsObject = object_of(value)?;
    let sha256: &str = text_field(object, "sha256")?;
    let names_value: &JsValue = object.get("names")?;
    let entries: &[JsValue] = names_value.as_array()?;
    let mut names: Vec<String> = Vec::new();
    for entry in entries.iter() {
        let name: &str = entry.as_str()?;
        names.push(name.to_string());
    }
    return Some(ControlsKey {
        sha256: sha256.to_string(),
        names,
    });
}

/// Read an obligation from the manifest field and report a bad memory size to a sink.
///
/// What:
///  Validates every field and type before reporting a memory size failure.
/// Why:
///  No field is coerced or dropped,
///  and the same implementation serves production and captured fixture diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// obligationOf(value: unknown): readonly PlantedObligation[]
/// ```
pub fn obligation_of_into(
    value: &JsValue,
    stderr: &mut dyn Write,
) -> Option<PlantedObligation> {
    let object: &JsObject = object_of(value)?;
    let image: &str = text_field(object, "image")?;
    let unit: &str = text_field(object, "unit")?;
    let log: &str = text_field(object, "log")?;
    let invocation: &str = text_field(object, "invocation")?;
    let harness: &str = text_field(object, "harness")?;
    let limits_value: &JsValue = object.get("limits")?;
    let limits_object: &JsObject = object_of(limits_value)?;
    let controls_value: &JsValue = object.get("controls")?;
    let memory: &str = text_field(limits_object, "memory")?;
    let pids_value: &JsValue = limits_object.get("pidsLimit")?;
    let pids_limit: u64 = pids_limit_of(pids_value)?;
    let controls: ControlsKey = controls_of(controls_value)?;
    match memory_bytes(memory) {
        Ok(bytes) => {
            if bytes < 1 {
                let message: String = format!(
                    "The recorded memory limit {memory} is not a memory size: Error: a memory limit of 0 means unlimited"
                );
                let _written: std::io::Result<()> = writeln!(stderr, "{message}");
                return None;
            }
        }
        Err(error) => {
            let message: String = format!(
                "The recorded memory limit {memory} is not a memory size: CargoMutantsToolingError: {error}"
            );
            let _written: std::io::Result<()> = writeln!(stderr, "{message}");
            return None;
        }
    }
    return Some(PlantedObligation {
        image: image.to_string(),
        unit: unit.to_string(),
        log: log.to_string(),
        invocation: invocation.to_string(),
        limits: ExecutionLimits {
            memory: memory.to_string(),
            pids_limit,
        },
        controls,
        harness: harness.to_string(),
    });
}

/// Read an obligation from a parsed manifest field and write diagnostics to standard error.
///
/// What:
///  Calls `obligation_of_into` with the process standard error sink.
/// Why:
///  Production callers see the same line the TypeScript reader printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// obligationOf(manifest.plantedControlsDeferred)
/// ```
pub fn obligation_of(value: &JsValue) -> Option<PlantedObligation> {
    let stderr_handle: std::io::Stderr = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    return obligation_of_into(value, &mut stderr);
}

/// A text that is the same for two obligations exactly when every part is equal.
///
/// What:
///  Renders the obligation fields in the reference array order as compact JSON.
/// Why:
///  Field construction order cannot change whether two obligations are one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// obligationIdentity(obligation): string
/// ```
pub fn obligation_identity(obligation: &PlantedObligation) -> String {
    let pids_value: JsValue = match i64::try_from(obligation.limits.pids_limit) {
        Ok(value) => JsValue::number_from_integer(value),
        Err(_error) => JsValue::number_from_f64(obligation.limits.pids_limit as f64),
    };
    let items: Vec<JsValue> = vec![
        JsValue::string(obligation.image.as_str()),
        JsValue::string(obligation.unit.as_str()),
        JsValue::string(obligation.log.as_str()),
        JsValue::string(obligation.invocation.as_str()),
        JsValue::string(obligation.harness.as_str()),
        JsValue::string(obligation.limits.memory.as_str()),
        pids_value,
        JsValue::string(obligation.controls.sha256.as_str()),
        JsValue::strings(obligation.controls.names.as_slice()),
    ];
    return stringify_compact(&JsValue::array(items));
}
