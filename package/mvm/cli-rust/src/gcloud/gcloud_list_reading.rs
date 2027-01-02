//! What:
//!     Reads Google Cloud instance and machine-type records into the fields the listing prints.
//! Why:
//!     One record with a missing field keeps today's failure sentence,
//!     and a foreign machine name is dropped before any other field is read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{instance-list-records,records,zones}.ts
//! ```

/// Import the JSON value type the records hold.
use serde_json::Value;

/// Import the map holding the machine's labels.
/// What:
///     `HashMap` looks a label value up by its key in constant expected time.
///     Its sibling `BTreeMap` keeps keys sorted instead of hashed.
/// Why:
///     A destroy reads the ownership and run-commit labels by key before it ends a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Record<string, string>.
/// ```
use std::collections::HashMap;

/// Mebibytes in one gibibyte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEBIBYTES_PER_GIBIBYTE = 1_024;
/// ```
const MEBIBYTES_PER_GIBIBYTE: f64 = 1_024.0;

/// Prefix mvm gives every machine name it owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
const VM_PREFIX: &str = "mvm-";

/// One Google Cloud machine as the listing prints it.
/// What:
///     `GcloudMachine` holds the full name,
///     lower-cased status,
///     zone,
///     region,
///     machine type,
///     optional deletion time and the string labels the record carries.
///     Its sibling is today's `GcloudMachine` type,
/// which also carries connection facts the listing does not read.
/// Why:
///     One machine record answers one printed row and one machine-types lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudMachine = { fullName: string; status: string; zone: string; region: string; machineType: string; terminatesAt?: string; labels: Record<string, string> };
/// ```
#[derive(Clone)]
pub(crate) struct GcloudMachine {
    /// Name Compute Engine printed,
    /// with mvm's prefix.
    pub(crate) full_name: String,
    /// State Compute Engine printed,
    /// lower-cased.
    pub(crate) status: String,
    /// Zone the machine stands in.
    pub(crate) zone: String,
    /// Region the zone belongs to.
    pub(crate) region: String,
    /// Machine type name without its resource URL.
    pub(crate) machine_type: String,
    /// RFC 3339 time Compute Engine says it will delete the machine,
    /// absent when it sets none.
    pub(crate) terminates_at: Option<String>,
    /// String labels the record carries,
    /// which say whether the machine is mvm's and whether a run-commit made it.
    pub(crate) labels: HashMap<String, String>,
    /// Names of the disks the record says the machine attaches,
    /// in the record's order.
    pub(crate) attached_disk_names: Vec<String>,
}

/// One Google Cloud machine type as the listing uses it.
/// What:
///     `GcloudMachineType` holds the type's name,
/// zone,
/// region,
/// vCPUs,
/// memory in gibibytes and optional architecture.
///     Its sibling is the kept file's type record,
///which carries the same fields.
/// Why:
///     A machine row prints its offered size from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudMachineType = { name: string; zone: string; vcpus: number; memoryGiB: number };
/// ```
pub(crate) struct GcloudMachineType {
    /// Machine type name.
    pub(crate) name: String,
    /// Zone the type is offered in.
    pub(crate) zone: String,
    /// Virtual CPUs the type has.
    pub(crate) vcpus: f64,
    /// Memory the type has,
    /// in gibibytes.
    pub(crate) memory_gib: f64,
}

/// What one instances listing read holds.
/// What:
///     `MachinesRead` holds the readable owned machines and the failure sentence of every bad owned record.
///     Its sibling is today's `GcloudMachineListRead` result.
/// Why:
///     Readable rows print beside the first failure,
/// and a sole bad record fails the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudMachineListRead = { machines: GcloudMachine[]; problems: Error[] };
/// ```
pub(crate) struct MachinesRead {
    /// Readable owned machines in listing order.
    pub(crate) machines: Vec<GcloudMachine>,
    /// Failure sentence of every owned or unidentifiable record that could not be read.
    pub(crate) problems: Vec<String>,
}

/// Read the basename after the last slash of a resource reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const basenameOf = (reference: string) => reference.slice(reference.lastIndexOf('/') + 1);
/// ```
pub(crate) fn basename_of(reference: &str) -> String {
    return match reference.rfind('/') {
        Some(index) => reference[index + 1..].to_owned(),
        None => reference.to_owned(),
    };
}

/// Read the region name from a zone name by dropping its last hyphen segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const regionOfZone = (zone: string) => { const hyphen = zone.lastIndexOf('-'); return hyphen === -1 ? zone : zone.slice(0, hyphen); };
/// ```
fn region_of_zone(zone: &str) -> String {
    return match zone.rfind('-') {
        Some(index) => zone[..index].to_owned(),
        None => zone.to_owned(),
    };
}

