//! What:
//!     Reads Google Cloud zone records and selects the ordered zones from entries.
//! Why:
//!     A region entry or the default zone set expands through these records in the provider's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/zones.ts and records.ts
//! ```

/// Import the JSON value type the zone records are read from.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses an unknown shape.
/// Why:
///     Each zone record is checked by hand before its fields are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the resource-reference basename reader.
/// What:
///     `basename_of` answers the text after the last slash of a reference.
///     Its sibling is the zone-name check that decides a zone entry.
/// Why:
///     A zone record's region arrives as a resource URL whose basename is the region name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basenameOf } from './record-fields.ts';
/// ```
use crate::gcloud::gcloud_list_reading::basename_of;

/// Import the zone-name check shared with the kept zone list.
/// What:
///     `is_zone_name` tells a zone entry from a region entry by its last character.
///     Its sibling is the region-name comparison.
/// Why:
///     Only zone entries avoid reading the zone list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isZoneName } from './kept-zones-file.ts';
/// ```
use crate::gcloud::kept_zones_file::is_zone_name;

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
