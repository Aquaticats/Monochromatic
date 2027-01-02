//! What:
//!     Reads Google Cloud disk records and lists every disk in the selected zones over HTTPS.
//! Why:
//!     A destroy waits until its machine's boot disk leaves the listing,
//!     and a kept template disk is named in the template refusal and left standing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{machine-presence,records}.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The zone entries and deadline of the disk listing come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the JSON value type the disk records are read from.
use serde_json::Value;

/// Import the map holding a disk's labels.
/// What:
///     `HashMap` looks a label value up by its key in constant expected time.
///     Its sibling `BTreeMap` keeps keys sorted instead of hashed.
/// Why:
///     The wait and the template scan read the `mvm-template` label and the ownership label by key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Record<string, string>.
/// ```
use std::collections::HashMap;

/// Import the command answer type the listing built for the parser.
use crate::gcloud::gcloud_answer::GcloudAnswer;

/// Import the page reader and retry wait shared with the instance listing.
/// What:
///     `ask_until_answers` repeats an unanswered listing until its bound passes,
///     `list_timeout_ms` reads one listing's deadline,
///     `GcloudReadError` carries the failure message and retry flag,
///     and `encode_component` encodes one path segment.
///     Their sibling is today's `askGcloudUntilItAnswers`.
/// Why:
///     A disk listing keeps the same retry,
/// deadline and failure words as an instance listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askGcloudUntilItAnswers } from './a-gcloud-call-that-got-no-answer.ts';
/// ```
use crate::gcloud::gcloud_https_pages::{
    GcloudReadError,
    ask_until_answers,
    list_timeout_ms,
};

/// Import the read context the listing shares.
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the answer builder and JSON parser of the instance listing.
/// What:
///     `answer_with_items` wraps listed records as a command answer,
///     and `value_of_answer` parses that answer and words its failure.
///     Their sibling is the zone reader that asks each zone's pages side by side.
/// Why:
///     A disk listing is read through the same answer shapes as an instance listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGcloudJson } from './gcloud-answer-json.ts';
/// ```
use crate::gcloud::gcloud_answer_value::{
    answer_with_items,
    value_of_answer,
};

/// Import the resource-reference basename reader.
/// What:
///     `basename_of` answers the text after the last slash of a reference.
///     Its sibling is the region reader this file does not need.
/// Why:
///     A disk's zone arrives as a resource URL whose basename is the zone name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basenameOf } from './record-fields.ts';
/// ```
use crate::gcloud::gcloud_list_reading::basename_of;

/// Import the RFC 3339 moment parser the disk record's creation time reads through.
/// What:
///     `parse_moment` turns RFC 3339 text into milliseconds since 1970.
///     Its sibling `format_iso_millis` writes moments back as text.
/// Why:
///     Today's program ages a kept template disk from the record's `creationTimestamp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(text).
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// Import the side-by-side per-zone reader.
/// What:
///     `read_zoned` asks each zone's pages and answers their items in zone order.
///     Its sibling is `read_all_pages` for one path without zones.
/// Why:
///     The disks listing asks every selected zone side by side,
/// as instances do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readZonedList } from './gcloud-https-resources.ts';
/// ```
use crate::gcloud::gcloud_zone_requests::read_zoned;

/// Import the project-wide aggregated reader and its failure cases.
/// What:
///     `read_aggregated_disks` asks every zone's disks in one request,
///     `AggregatedFailure::Fallback` sends the caller to today's per-zone reader,
///     and `AggregatedFailure::Stop` carries the answer ending the read.
///     Its sibling is `read_zoned` for named zones.
/// Why:
///     A disks listing without named zones asks every project zone in one request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAggregatedDisks } from './gcloud-https-listings.ts';
/// ```
use crate::gcloud::gcloud_instances_aggregated::{
    AggregatedFailure,
    read_aggregated_disks,
};