/// Read a JSON number that may arrive as a number or as numeric text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numberOf = (value: unknown) => typeof value === 'number' ? (Number.isFinite(value) ? value : undefined) : typeof value === 'string' && value.trim() !== '' ? (Number.isFinite(Number(value)) ? Number(value) : undefined) : undefined;
/// ```
fn number_of(value: &Value) -> Option<f64> {
    if let Some(number) = value.as_f64() {
        if number.is_finite() {
            return Some(number);
        }
        return None;
    }
    let text: &str = value.as_str()?;
    if text.trim().is_empty() {
        return None;
    }
    let Ok(parsed) = text.parse::<f64>() else {
        return None;
    };
    if parsed.is_finite() {
        return Some(parsed);
    }
    return None;
}

/// Read one Compute Engine instance record into the fields the listing prints.
/// What:
///     `fn machine_of_record(value, what) -> Result<GcloudMachine, String>` checks the object and name,
///     zone and non-empty zone basename,
///     and reads status,
///     machine type and optional deletion time.
///     Its sibling is today's `machineOfRecord`.
/// Why:
///     Every failure names the operation and the missing field in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineOfRecord({ value, what }): GcloudMachine { ... }
/// ```
fn machine_of_record(
    value: &Value,
    what: &str,
) -> Result<GcloudMachine, String> {
    // What: the record's object fields, or today's not-an-object failure.
    // Why:  every field is read by name from this object.
    let Some(object) = value.as_object() else {
        return Err(format!(
            "the gcloud command for {what} answered a record that is not an object"
        ));
    };
    // What: the record's name field, or today's no-name failure.
    // Why:  every owned machine name begins mvm's prefix.
    let Some(name) = object.get("name").and_then(Value::as_str) else {
        return Err(format!(
            "the gcloud command for {what} answered a record with no name"
        ));
    };
    // What: the record's zone reference, or today's no-zone failure.
    // Why:  the zone's basename says where the machine stands.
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
    // What: the deletion time under `resourceStatus.scheduling.terminationTimestamp`, when text and non-empty.
    // Why:  today's row prints when the provider will remove the machine by itself.
    let terminates_at: Option<String> = object
        .get("resourceStatus")
        .and_then(|status| {
            return status.get("scheduling");
        })
        .and_then(|scheduling| {
            return scheduling.get("terminationTimestamp");
        })
        .and_then(Value::as_str)
        .filter(|timestamp| {
            return !timestamp.is_empty();
        })
        .map(str::to_owned);
    // What: the state text lower-cased, empty when the record carries no text.
    // Why:  today's row prints the state in lower case.
    let status: String = object
        .get("status")
        .and_then(Value::as_str)
        .map(str::to_lowercase)
        .unwrap_or_default();
    // What: the machine type's basename, empty when the record carries no text.
    // Why:  the type lookup compares these names with the offered types.
    let machine_type: String = object
        .get("machineType")
        .and_then(Value::as_str)
        .map(basename_of)
        .unwrap_or_default();
    let region: String = region_of_zone(zone.as_str());
    // What: every label of the record whose value is text.
    // Why:  today's reader keeps only string label values, which say whether the machine is ours.
    let mut labels: HashMap<String, String> = HashMap::new();
    if let Some(label_object) = object.get("labels").and_then(Value::as_object) {
        for (key, label_value) in label_object {
            if let Some(text) = label_value.as_str() {
                labels.insert(key.clone(), text.to_owned());
            }
        }
    }
    // What: names of the disks the machine's record attaches.
    // Why:  a template removal refuses to delete a template disk any machine still holds.
    let mut attached_disk_names: Vec<String> = Vec::new();
    if let Some(disks) = object.get("disks").and_then(Value::as_array) {
        for entry in disks {
            let Some(disk_object) = entry.as_object() else {
                continue;
            };
            // What: the entry's disk reference from `source` or `deviceName`,
            // empty when neither is text.
            // Why:  either field names the disk the machine attaches.
            // What: the entry's text reference from `source`, or its `deviceName` when `source` is not text.
            // Why:  today's reader falls back to `deviceName` only when `source` is not a string.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reference = typeof entry.source === 'string' ? entry.source : (typeof entry.deviceName === 'string' ? entry.deviceName : '');
            // ```
            let source: Option<&str> = disk_object.get("source").and_then(Value::as_str);
            let device: &str = disk_object
                .get("deviceName")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let reference: &str = source.unwrap_or(device);
            if !reference.is_empty() {
                attached_disk_names.push(basename_of(reference));
            }
        }
    }
    return Ok(GcloudMachine {
        full_name: name.to_owned(),
        status,
        zone,
        region,
        machine_type,
        terminates_at,
        labels,
        attached_disk_names,
    });
}

