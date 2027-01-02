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
///     `ProgramAnswer` holds the exit status and both streams of one program run.
///     Its sibling is the parsed machine list this module builds.
/// Why:
///     The reader words failures from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PodmanAnswer } from './podman/runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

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
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the shared command-output excerpt builder.
/// What:
///     `excerpt_of_command_output` keeps a short text whole or quotes a long text's first and last thousand UTF-16 units.
///     Its sibling is today's `excerptOfCommandOutput`.
/// Why:
///     Podman failures and Beam failures quote command output by the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { excerptOfCommandOutput } from './command-output-excerpt.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::excerpt_of_command_output;

/// Prefix mvm gives every container name it owns,
/// copied from `VM_PREFIX` in `package/mvm/cli/src/config.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
pub(crate) const VM_PREFIX: &str = "mvm-";

/// Quote a Podman answer's words as an error message does,
/// keeping both ends of a long output.
/// What:
///     `fn podman_output_excerpt(answer: &ProgramAnswer) -> String` joins standard error and standard output,
///     trims with JavaScript's trim and passes the text to the shared excerpt builder.
///     Its sibling is today's `podmanOutputExcerpt`.
/// Why:
///     A failure quotes the output's beginning and end and never megabytes of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const podmanOutputExcerpt = (answer) => excerptOfCommandOutput(`${answer.stderr}${answer.stdout}`.trim());
/// ```
pub(crate) fn podman_output_excerpt(answer: &ProgramAnswer) -> String {
    // What: the answer's two streams joined in today's order and trimmed as JavaScript trims.
    // Why:  today's excerpt reads exactly these words.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let trimmed: &str = trim_javascript(combined.as_str());
    // What: the freshly built excerpt for this answer.
    // Why:  it is the text every Podman failure message quotes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return excerptOfCommandOutput(trimmed);
    // ```
    return excerpt_of_command_output(trimmed);
}

/// Read every full container name out of a `podman ps --format json` answer.
/// What:
///     `pub(crate) fn listed_container_names(stdout: &str) -> Result<Vec<String>, String>`
///     trims the answer as JavaScript trims it,
///     answers no names for empty or non-list JSON,
///     and collects every string of each row's `Names` array or its single `Name` text.
///     Its sibling is today's `listedContainerNames` in `package/mvm/cli/src/backend/podman/create.ts`.
/// Why:
///     The gone confirmation decides whether one full name still stands from these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedContainerNames(stdout: string): string[] { const text = stdout.trim(); if (text === '') return []; const parsed = JSON.parse(text); if (!Array.isArray(parsed)) return []; ... }
/// ```
pub(crate) fn listed_container_names(stdout: &str) -> Result<Vec<String>, String> {
    // What: the answer trimmed the way JavaScript trims.
    // Why:  today's reader trims before both its empty check and JSON parse.
    let text: String = trim_javascript(stdout).to_owned();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    // What: the parsed JSON value, or today's failure text when it is not JSON.
    // Why:  an unreadable answer cannot confirm any container gone.
    let parsed: Value = match serde_json::from_str(text.as_str()) {
        Ok(value) => value,
        Err(_error) => {
            let excerpt: String = excerpt_of_command_output(trim_javascript(stdout));
            let said: String = if excerpt.is_empty() {
                String::from("nothing")
            } else {
                excerpt
            };
            return Err(format!("podman ps printed no JSON: {said}"));
        }
    };
    // What: the rows, or no names when the answer is not a JSON array.
    // Why:  today's reader treats any other JSON shape as an empty listing.
    let Some(rows) = parsed.as_array() else {
        return Ok(Vec::new());
    };
    // What: every name collected from the rows so far.
    // Why:  the caller only searches for one exact full name.
    let mut names: Vec<String> = Vec::new();
    for row in rows {
        // What: one row's object fields, or nothing for any non-object row.
        // Why:  today's `isRecord` skips arrays and primitives.
        let Some(object) = row.as_object() else {
            continue;
        };
        // What: the row's `Names` field when it is an array.
        // Why:  an array field contributes each string element and stops there, as today's `continue` does.
        if let Some(Value::Array(collected)) = object.get("Names") {
            for entry in collected {
                if let Some(word) = entry.as_str() {
                    names.push(word.to_owned());
                }
            }
            continue;
        }
        // What: the row's single `Name` text, when present.
        // Why:  older Podman rows carry this field instead of `Names`.
        if let Some(word) = object.get("Name").and_then(Value::as_str) {
            names.push(word.to_owned());
        }
    }
    return Ok(names);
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
        region: None,
        terminates_at: None,
        vcpus: None,
        memory_gib: None,
        reason: None,
        provider: None,
        owner: None,
        identifier: None,
        template_name: None,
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
pub(crate) fn podman_list(answer: &ProgramAnswer) -> Result<Vec<Machine>, String> {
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
            // What: the answer's quoted words, or `nothing` when it printed none.
            // Why:  the message says what was printed without Node's version-specific JSON error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const excerpt = podmanOutputExcerpt(answer);
            // const said = excerpt === '' ? 'nothing' : excerpt;
            // return `podman ps printed no JSON: ${said}`;
            // ```
            let excerpt: String = podman_output_excerpt(answer);
            let said: String = if excerpt.is_empty() {
                String::from("nothing")
            } else {
                excerpt
            };
            return Err(format!("podman ps printed no JSON: {said}"));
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