/// One Google Cloud disk as the destroy and template removal read it.
/// What:
///     `GcloudDisk` holds the disk's name,
///     zone,
///     status and string labels,
///     the machines its record says use it,
///     and its creation time when readable.
///     Its sibling is today's `GcloudDisk` type,
/// which also carries its region,
/// type,
/// last detach time and size.
/// Why:
///     A template removal deletes and names a disk in its own zone,
///     refuses one a machine still uses,
/// and hands over when an expired template disk needs today's background sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudDisk = { name: string; zone: string; status: string; labels: Record<string, string>; usedBy: string[]; createdAtMs?: number };
/// ```
pub(crate) struct GcloudDisk {
    /// Disk name Compute Engine printed.
    pub(crate) name: String,
    /// Zone the disk stands in,
    /// as its resource URL's basename.
    pub(crate) zone: String,
    /// State Compute Engine printed,
    /// kept as printed.
    pub(crate) status: String,
    /// String labels the disk carries.
    pub(crate) labels: HashMap<String, String>,
    /// Names of the machines the disk's record says use it,
    /// empty when none does.
    pub(crate) used_by: Vec<String>,
    /// Time Compute Engine says the disk was created in milliseconds since 1970,
    /// or nothing when absent or unreadable.
    pub(crate) created_at_ms: Option<i64>,
}

/// Read one Compute Engine disk record.
/// What:
///     `fn disk_of_record(value, what) -> Result<GcloudDisk, String>` checks the object,
///     name and zone,
///     and reads status and string labels.
///     Its sibling is today's `diskOfRecord`.
/// Why:
///     A malformed disk record fails the listing with the same sentence today's parser gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskOfRecord({ value, what }): GcloudDisk { ... }
/// ```
fn disk_of_record(
    value: &Value,
    what: &str,
) -> Result<GcloudDisk, String> {
    let Some(object) = value.as_object() else {
        return Err(format!(
            "the gcloud command for {what} answered a record that is not an object"
        ));
    };
    let Some(name) = object.get("name").and_then(Value::as_str) else {
        return Err(format!(
            "the gcloud command for {what} answered a record with no name"
        ));
    };
    let Some(zone_reference) = object.get("zone").and_then(Value::as_str) else {
        return Err(format!(
            "the gcloud command for {what} answered a record with no zone"
        ));
    };
    let zone: String = basename_of(zone_reference);
    if zone.is_empty() {
        return Err(format!(
            "the gcloud command for {what} answered a record with an empty zone"
        ));
    }
    let status: String = object
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    // What: every label of the record whose value is text.
    // Why:  today's reader keeps only string label values.
    let mut labels: HashMap<String, String> = HashMap::new();
    if let Some(label_object) = object.get("labels").and_then(Value::as_object) {
        for (key, label_value) in label_object {
            if let Some(text) = label_value.as_str() {
                labels.insert(key.clone(), text.to_owned());
            }
        }
    }
    // What: every named user of the record,
    // reduced to the basename after its last slash.
    // Why:  today's reader compares these names with a machine's name and checks whether a disk is attached.
    let mut used_by: Vec<String> = Vec::new();
    if let Some(users) = object.get("users").and_then(Value::as_array) {
        for user in users {
            if let Some(text) = user.as_str() {
                used_by.push(basename_of(text));
            }
        }
    }
    // What: the creation time when the record carries a readable timestamp.
    // Why:  today's background expiry sweep ages a kept template disk from this field.
    let created_at_ms: Option<i64> = object
        .get("creationTimestamp")
        .and_then(Value::as_str)
        .and_then(parse_moment);
    return Ok(GcloudDisk {
        name: name.to_owned(),
        zone,
        status,
        labels,
        used_by,
        created_at_ms,
    });
}

