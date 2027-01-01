//! What:
//!     Reads Beam's machine list answer into owned machines,
//!     keeping today's failure wording and incomplete-listing classification.
//! Why:
//!     The listing prints readable owned rows and uses today's sentences when a row or whole answer cannot be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/records.ts: parseBeamJson, machineOfRecord, beamVmInfoOf and machinesFromListAnswer
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends,
///     including U+FEFF and excluding U+0085.
///     Its sibling `str::trim` follows Unicode White_Space and differs at those two code points.
/// Why:
///     Today's failure sentences quote the command's words after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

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

/// Import one Beam command answer.
/// What:
///     `ProgramAnswer` holds the exit status,
/// streams and deadline flag of one program run.
///     Its sibling is the parsed machine list this module builds.
/// Why:
///     The reader words failures from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './beam-command-runner.ts';
/// ```
use crate::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the masking of provider identifiers and addresses.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens and bounds long output.
///     Its sibling is the parser that quotes its result in failure sentences.
/// Why:
///     No identifier or address may reach today's error line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './beam-command-runner.ts';
/// ```
use crate::beam_text_masking::mask_beam_text;

/// Prefix mvm gives every machine name it owns,
/// copied from `VM_PREFIX` in `package/mvm/cli/src/config.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
pub(crate) const VM_PREFIX: &str = "mvm-";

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
pub(crate) struct Machine {
    /// Full name before the mvm prefix is removed.
    pub(crate) full_name: String,
    /// State the backend reports,
    /// lower-cased.
    pub(crate) status: String,
    /// Region the machine stands in,
    /// or nothing when the backend lists none.
    pub(crate) region: Option<String>,
    /// RFC 3339 moment the backend says it will remove the machine,
    /// or nothing when it sets none.
    pub(crate) terminates_at: Option<String>,
    /// Virtual CPUs the machine has,
    /// or nothing when the backend states none.
    pub(crate) vcpus: Option<f64>,
    /// Memory in gibibytes,
    /// or nothing when the backend states none.
    pub(crate) memory_gib: Option<f64>,
    /// Why Beam says the machine is in its state,
    /// read from `stop_reason`,
    /// `crash_reason` or `error`,
    /// or nothing when none is text.
    pub(crate) reason: Option<String>,
    /// Saved template the machine booted from,
    /// read from the record or its spec,
    /// or nothing when the record names none.
    pub(crate) template_name: Option<String>,
    /// Provider holding the machine,
    /// printed after the state when known.
    pub(crate) provider: Option<String>,
    /// Who made the machine,
    /// printed when the backend records it.
    pub(crate) owner: Option<String>,
    /// Provider identifier printed only when another row shares the name.
    pub(crate) identifier: Option<String>,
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
pub(crate) enum ListFailure {
    /// The listing could not be read at all.
    Failed {
        /// Today's error sentence for the whole failed listing.
        message: String,
    },
    /// Some readable machines exist beside unreadable rows.
    Incomplete {
        /// Readable owned machines to display.
        machines: Vec<Machine>,
        /// Safe summary with no names or provider text.
        summary: String,
    },
}

/// Build the error sentence for a failed Beam command answer.
/// What:
///     `pub(crate) fn beam_json(answer: &ProgramAnswer, what: &str) -> Result<Value, String>` checks the deadline,
/// nonzero status and JSON parse in today's order
///     and returns the parsed JSON or the first failure sentence naming `what`.
///     Its sibling is today's `parseBeamJson`.
/// Why:
///     The failure wording and masking must match today's program exactly,
///     for both the machine listing and the template listing destroy asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBeamJson({ answer, what }) { ... }
/// ```
pub(crate) fn beam_json(
    answer: &ProgramAnswer,
    what: &str,
) -> Result<Value, String> {
    // What: the command's own words masked before any message quotes them.
    // Why:  no identifier or address may reach an error line.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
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
            "the beam command for {what} did not finish before its deadline{deadline_clause}"
        ));
    }
    if let Some(status) = answer.status
        && status != 0
    {
        return Err(format!(
            "the beam command for {what} exited {status}{said_clause}"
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
                "the beam command for {what} printed no JSON{no_json_clause}"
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
                region: None,
                terminates_at: None,
                vcpus: None,
                memory_gib: None,
                reason: None,
                template_name: None,
                provider: None,
                owner: None,
                identifier: None,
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
    // What: the saved template name from the record or its spec, empty when neither names one.
    // Why:  today's remove-template refuses while a listed machine names the template.
    let named_template: &str = match object.get("template").and_then(Value::as_str) {
        Some(text) => text,
        None => spec
            .get("template")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    };
    let template_name: Option<String> = if named_template.is_empty() {
        None
    } else {
        Some(named_template.to_owned())
    };
    // What: the first non-empty reason text among the three fields today's reader checks.
    // Why:  a gone machine's sentence quotes this text masked.
    let mut reason: Option<String> = None;
    for key in ["stop_reason", "crash_reason", "error"] {
        if let Some(candidate) = object.get(key).and_then(Value::as_str)
            && !trim_javascript(candidate).is_empty()
        {
            reason = Some(candidate.to_owned());
            break;
        }
    }
    return Machine {
        full_name: name.to_owned(),
        status,
        region: None,
        terminates_at: None,
        vcpus,
        memory_gib,
        reason,
        template_name,
        provider: None,
        owner: None,
        identifier: None,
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
pub(crate) fn machines_from_list_answer(
    answer: &ProgramAnswer
) -> Result<Vec<Machine>, ListFailure> {
    // What: the parsed answer value, or today's failure sentence.
    // Why:  every later check reads the parsed JSON tree.
    let parsed: Value = match beam_json(answer, "vm list") {
        Ok(value) => value,
        Err(message) => {
            return Err(ListFailure::Failed {
                message,
            });
        }
    };
    // What: the array of machine rows, or today's not-a-list failure.
    // Why:  only a JSON list is a Beam machine listing.
    let rows = match parsed.as_array() {
        Some(found) => found,
        None => {
            return Err(ListFailure::Failed {
                message: String::from(
                    "the beam command for vm list answered JSON that is not a list",
                ),
            });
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
        return Err(ListFailure::Failed {
            message: match first_failure {
                Some(message) => message,
                None => String::from("the beam command for vm list answered no readable record"),
            },
        });
    }
    return Err(ListFailure::Incomplete {
        machines: verified,
        summary: incomplete_summary(unreadable),
    });
}
