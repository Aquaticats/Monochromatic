//! What:
//!     Reads the kept Google Cloud zone list and selects zones from it.
//! Why:
//!     A fresh kept zone list answers a region or the default zone set without asking Google Cloud.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/kept-zones-file.ts and zones.ts
//! ```

/// Import the filesystem call and path types that read the kept zone list.
/// What:
///     `std::fs::read` reads a file's whole bytes,
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their siblings are `fs::read_to_string`,
///which refuses bytes outside UTF-8,
///     `&str`,
///which cannot join path segments,
///     and `String`,
///which owns text alone.
/// Why:
///     Node's `readFile(path, 'utf8')` replaces invalid bytes and reports an absent file as a read failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Import the parsed JSON value type the kept zone list is read into.
/// What:
///     `serde_json::Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which refuses an unknown field shape with its own error.
/// Why:
///     Today's reader checks each field by hand and rejects the whole file on one bad zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the kept zone file's fixed stem and shape.
/// What:
///     `KEPT_ZONES_FILE_STEM` and `KEPT_ZONES_SHAPE` name the kept zone file apart from the kept machine types.
///     Their sibling is the machine-types shape,
///which numbers another file.
/// Why:
///     Each kept file changes its own shape number on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEPT_ZONES_FILE_STEM, KEPT_ZONES_SHAPE } from './gcloud-sizes-settings.ts';
/// ```
use crate::gcloud::gcloud_sizes_settings::{
    KEPT_ZONES_FILE_STEM,
    KEPT_ZONES_SHAPE,
};

/// Import the kept-file path builder and freshness check.
/// What:
///     `kept_answer_path` names a kept file by its key's digest,
///`stem` and shape,
///     and `kept_answer_is_fresh` judges its age against a moment in milliseconds.
///     Their sibling is the reading of the zone list's fields.
/// Why:
///     The kept zone list sits beside the kept machine types and shares their age rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isKeptAnswerFresh, keptAnswerPath } from '../kept-answer-file.ts';
/// ```
use crate::files_and_records_of_this_computer::kept_machine_types_file::{
    kept_answer_is_fresh,
    kept_answer_path,
};

/// Import the shared RFC 3339 moment reader.
/// What:
///     `parse_moment` parses one timestamp text into milliseconds since 1970.
///     Its sibling `format_iso_millis` writes moments back as text.
/// Why:
///     The kept zone list's read time is compared with the current moment in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(text).
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// One zone record kept from Google Cloud's zone list.
/// What:
///     `KeptZone` holds the zone's name and the region it belongs to.
///     Its sibling is the record whose missing field makes the whole file unreadable,
///which is rejected instead.
/// Why:
///     A region entry expands to the kept zones whose region matches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudZone = { name: string; region: string; status: string };
/// ```
pub(crate) struct KeptZone {
    /// Zone name,
    /// such as `us-central1-a`.
    name: String,
    /// Region the zone belongs to,
    /// such as `us-central1`.
    region: String,
}

/// The zone list Google Cloud answered and when.
/// What:
///     `KeptZoneList` holds the parsed `readAt` moment when readable,
///     and the zones in file order.
///     Its sibling is the damaged or wrong-shape file,
///which reads as nothing.
/// Why:
///     The selection needs the zones and the freshness check needs the read time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptZoneList = { readAt: string; zones: readonly GcloudZone[] };
/// ```
struct KeptZoneList {
    /// The same moment in milliseconds,
    /// absent when the text is not a moment.
    read_at_ms: Option<i64>,
    /// Zones in the order the file holds them.
    zones: Vec<KeptZone>,
}

/// Whether one entry names a zone rather than a region.
/// What:
///     `fn is_zone_name(entry: &str) -> bool` answers true when the entry's last character is a lowercase ASCII letter.
///     Its sibling is the region branch that looks the entry up among kept zones.
/// Why:
///     Every region name ends in a digit and every zone name ends in a lowercase letter after its last hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZoneName(entry: string): boolean {
///   const last = entry.slice(-1);
///   return last >= 'a' && last <= 'z';
/// }
/// ```
pub(crate) fn is_zone_name(entry: &str) -> bool {
    // What: the entry's last character, or nothing for an empty entry.
    // Why:  only a lowercase ASCII last character makes it a zone name.
    //
    // In TS you'd write (pseudocode):
    // const last = entry.slice(-1);
    let last: Option<char> = entry.chars().last();
    return match last {
        // An entry ending in a lowercase letter is a zone name.
        Some(character) => character.is_ascii_lowercase(),
        // An empty entry names no zone.
        None => false,
    };
}

