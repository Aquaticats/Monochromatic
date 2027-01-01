//! What:
//!     Reads the zones,
//!     instances and machine types of a Google Cloud listing over HTTPS,
//!     repeating an unanswered listing until its wait ends.
//! Why:
//!     The listing asks the same paths,
//!     pages and filters as today's program and keeps its failure words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{zones,machine-presence,list-machine-types,kept-machine-types}.ts
//! ```

/// Import the JSON value type the listing records are read from.
use serde_json::Value;

/// Import the HTTPS client types and context builder.
use crate::gcloud_https_client::GcloudAnswer;
/// Import the read context builder.
use crate::gcloud_https_token::{
    GcloudReadContext,
    read_context,
};

/// Import the page reader,
/// JSON parser and retry wait.
use crate::gcloud_https_pages::{
    Pages,
    ask_until_answers,
    encode_component,
    list_timeout_ms,
    parse_gcloud_json,
    read_all_pages,
};

/// Import the record readers.
use crate::gcloud_list_reading::{
    GcloudMachineType,
    MachinesRead,
    machine_types_from_list_answer,
    machines_from_list_answer,
};

/// Import the zone record type and reader.
/// What:
///     `ZoneRecord` holds a zone name and region and `zones_from_list_answer` reads the zone records.
///     Their sibling is the zone selector that expands entries against them.
/// Why:
///     The zone list request reads these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { zonesFromListAnswer } from './records.ts';
/// ```
use crate::gcloud_zone_selection::{
    ZoneRecord,
    zones_from_list_answer,
};

/// Import the warning formatter and the machine-types warning tag.
use crate::gcloud_logger_warning::warning_line;

/// Longest one zone listing may take,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const ZONE_LIST_TIMEOUT_MS: u64 = 60_000;

/// Fields the machine-types request asks Google Cloud for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_TYPE_FIELDS_FORMAT = '--format=json(name,zone,guestCpus,memoryMb,architecture)';
/// ```
const MACHINE_TYPE_FIELDS: [&str; 5] = ["name", "zone", "guestCpus", "memoryMb", "architecture"];

/// Whether a word can stand in a machine-type name filter as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTypeName = (name: string) => name !== '' && /^[a-z0-9-]+$/.test(name);
/// ```
fn is_type_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    for character in name.chars() {
        let allowed: bool =
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-';
        if !allowed {
            return false;
        }
    }
    return true;
}

/// Read the JSON value one command answer printed as its records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const valueOfAnswer = (answer, project, what) => parseGcloudJson({ answer, project, what });
/// ```
fn value_of_answer(
    answer: &GcloudAnswer,
    project: &str,
    what: &str,
) -> Result<Value, crate::gcloud_https_pages::GcloudReadError> {
    return parse_gcloud_json(answer, Some(project), what);
}

/// Read one answer whose records are already a JSON list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerWithItems = (items) => ({ status: 0, stdout: JSON.stringify(items), stderr: '', timedOut: false });
/// ```
fn answer_with_items(items: &[Value]) -> GcloudAnswer {
    return GcloudAnswer {
        status: Some(0),
        stdout: serde_json::to_string(&Value::Array(items.to_vec())).unwrap_or_default(),
        stderr: String::new(),
        timed_out: false,
        deadline_ms: None,
        api_unanswered: false,
    };
}

/// Read every zone Google Cloud lists.
/// What:
///     `pub(crate) fn read_zones(project, base) -> Result<Vec<ZoneRecord>, String>` reads
///     `/projects/{project}/zones` pages with today's sixty-second deadline
///     and parses each zone record.
///     Its sibling is today's `listGcloudZones`.
/// Why:
///     A region entry or the default zone set expands through this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listGcloudZones({ project }): Promise<readonly GcloudZone[]> { ... }
/// ```
pub(crate) fn read_zones(
    project: &str,
    base: &GcloudReadContext,
) -> Result<Vec<ZoneRecord>, String> {
    let mut context: GcloudReadContext = base.for_deadline(ZONE_LIST_TIMEOUT_MS);
    let path: String = format!("/projects/{}/zones", encode_component(project));
    let items: Vec<Value> = match read_all_pages(&mut context, "compute.zones.list", path.as_str())
    {
        Pages::Stop {
            answer,
        } => {
            return Err(value_of_answer(&answer, project, "zones list")
                .err()
                .map(|error| {
                    return error.message;
                })
                .unwrap_or_default());
        }
        Pages::Items {
            items,
        } => items,
    };
    let answer: GcloudAnswer = answer_with_items(items.as_slice());
    let value: Value = match value_of_answer(&answer, project, "zones list") {
        Ok(value) => value,
        Err(error) => return Err(error.message),
    };
    return zones_from_list_answer(&value, "zones list");
}