/// Read the machine records an instances listing carries.
/// What:
///     `pub(crate) fn machines_from_list_answer(parsed: &Value, what) -> Result<MachinesRead, String>`
///     requires a JSON list,
///     drops foreign names before their other fields are read,
///     and keeps readable owned machines beside the failures of bad owned records.
///     Its sibling is today's `readMachinesFromListAnswer`.
/// Why:
///     An unreadable owned record fails the listing,
/// while a foreign record never counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMachinesFromListAnswer({ answer, project }): GcloudMachineListRead { ... }
/// ```
pub(crate) fn machines_from_list_answer(
    parsed: &Value,
    what: &str,
) -> Result<MachinesRead, String> {
    // What: the listing's records, or today's not-a-list failure.
    // Why:  only a JSON list is an instances listing.
    let Some(rows) = parsed.as_array() else {
        return Err(format!(
            "the gcloud command for {what} answered JSON that is not a list"
        ));
    };
    // What: readable owned machines collected so far.
    // Why:  every readable row prints beside a broken record.
    let mut machines: Vec<GcloudMachine> = Vec::new();
    // What: failure sentence of every unreadable owned or unidentifiable record.
    // Why:  a listing with none readable keeps the first failure.
    let mut problems: Vec<String> = Vec::new();
    for value in rows {
        // What: the record's name when it is text.
        // Why:  a foreign name is dropped before any other field is read.
        if let Some(name) = value
            .as_object()
            .and_then(|object| {
                return object.get("name");
            })
            .and_then(Value::as_str)
            && !name.starts_with(VM_PREFIX)
        {
            continue;
        }
        match machine_of_record(value, what) {
            Ok(machine) => machines.push(machine),
            Err(message) => problems.push(message),
        }
    }
    return Ok(MachinesRead {
        machines,
        problems,
    });
}

/// Read one Compute Engine machine-type record.
/// What:
///     `fn machine_type_of_record(value, what) -> Result<GcloudMachineType, String>` requires
///     a name,
///     zone,
///     numeric vCPUs and memory,
///     and reads the sizes.
///     Its sibling is today's `machineTypeOfRecord`.
/// Why:
///     The size columns of the listing come from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineTypeOfRecord({ value, what }): GcloudMachineType { ... }
/// ```
fn machine_type_of_record(
    value: &Value,
    what: &str,
) -> Result<GcloudMachineType, String> {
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
    let Some(vcpus) = object.get("guestCpus").and_then(number_of) else {
        return Err(format!(
            "the gcloud command for {what} answered a record for {name} with no guestCpus"
        ));
    };
    let Some(memory_mb) = object.get("memoryMb").and_then(number_of) else {
        return Err(format!(
            "the gcloud command for {what} answered a record for {name} with no memoryMb"
        ));
    };
    let zone: String = basename_of(zone_reference);
    if zone.is_empty() {
        return Err(format!(
            "the gcloud command for {what} answered a record with an empty zone"
        ));
    }
    return Ok(GcloudMachineType {
        name: name.to_owned(),
        zone,
        vcpus,
        memory_gib: memory_mb / MEBIBYTES_PER_GIBIBYTE,
    });
}

/// Read every machine type an answer carries.
/// What:
///     `pub(crate) fn machine_types_from_list_answer(parsed: &Value, what) -> Result<Vec<GcloudMachineType>, String>`
///     requires a JSON list and reads each record whole.
///     Its sibling is today's `machineTypesFromListAnswer`.
/// Why:
///     A malformed type record fails the sizes read without failing the listing rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineTypesFromListAnswer({ answer, project }): readonly GcloudMachineType[] { ... }
/// ```
pub(crate) fn machine_types_from_list_answer(
    parsed: &Value,
    what: &str,
) -> Result<Vec<GcloudMachineType>, String> {
    let Some(rows) = parsed.as_array() else {
        return Err(format!(
            "the gcloud command for {what} answered JSON that is not a list"
        ));
    };
    // What: the type records read so far.
    // Why:  they keep the order the provider listed them.
    let mut types: Vec<GcloudMachineType> = Vec::with_capacity(rows.len());
    for value in rows {
        types.push(machine_type_of_record(value, what)?);
    }
    return Ok(types);
}