/// Read the zones one kept zone-list file holds.
/// What:
///     `fn read_kept_zone_list(path: &Path) -> Option<KeptZoneList>` reads and parses the file,
///     requires text `readAt`,
///     a non-empty `zones` list and text `name`,
///`region` and `status` in every zone,
///     and answers nothing when the file is missing,
///     unreadable,
///     not JSON or holds any record that fails a field check.
///     Its sibling is the freshness check on the read time.
/// Why:
///     Today's reader treats a broken or other-shape file as missing and asks Google Cloud again,
///so this reader hands the call over instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readKeptZoneList(path: string): Promise<KeptZoneList | undefined> { ... }
/// ```
fn read_kept_zone_list(path: &Path) -> Option<KeptZoneList> {
    // What: `fs::read` gives the file's bytes, or an error when it is absent or unreadable.
    // Why:  today's reader treats any read failure as holding no zone list.
    //
    // In TS you'd write (pseudocode):
    // let bytes;
    // try { bytes = await readFile(path); } catch { return undefined; }
    let bytes: Vec<u8> = fs::read(path).ok()?;
    // What: `String::from_utf8_lossy` decodes the bytes and replaces invalid sequences.
    // Why:  Node's `readFile(path, 'utf8')` does the same before `JSON.parse`.
    //
    // In TS you'd write (pseudocode):
    // const text = bytes.toString('utf8');
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    // What: `serde_json::from_str` parses the text into a JSON value, or an error for torn text.
    // Why:  a file that is not JSON holds no zone list.
    //
    // In TS you'd write (pseudocode):
    // let file;
    // try { file = JSON.parse(text); } catch { return undefined; }
    let file: Value = serde_json::from_str(text.as_str()).ok()?;
    // What: `.as_object()` borrows the top-level object's fields, or gives nothing for any other shape.
    // Why:  today's reader needs an object holding `readAt` and a `zones` array.
    //
    // In TS you'd write (pseudocode):
    // if (typeof file !== 'object' || file === null || Array.isArray(file)) return undefined;
    let top = file.as_object()?;
    // What: `.get("readAt").and_then(Value::as_str)` requires text read time.
    // Why:  the list's age is judged from it.
    //
    // In TS you'd write (pseudocode):
    // const readAt = file.readAt; if (typeof readAt !== 'string') return undefined;
    let read_at: &str = top.get("readAt").and_then(Value::as_str)?;
    // What: `.get("zones").and_then(Value::as_array)` requires a list of zone records.
    // Why:  every zone is checked and kept in file order.
    //
    // In TS you'd write (pseudocode):
    // const zones = file.zones; if (!Array.isArray(zones)) return undefined;
    let zones_value = top.get("zones").and_then(Value::as_array)?;
    // What: `zones_value.is_empty()` checks the list holds at least one zone.
    // Why:  today's reader reads an empty kept list as damaged.
    //
    // In TS you'd write (pseudocode):
    // if (zones.length === 0) return undefined;
    if zones_value.is_empty() {
        return None;
    }
    // What: `Vec::with_capacity` leaves room for one entry per zone record.
    // Why:  every zone is kept in file order.
    //
    // In TS you'd write (pseudocode):
    // const zones = [];
    let mut zones: Vec<KeptZone> = Vec::with_capacity(zones_value.len());
    for zone_value in zones_value {
        // What: `zone_value.as_object()?` requires one zone to be a JSON object.
        // Why:  one bad zone makes today's reader throw the whole file away.
        //
        // In TS you'd write (pseudocode):
        // if (typeof zone !== 'object' || zone === null || Array.isArray(zone)) return undefined;
        let object = zone_value.as_object()?;
        // What: the required text fields of one zone.
        // Why:  today's `isKeptZone` accepts exactly these fields' shapes.
        //
        // In TS you'd write (pseudocode):
        // if (typeof zone.name !== 'string' || typeof zone.region !== 'string' || typeof zone.status !== 'string') return undefined;
        let name: &str = object.get("name").and_then(Value::as_str)?;
        let region: &str = object.get("region").and_then(Value::as_str)?;
        object.get("status").and_then(Value::as_str)?;
        zones.push(KeptZone {
            name: name.to_owned(),
            region: region.to_owned(),
        });
    }
    return Some(KeptZoneList {
        read_at_ms: parse_moment(read_at),
        zones,
    });
}

