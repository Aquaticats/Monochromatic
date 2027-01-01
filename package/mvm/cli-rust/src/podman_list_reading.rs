//! What:
//!     Reads Podman's listing answer into displayed machines,
//!     keeping today's failure wording and excerpt.
//! Why:
//!     The listing prints today's rows from JSON and quotes a failed command's beginning and end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/podman/lifecycle.ts: podmanList, vmInfoOfRow
//! // package/mvm/cli/src/backend/podman/runner.ts: podmanOutputExcerpt
//! // package/mvm/cli/src/backend/command-output-excerpt.ts: excerptOfCommandOutput
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends,
///     including U+FEFF and excluding U+0085.
///     Its sibling `str::trim` follows Unicode White_Space and differs at those two code points.
/// Why:
///     Today's listing trims the answer and failure words the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = answer.stdout.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON value type read from Podman's answer.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every unknown shape with its own error.
/// Why:
///     Today's parser checks each row by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import one Podman command answer.
/// What:
///     `PodmanAnswer` holds the exit status and both streams of one Podman run.
///     Its sibling is the parsed machine list this module builds.
/// Why:
///     The reader words failures from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PodmanAnswer } from './podman/runner.ts';
/// ```
use crate::podman_list_command::PodmanAnswer;

/// Import one displayed machine.
/// What:
///     `Machine` holds the full name,
/// state and optional sizes the shared row printer reads.
///     Its sibling is today's `VmInfo`,
/// which Podman fills with name and state only.
/// Why:
///     Podman rows print through the same prefix and column logic as every listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VmInfo } from './list.ts';
/// ```
use crate::beam_list_reading::Machine;

/// Import Node's `JSON.parse` failure message builder.
/// What:
///     `javascript_json_parse_error` answers the exact message Node throws for text that is not JSON.
///     Its sibling `serde_json::from_str` parses the valid text into a value.
/// Why:
///     An answer that is not JSON prints today's Node failure words without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text) throws SyntaxError with this message.
/// ```
use crate::javascript_json_parse_error::javascript_json_parse_error;

/// Characters quoted from each end of a long command output,
/// copied from `QUOTED_END_CHARACTERS` in `package/mvm/cli/src/backend/command-output-excerpt.ts:10`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTED_END_CHARACTERS = 1_000;
/// ```
const QUOTED_END_CHARACTERS: usize = 1_000;

/// Prefix mvm gives every container name it owns,
/// copied from `VM_PREFIX` in `package/mvm/cli/src/config.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
const VM_PREFIX: &str = "mvm-";

/// Quote a Podman answer's words as an error message does,
/// keeping both ends of a long output.
/// What:
///     `fn podman_output_excerpt(answer: &PodmanAnswer) -> String` joins standard error and standard output,
///     trims with JavaScript's trim and keeps the whole text or its first and last thousand UTF-16 units.
///     Its sibling is today's `podmanOutputExcerpt` and `excerptOfCommandOutput`.
/// Why:
///     A failure quotes the output's beginning and end and never megabytes of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const podmanOutputExcerpt = (answer) => excerptOfCommandOutput(`${answer.stderr}${answer.stdout}`.trim());
/// ```
fn podman_output_excerpt(answer: &PodmanAnswer) -> String {
    // What: the answer's two streams joined in today's order and trimmed as JavaScript trims.
    // Why:  today's excerpt reads exactly these words.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let trimmed: String = trim_javascript(combined.as_str()).to_owned();
    // What: the trimmed text's UTF-16 code units.
    // Why:  JavaScript's length and slice count these units.
    let units: Vec<u16> = trimmed.encode_utf16().collect();
    if units.len() <= QUOTED_END_CHARACTERS * 2 {
        return trimmed;
    }
    // What: the quoted beginning and end as text.
    // Why:  the message shows these two ends.
    let beginning: String = String::from_utf16_lossy(&units[..QUOTED_END_CHARACTERS]);
    let end: String = String::from_utf16_lossy(&units[units.len() - QUOTED_END_CHARACTERS..]);
    // What: the bytes of the quoted ends together, and of the whole output.
    // Why:  today's marker names how many bytes were left out.
    let quoted_bytes: usize = beginning.len() + end.len();
    let total_bytes: usize = trimmed.len();
    return format!(
        "{beginning}\n[... {} of {total_bytes} bytes left out ...]\n{end}",
        total_bytes - quoted_bytes
    );
}