/// Read one per-zone list's items for every selected zone,
/// stopping at the first zone whose answer ended the read.
/// What:
///     `fn read_zoned` asks each zone's pages in zone order,
///     applies the optional name filter and field selection,
///     and answers the items of every zone or today's failure.
///     Its sibling is today's `readZonedList` with `askEachZone`.
/// Why:
///     Every zone's request is sent and the first failing zone in order ends the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readZoned({ context, fields, filterNames, label, pathOf, project, what, zones }) { ... }
/// ```
fn read_zoned(
    context: &mut GcloudReadContext,
    project: &str,
    zones: &[String],
    segment: &str,
    label: &str,
    what: &str,
    filter_names: Option<&[String]>,
    fields: &[&str],
) -> Result<Vec<Value>, crate::gcloud_https_pages::GcloudReadError> {
    // What: what each zone answered in zone order.
    // Why:  a failing zone ends the read after every zone was asked.
    let mut per_zone: Vec<Result<Vec<Value>, GcloudAnswer>> = Vec::new();
    for zone in zones {
        let path: String = format!(
            "/projects/{}/zones/{}/{}",
            encode_component(project),
            encode_component(zone.as_str()),
            segment
        );
        match read_all_pages(context, label, path.as_str()) {
            Pages::Stop {
                answer,
            } => per_zone.push(Err(answer)),
            Pages::Items {
                items,
            } => {
                // What: this zone's items after the optional name filter and field selection.
                // Why:  today's reader narrows each zone's records before joining them.
                let mut kept: Vec<Value> = Vec::new();
                for item in items {
                    if let Some(names) = filter_names {
                        let matches: bool = item
                            .as_object()
                            .and_then(|object| {
                                return object.get("name");
                            })
                            .and_then(Value::as_str)
                            .map(|name| {
                                return names.iter().any(|wanted| {
                                    return wanted == name;
                                });
                            })
                            .unwrap_or(false);
                        if !matches {
                            continue;
                        }
                    }
                    if fields.is_empty() {
                        kept.push(item);
                        continue;
                    }
                    let Some(object) = item.as_object() else {
                        kept.push(item);
                        continue;
                    };
                    let mut selected = serde_json::Map::new();
                    for field in fields {
                        if let Some(field_value) = object.get(*field) {
                            selected.insert((*field).to_owned(), field_value.clone());
                        }
                    }
                    kept.push(Value::Object(selected));
                }
                per_zone.push(Ok(kept));
            }
        }
    }
    // What: all items of the answering zones joined in zone order.
    // Why:  the caller parses them as one JSON list.
    let mut items: Vec<Value> = Vec::new();
    for zone_outcome in per_zone {
        match zone_outcome {
            Ok(zone_items) => items.extend(zone_items),
            Err(answer) => {
                return match value_of_answer(&answer, project, what) {
                    Err(error) => Err(error),
                    Ok(_value) => Err(crate::gcloud_https_pages::GcloudReadError {
                        message: format!(
                            "the gcloud command for {what} answered JSON that is not a list"
                        ),
                        not_whole: false,
                    }),
                };
            }
        }
    }
    return Ok(items);
}