/// Read this project's kept zone list when it is fresh.
/// What:
///     `pub(crate) fn read_fresh_kept_zones(dir: &Path, project: &str, now_ms: i64) -> Option<Vec<KeptZone>>`
///     builds the file path,
///     reads and validates the list,
///     and answers its zones only when the list is fresh.
///     Its sibling is the selection that uses those zones.
/// Why:
///     A missing,
///     damaged,
///     wrong-shape or stale list makes today's program ask Google Cloud and write the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFreshKeptZones({ dir, project, now }) {
///   const kept = await readKeptZoneList(keptZonesPath({ dir, project }));
///   return kept !== NO_KEPT_ZONE_LIST && isKeptZoneListFresh({ kept, now }) ? kept.zones : undefined;
/// }
/// ```
pub(crate) fn read_fresh_kept_zones(
    dir: &Path,
    project: &str,
    now_ms: i64,
) -> Option<Vec<KeptZone>> {
    // What: the path of this project's kept zone list.
    // Why:  it stands beside the kept machine types under its own stem and shape.
    //
    // In TS you'd write (pseudocode):
    // const path = keptZonesPath({ dir, project });
    let path: PathBuf = kept_answer_path(dir, project, KEPT_ZONES_SHAPE, KEPT_ZONES_FILE_STEM);
    // What: `?` returns nothing when the file is missing,
    // damaged or of another shape.
    // Why:  today's program asks Google Cloud in those cases.
    //
    // In TS you'd write (pseudocode):
    // const kept = await readKeptZoneList(path); if (kept === NO_KEPT_ZONE_LIST) return undefined;
    let kept: KeptZoneList = read_kept_zone_list(path.as_path())?;
    if !kept_answer_is_fresh(kept.read_at_ms, now_ms) {
        return None;
    }
    return Some(kept.zones);
}

/// Select the ordered zone names from the entries and the known zones.
/// What:
///     `pub(crate) fn selected_zones_from_entries(entries: &[String], known_zones: &[KeptZone]) -> Result<Vec<String>, String>`
///     answers every zone when no entry names any,
///     keeps zone entries in order,
///     expands a region entry to its kept zones in file order,
///     removes repeats
///     and refuses an empty result or a region that holds no zone.
///     Its sibling is the reading that hands the kept zones in.
/// Why:
///     The listing prints zones in today's order and refuses an unknown region in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedZones({ entries, knownZones }): string[] { ... }
/// ```
pub(crate) fn selected_zones_from_entries(
    entries: &[String],
    known_zones: &[KeptZone],
) -> Result<Vec<String>, String> {
    if entries.is_empty() {
        if known_zones.is_empty() {
            return Err(String::from(
                "Google Cloud listed no zone in this project: name zones or regions with --location or MVM_GCLOUD_ZONES",
            ));
        }
        // What: `Vec::with_capacity` leaves room for one name per known zone.
        // Why:  every known zone is returned in the order the list holds them.
        //
        // In TS you'd write (pseudocode):
        // const allZones = knownZones;
        let mut zones: Vec<String> = Vec::with_capacity(known_zones.len());
        for zone in known_zones {
            zones.push(zone.name.clone());
        }
        return Ok(zones);
    }
    // What: `Vec::new()` starts the ordered unique zone names.
    // Why:  a repeated entry appears once, where it was first named.
    //
    // In TS you'd write (pseudocode):
    // const zones = [];
    let mut zones: Vec<String> = Vec::new();
    for entry in entries {
        if is_zone_name(entry.as_str()) {
            if !zones.contains(entry) {
                zones.push(entry.clone());
            }
            continue;
        }
        // What: whether any kept zone belongs to this region.
        // Why:  a named region holding no zone is refused.
        //
        // In TS you'd write (pseudocode):
        // let found = false;
        let mut found: bool = false;
        for zone in known_zones {
            if zone.region == entry.as_str() {
                found = true;
                if !zones.contains(&zone.name) {
                    zones.push(zone.name.clone());
                }
            }
        }
        if !found {
            return Err(format!("no Google Cloud zone is in region \"{entry}\""));
        }
    }
    if zones.is_empty() {
        return Err(String::from(
            "no Google Cloud zone was selected: name zones or regions with --location or MVM_GCLOUD_ZONES",
        ));
    }
    return Ok(zones);
}