/// Read one Podman row into a displayed machine.
/// What:
///     `fn machine_of_row(row: &Value) -> Option<Machine>` takes the row's name from `Names[0]` or `Name`,
///     keeps only names with mvm's prefix and reads `State` as text or `unknown`.
///     Its sibling is today's `vmInfoOfRow`.
/// Why:
///     Only containers mvm made appear in the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineOfRow(row) { if (!isRecord(row)) return undefined; const names = row.Names; const single = row.Name; const fullName = Array.isArray(names) ? (typeof names[0] === 'string' ? names[0] : '') : (typeof single === 'string' ? single : ''); if (!fullName.startsWith('mvm-')) return undefined; const state = row.State; return { name: fullName.slice(4), state: typeof state === 'string' ? state : 'unknown' }; }
/// ```
fn machine_of_row(row: &Value) -> Option<Machine> {
    // What: the row's object fields, or nothing for any other JSON shape.
    // Why:  today's `isRecord` drops arrays and primitives.
    // Gotcha: `?` here is the Option operator: `None` leaves the function at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isRecord(row)) return undefined;
    // const object = row;
    // ```
    let object = row.as_object()?;
    // What: the full container name, read from `Names` when that field is an array and from `Name` otherwise.
    // Why:  Podman versions print one field or the other.
    let full_name: &str = match object.get("Names") {
        Some(Value::Array(names)) => names.first().and_then(Value::as_str).unwrap_or_default(),
        _ => object
            .get("Name")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    };
    if !full_name.starts_with(VM_PREFIX) {
        return None;
    }
    // What: the state text, or `unknown` when the field is not text.
    // Why:  today's row printer always has a state word.
    let state: String = match object.get("State").and_then(Value::as_str) {
        Some(text) => text.to_owned(),
        None => String::from("unknown"),
    };
    // What: the machine the shared row printer displays, with no sizes.
    // Why:  Podman's listing prints names and states only.
    return Some(Machine {
        full_name: full_name.to_owned(),
        status: state,
        vcpus: None,
        memory_gib: None,
    });
}

/// Read Podman's listing answer into the machines it lists.
/// What:
///     `pub(crate) fn podman_list(answer: &PodmanAnswer) -> Result<Vec<Machine>, String>` builds today's failure sentence for a nonzero status,
///     returns no machines for empty or non-list JSON and keeps only mvm-prefixed rows.
///     Its sibling is today's `podmanList`.
/// Why:
///     The dispatcher prints either these rows or today's failure words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function podmanList(answer) { if (answer.status !== 0) throw new Error(`podman ps failed with status ${answer.status ?? 'none'}: ${podmanOutputExcerpt(answer)}`); const text = answer.stdout.trim(); if (text === '') return []; const parsed = JSON.parse(text); if (!Array.isArray(parsed)) return []; return parsed.map(machineOfRow).filter(Boolean); }
/// ```
pub(crate) fn podman_list(answer: &PodmanAnswer) -> Result<Vec<Machine>, String> {
    if answer.status != Some(0) {
        // What: the status word today's message prints, or `none` when no status exists.
        // Why:  a killed or timed-out command has no numeric status.
        let status: String = match answer.status {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
        return Err(format!(
            "podman ps failed with status {status}: {}",
            podman_output_excerpt(answer)
        ));
    }
    // What: the trimmed answer text, cut the way JavaScript trims.
    // Why:  an empty answer lists no containers and any answer is parsed after this trim.
    let text: String = trim_javascript(answer.stdout.as_str()).to_owned();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let parsed: Value = match serde_json::from_str(text.as_str()) {
        Ok(value) => value,
        Err(_error) => {
            // What: Node's own `JSON.parse` failure sentence for this text.
            // Why:  today's program prints it when Podman's answer is not JSON.
            return match javascript_json_parse_error(text.as_str()) {
                Some(message) => Err(message),
                None => Err(String::from("JSON.parse rejected the podman answer")),
            };
        }
    };
    let Some(rows) = parsed.as_array() else {
        return Ok(Vec::new());
    };
    // What: the mvm-made machines found among the rows.
    // Why:  foreign containers never reach the listing.
    let mut machines: Vec<Machine> = Vec::new();
    for row in rows {
        if let Some(machine) = machine_of_row(row) {
            machines.push(machine);
        }
    }
    return Ok(machines);
}