/// Read one instances listing attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askOnce(project, zones): Promise<MachinesRead> { ... }
/// ```
fn read_instances_attempt(
    project: &str,
    zones: &[String],
    context: &mut GcloudReadContext,
) -> Result<MachinesRead, crate::gcloud_https_pages::GcloudReadError> {
    let items: Vec<Value> = read_zoned(
        context,
        project,
        zones,
        "instances",
        "compute.instances.list",
        "instances list",
        None,
        &[],
    )?;
    let answer: GcloudAnswer = answer_with_items(items.as_slice());
    let value: Value = value_of_answer(&answer, project, "instances list")?;
    return machines_from_list_answer(&value, "instances list").map_err(|message| {
        return crate::gcloud_https_pages::GcloudReadError {
            message,
            not_whole: false,
        };
    });
}

/// Read the instances listing,
/// asking again while a try stays unanswered.
/// What:
///     `pub(crate) fn read_instances(project, zones, base) -> Result<MachinesRead, String>` runs
///     today's retry wait over one page-per-zone listing,
///     each try with its own deadline.
///     Its sibling is today's `readGcloudMachines`.
/// Why:
///     A listing that got no answer says nothing about any machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readGcloudMachines({ project, zones }): Promise<GcloudMachineListRead> { ... }
/// ```
pub(crate) fn read_instances(
    project: &str,
    zones: &[String],
    base: &GcloudReadContext,
) -> Result<MachinesRead, String> {
    return ask_until_answers("the instances list", || {
        let mut context: GcloudReadContext = base.for_deadline(list_timeout_ms());
        return read_instances_attempt(project, zones, &mut context);
    })
    .map_err(|error| {
        return error.message;
    });
}

/// Read one machine-types listing attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askOnceMachineTypes(project, zones, names): Promise<GcloudMachineType[]> { ... }
/// ```
fn read_machine_types_attempt(
    project: &str,
    zones: &[String],
    names: &[String],
    base: &GcloudReadContext,
) -> Result<Vec<GcloudMachineType>, crate::gcloud_https_pages::GcloudReadError> {
    let filter_names: Option<Vec<String>> = if !names.is_empty()
        && names.iter().all(|name| {
            return is_type_name(name.as_str());
        }) {
        Some(names.to_vec())
    } else {
        None
    };
    let mut context: GcloudReadContext =
        base.for_deadline(crate::gcloud_https_pages::MACHINE_TYPES_LIST_TIMEOUT_MS);
    let items: Vec<Value> = read_zoned(
        &mut context,
        project,
        zones,
        "machineTypes",
        "compute.machine-types.list",
        "machine-types list",
        filter_names.as_deref(),
        &MACHINE_TYPE_FIELDS,
    )?;
    let answer: GcloudAnswer = answer_with_items(items.as_slice());
    let value: Value = value_of_answer(&answer, project, "machine-types list")?;
    return machine_types_from_list_answer(&value, "machine-types list").map_err(|message| {
        return crate::gcloud_https_pages::GcloudReadError {
            message,
            not_whole: false,
        };
    });
}

/// Read the machine types zones offer,
/// asking once more when the first list did not arrive whole.
/// What:
///     `pub(crate) fn read_machine_types(project, zones, names, base, warnings)` tries the listing,
///     logs today's warning and tries once more for a not-whole answer,
///     and answers today's types or failure.
///     Its sibling is today's `askGcloudMachineTypes`.
/// Why:
///     A cut-off list is asked once more,
/// while a refusal is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askGcloudMachineTypes({ names, project, zones }) { ... }
/// ```
pub(crate) fn read_machine_types(
    project: &str,
    zones: &[String],
    names: &[String],
    base: &GcloudReadContext,
    warnings: &mut Vec<String>,
) -> Result<Vec<GcloudMachineType>, crate::gcloud_https_pages::GcloudReadError> {
    let first = read_machine_types_attempt(project, zones, names, base);
    let error = match first {
        Ok(types) => return Ok(types),
        Err(error) => error,
    };
    if !error.not_whole {
        return Err(error);
    }
    if let Some(line) = warning_line(
        "[mvm]",
        format!("{}; asking for the machine types once more", error.message).as_str(),
    ) {
        warnings.push(line);
    }
    return read_machine_types_attempt(project, zones, names, base);
}

/// Build the read context once for the whole Google Cloud listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = readContext(listTimeoutMs());
/// ```
pub(crate) fn listing_context() -> Option<GcloudReadContext> {
    return read_context(list_timeout_ms());
}
