//! What:
//!     Reads Google Cloud instance,
//!     machine-type and zone records into the fields the listing prints,
//!     and selects the ordered zones from entries and known zones.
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

/// Import the zone-name check shared with the kept zone list.
use crate::kept_zones_file::is_zone_name;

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
///     machine type and optional deletion time.
///     Its sibling is today's `GcloudMachine` type,
/// which carries labels and connection facts this listing does not read.
/// Why:
///     One machine record answers one printed row and one machine-types lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudMachine = { fullName: string; status: string; zone: string; region: string; machineType: string; terminatesAt?: string };
/// ```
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
/// type GcloudMachineType = { name: string; zone: string; region: string; vcpus: number; memoryGiB: number; architecture?: string };
/// ```
pub(crate) struct GcloudMachineType {
    /// Machine type name.
    pub(crate) name: String,
    /// Zone the type is offered in.
    pub(crate) zone: String,
    /// Region of that zone.
    pub(crate) region: String,
    /// Virtual CPUs the type has.
    pub(crate) vcpus: f64,
    /// Memory the type has,
    /// in gibibytes.
    pub(crate) memory_gib: f64,
    /// Architecture the provider reported,
    /// when any.
    pub(crate) architecture: Option<String>,
}

/// One Google Cloud zone record.
/// What:
///     `ZoneRecord` holds the zone's name and its region's basename.
///     Its sibling is today's `GcloudZone` type,
///which also carries status.
/// Why:
///     Selecting by region filters these records and keeps their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudZone = { name: string; region: string; status: string };
/// ```
pub(crate) struct ZoneRecord {
    /// Zone name.
    pub(crate) name: String,
    /// Region name without any URL around it.
    pub(crate) region: String,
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
fn basename_of(reference: &str) -> String {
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
    let Some(text) = value.as_str() else {
        return None;
    };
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
    return Ok(GcloudMachine {
        full_name: name.to_owned(),
        status,
        zone,
        region,
        machine_type,
        terminates_at,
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
///     and reads architecture when present.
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
    let architecture: Option<String> = object
        .get("architecture")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let region: String = region_of_zone(zone.as_str());
    return Ok(GcloudMachineType {
        name: name.to_owned(),
        zone,
        region,
        vcpus,
        memory_gib: memory_mb / MEBIBYTES_PER_GIBIBYTE,
        architecture,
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

/// Read one Compute Engine zone record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zoneOfRecord({ value, what }): GcloudZone { ... }
/// ```
fn zone_of_record(
    value: &Value,
    what: &str,
) -> Result<ZoneRecord, String> {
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
    let Some(region_reference) = object.get("region").and_then(Value::as_str) else {
        return Err(format!(
            "the gcloud command for {what} answered a record with no region"
        ));
    };
    return Ok(ZoneRecord {
        name: name.to_owned(),
        region: basename_of(region_reference),
    });
}

/// Read every zone an answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zonesFromListAnswer({ answer, project }): readonly GcloudZone[] { ... }
/// ```
pub(crate) fn zones_from_list_answer(
    parsed: &Value,
    what: &str,
) -> Result<Vec<ZoneRecord>, String> {
    let Some(rows) = parsed.as_array() else {
        return Err(format!(
            "the gcloud command for {what} answered JSON that is not a list"
        ));
    };
    let mut zones: Vec<ZoneRecord> = Vec::with_capacity(rows.len());
    for value in rows {
        zones.push(zone_of_record(value, what)?);
    }
    return Ok(zones);
}

/// Add a zone name once,
/// keeping the order first seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addZone({ seen, zone, zones }) { if (!seen.has(zone)) { seen.add(zone); zones.push(zone); } }
/// ```
fn add_zone(
    seen: &mut Vec<String>,
    zones: &mut Vec<String>,
    zone: &str,
) {
    if seen.iter().any(|entry| {
        return entry == zone;
    }) {
        return;
    }
    seen.push(zone.to_owned());
    zones.push(zone.to_owned());
}

/// The ordered zones the entries select.
/// What:
///     `pub(crate) fn selected_zones(entries, known_zones) -> Result<Vec<String>, String>`
///     returns every known zone when no entry names any,
///     adds zone entries in order,
///     expands a region entry to its known zones in order,
///     and refuses an unknown region or an empty result in today's words.
///     Its sibling is today's `selectedZones`.
/// Why:
///     `MVM_GCLOUD_ZONES` and today's no-zone default both go through this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedZones({ entries, knownZones }): readonly string[] { ... }
/// ```
pub(crate) fn selected_zones(
    entries: &[String],
    known_zones: &[ZoneRecord],
) -> Result<Vec<String>, String> {
    if entries.is_empty() {
        if known_zones.is_empty() {
            return Err(String::from(
                "Google Cloud listed no zone in this project: name zones or regions with --location or MVM_GCLOUD_ZONES",
            ));
        }
        let mut every: Vec<String> = Vec::with_capacity(known_zones.len());
        for zone in known_zones {
            every.push(zone.name.clone());
        }
        return Ok(every);
    }
    // What: the ordered zones collected so far.
    // Why:  every entry adds the zones it selects.
    let mut zones: Vec<String> = Vec::new();
    // What: zones already collected.
    // Why:  a repeated entry or region adds each zone once.
    let mut seen: Vec<String> = Vec::new();
    for entry in entries {
        if is_zone_name(entry.as_str()) {
            add_zone(&mut seen, &mut zones, entry.as_str());
            continue;
        }
        // What: the known zones in the named region, in the provider's order.
        // Why:  a region entry expands to these zones.
        let mut in_region: Vec<&ZoneRecord> = Vec::new();
        for zone in known_zones {
            if zone.region == *entry {
                in_region.push(zone);
            }
        }
        if in_region.is_empty() {
            return Err(format!("no Google Cloud zone is in region \"{entry}\""));
        }
        for zone in in_region {
            add_zone(&mut seen, &mut zones, zone.name.as_str());
        }
    }
    if zones.is_empty() {
        return Err(String::from(
            "no Google Cloud zone was selected: name zones or regions with --location or MVM_GCLOUD_ZONES",
        ));
    }
    return Ok(zones);
}