/// Read every disk record an answer carries.
/// What:
///     `pub(crate) fn disks_from_list_answer(parsed, what) -> Result<Vec<GcloudDisk>, String>`
///     requires a JSON list and reads each record.
///     Its sibling is today's `disksFromListAnswer`.
/// Why:
///     A listing that is not a list fails in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function disksFromListAnswer({ answer, project }): readonly GcloudDisk[] { ... }
/// ```
pub(crate) fn disks_from_list_answer(
    parsed: &Value,
    what: &str,
) -> Result<Vec<GcloudDisk>, String> {
    let Some(rows) = parsed.as_array() else {
        return Err(format!(
            "the gcloud command for {what} answered JSON that is not a list"
        ));
    };
    let mut disks: Vec<GcloudDisk> = Vec::with_capacity(rows.len());
    for row in rows {
        disks.push(disk_of_record(row, what)?);
    }
    return Ok(disks);
}

/// Read one disks listing attempt.
/// What:
///     `fn read_disks_attempt(project, zones, base) -> Result<Vec<GcloudDisk>, GcloudReadError>`
///     asks every selected zone's disks pages and parses the joined records.
///     Its sibling is the per-attempt instance listing reader.
/// Why:
///     Each try gets its own deadline and parses the same answer today's program parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askOnce(project, zones): Promise<readonly GcloudDisk[]> { ... }
/// ```
fn read_disks_attempt(
    who: &WhoAsked,
    project: &str,
    zones: &[String],
    base: &GcloudReadContext,
    use_aggregated: bool,
) -> Result<Vec<GcloudDisk>, GcloudReadError> {
    let context: GcloudReadContext = base.for_deadline(list_timeout_ms(who));
    let items: Vec<Value> = if use_aggregated {
        match read_aggregated_disks(&context, project, zones) {
            Ok(aggregated) => aggregated,
            Err(AggregatedFailure::Fallback) => read_zoned(
                &context,
                project,
                zones,
                "disks",
                "compute.disks.list",
                "disks list",
                None,
                &[],
            )?,
            Err(AggregatedFailure::Stop {
                answer,
            }) => {
                return match value_of_answer(&answer, project, "disks list") {
                    Err(error) => Err(error),
                    Ok(_value) => Err(GcloudReadError {
                        message: String::from(
                            "the gcloud command for disks list printed JSON that is not a list",
                        ),
                        not_whole: false,
                    }),
                };
            }
        }
    } else {
        read_zoned(
            &context,
            project,
            zones,
            "disks",
            "compute.disks.list",
            "disks list",
            None,
            &[],
        )?
    };
    let answer: GcloudAnswer = answer_with_items(items.as_slice());
    let value: Value = value_of_answer(&answer, project, "disks list")?;
    return disks_from_list_answer(&value, "disks list").map_err(|message| {
        return GcloudReadError {
            message,
            not_whole: false,
        };
    });
}

/// Read every disk in the selected zones.
/// What:
///     `pub(crate) fn read_disks(project, zones, base) -> Result<Vec<GcloudDisk>, String>`
///     repeats an unanswered listing until its wait ends.
///     Its sibling is today's `listGcloudDisks`.
/// Why:
///     A listing that got no answer says nothing about any disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listGcloudDisks({ project, zones }): Promise<readonly GcloudDisk[]> { ... }
/// ```
pub(crate) fn read_disks(
    who: &WhoAsked,
    project: &str,
    zones: &[String],
    base: &GcloudReadContext,
) -> Result<Vec<GcloudDisk>, String> {
    let entries: Vec<String> = crate::gcloud::gcloud_sizes_folders::parse_zone_list(
        who.environment_text(crate::gcloud::gcloud_sizes_settings::GCLOUD_ZONES_ENV)
            .unwrap_or_default(),
    );
    let use_aggregated: bool = entries.is_empty() && zones.len() > 1;
    return ask_until_answers(who, "the disks list", || {
        return read_disks_attempt(who, project, zones, base, use_aggregated);
    })
    .map_err(|error| {
        return error.message;
    });
}
