//! What:
//!     Finds the folders,
//!     project id and zones the Google Cloud sizes listing reads from.
//! Why:
//!     The kept machine-types file is named by the project digest and its zone answers are looked up by name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{config,zones}.ts and gcloud-configuration.ts
//! ```

/// Import the environment reader for the variables today's program reads.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     Project,
///zones and folders come from the same variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The kept folders sit under the account's cache folder and gcloud's configuration folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import the fixed variable names and folder names this module reads.
/// What:
///     These constants name the environment variables and folders the listing uses.
///     Their sibling is the config module's string literals,
///which today's program writes where it reads them.
/// Why:
///     One declaration keeps every reader of a variable using the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GCLOUD_CONFIG_ENV } from './config.ts';
/// ```
use crate::gcloud::gcloud_sizes_settings::GCLOUD_ZONES_ENV;

/// Import the kept zone list reader and zone selector.
/// What:
///     `is_zone_name` tells a zone entry from a region entry,
///     `read_fresh_kept_zones` answers a fresh kept zone list,
///     and `selected_zones_from_entries` orders and expands the chosen zones.
///     Their sibling is the parse of the entry text into separate entries.
/// Why:
///     The sizes listing answers regions and the default zone set from the kept zone list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isZoneName, readFreshKeptZones, selectedZones } from './kept-zones-file.ts';
/// ```
use crate::gcloud::kept_zones_file::{
    is_zone_name,
    read_fresh_kept_zones,
    selected_zones_from_entries,
};

//region Folders, project and zones

/// Read the zone entries a caller named through `--location` or `MVM_GCLOUD_ZONES`,
/// and answer the ordered unique zones,
/// or nothing when today's program would have to ask gcloud for the zone listing.
/// What:
///     `fn selected_zones(location: Option<&str>, kept_dir: &Path, project: &str, now_ms: i64)`
///     parses the location text first and the variable when it names nothing,
///     uses the kept zone list when no entry names any or one names a region,
///     hands over when that list is missing,
///     damaged,
///     of another shape,
///     from the future or stale,
///     and otherwise selects the ordered zones or today's refusal.
///     Its sibling is today's `keptGcloudZones`.
/// Why:
///     A fresh kept zone list answers a region or the default zone set without a provider request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function keptGcloudZones({ location, project }) { ... }
/// ```
pub(crate) fn selected_zones(
    location: Option<&str>,
    kept_dir: &Path,
    project: &str,
    now_ms: i64,
) -> Result<Option<Vec<String>>, String> {
    let mut entries: Vec<String> = Vec::new();
    if let Some(location_text) = location {
        entries = parse_zone_list(location_text);
    }
    if entries.is_empty() {
        let env_zones: String = env::var(GCLOUD_ZONES_ENV).unwrap_or_default();
        entries = parse_zone_list(env_zones.as_str());
    }
    // What: whether selecting zones needs the zone list: when no entry names any, or one names a region.
    // Why:  only zone entries can be kept without the kept zone list.
    //
    // In TS you'd write (pseudocode):
    // const needsList = entries.length === 0 || entries.some((entry) => !isZoneName(entry));
    let mut needs_list: bool = entries.is_empty();
    for entry in entries.as_slice() {
        if !is_zone_name(entry.as_str()) {
            needs_list = true;
        }
    }
    if !needs_list {
        // What: `?` unwraps the selection's success or returns its refusal.
        // Why:  a zone-only entry list needs no kept file and cannot refuse except when empty.
        //
        // In TS you'd write (pseudocode):
        // return selectedZones({ entries, knownZones: [] });
        return Ok(Some(selected_zones_from_entries(entries.as_slice(), &[])?));
    }
    // What: the fresh kept zones of this project, or nothing when the list is unusable.
    // Why:  a missing, damaged or stale list makes today's program ask Google Cloud and keep it.
    //
    // In TS you'd write (pseudocode):
    // const keptZones = await readFreshKeptZones({ dir: keptDir, project, now });
    let Some(kept_zones) = read_fresh_kept_zones(kept_dir, project, now_ms) else {
        return Ok(None);
    };
    return Ok(Some(selected_zones_from_entries(
        entries.as_slice(),
        kept_zones.as_slice(),
    )?));
}

/// Split one zone-list text into its non-empty entries.
/// What:
///     `fn parse_zone_list(raw: &str) -> Vec<String>` splits on commas and ASCII whitespace,
///     keeping every run of other characters as one entry in order.
///     Its sibling is the selection that filters the entries for zone names.
/// Why:
///     Today's `MVM_GCLOUD_ZONES` and `--location` text are comma- or whitespace-separated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGcloudZoneList(raw: string): string[] { ... }
/// ```
pub(crate) fn parse_zone_list(raw: &str) -> Vec<String> {
    if raw.trim().is_empty() {
        return Vec::new();
    }
    // What: `Vec::new()` starts the entries collected so far.
    // Why:  each run of non-separating characters becomes one entry.
    //
    // In TS you'd write (pseudocode):
    // const entries = [];
    let mut entries: Vec<String> = Vec::new();
    // What: the entry being collected, empty while standing on a separator.
    // Why:  a run closes at the next separator or at the end of the text.
    //
    // In TS you'd write (pseudocode):
    // let entry = '';
    let mut entry: String = String::new();
    for character in raw.chars() {
        let is_separator: bool = character == ','
            || character == ' '
            || character == '\t'
            || character == '\n'
            || character == '\r';
        if is_separator {
            if !entry.is_empty() {
                entries.push(std::mem::take(&mut entry));
            }
            continue;
        }
        entry.push(character);
    }
    if !entry.is_empty() {
        entries.push(entry);
    }
    return entries;
}

//endregion Folders, project and zones
