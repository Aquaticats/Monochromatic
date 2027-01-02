//! What:
//!     Chooses the machine types a listing prints from the kept file when it covers every wanted type.
//! Why:
//!     The size columns come from the young kept file without asking Google Cloud when it answers every pair.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/kept-machine-types.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The cache folder holding the kept file comes from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the machine-type record the listing uses.
/// What:
///     `GcloudMachineType` holds a type's name,
/// zone,
/// sizes.
///     Its sibling is the kept file's record,
/// which carries the same fields.
/// Why:
///     Converting kept records gives the size map one type to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudMachineType } from './types.ts';
/// ```
use crate::gcloud::gcloud_list_reading::GcloudMachineType;

/// Import the cache folder and clock that name and judge the kept file.
/// What:
///     `cache_dir` answers the account's mvm cache folder and `system_clock_ms` the current moment.
///     Their sibling is today's `CACHE_DIR` and `new Date()`.
/// Why:
///     The kept file sits under the cache folder and its age is judged against now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CACHE_DIR } from '../../config.ts';
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::{
    cache_dir_for,
    system_clock_ms,
};

/// Import the kept folder and shape names.
/// What:
///     `KEPT_MACHINE_TYPES_DIR_NAME` names the folder under the cache and `KEPT_SHAPE` the file shape.
///     Their sibling is the kept file's name stem.
/// Why:
///     The kept file is named by the same folder and shape today's writer uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEPT_SHAPE } from './kept-machine-types-file.ts';
/// ```
use crate::gcloud::gcloud_sizes_settings::{
    KEPT_MACHINE_TYPES_DIR_NAME,
    KEPT_SHAPE,
};

/// Import the kept machine-types file reader.
/// What:
///     `read_kept_zones` reads every zone record,
/// `kept_answer_path` names the file,
///     `kept_answer_is_fresh` judges a zone's age and `KeptZone` holds its types.
///     Their sibling is the writer today's program keeps.
/// Why:
///     A young kept file can answer the listing's size columns without a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keptPath, readKeptZones, isFresh } from './kept-machine-types-file.ts';
/// ```
use crate::files_and_records_of_this_computer::kept_machine_types_file::{
    KeptZone,
    kept_answer_is_fresh,
    kept_answer_path,
    read_kept_zones,
};

/// Convert one kept machine type record to the listing's type record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fromKept = (type) => ({ name: type.name, zone: type.zone, vcpus: type.vcpus, memoryGiB: type.memoryGiB });
/// ```
fn from_kept_type(
    kept: &crate::files_and_records_of_this_computer::kept_machine_types_file::KeptMachineType
) -> GcloudMachineType {
    return GcloudMachineType {
        name: kept.name.clone(),
        zone: kept.zone.clone(),
        vcpus: kept.vcpus,
        memory_gib: kept.memory_gib,
    };
}

/// Read the wanted machine types from the kept file when it covers every wanted type.
/// What:
///     `pub(crate) fn kept_types_for_wanted(project, wanted, zones) -> Option<Vec<GcloudMachineType>>`
///     answers every young kept type whose name is wanted when every searched zone is young
///     and every wanted type and zone pair stands in one,
///     and nothing otherwise.
///     Its sibling is today's `gcloudMachineTypes` kept-file branch.
/// Why:
///     A young kept file answers the size columns without asking Google Cloud.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptTypesForWanted({ project, wanted, zones }) { ... }
/// ```
pub(crate) fn kept_types_for_wanted(
    who: &WhoAsked,
    project: &str,
    wanted: &[(String, String)],
    zones: &[String],
) -> Option<Vec<GcloudMachineType>> {
    let cache: std::path::PathBuf = cache_dir_for(who)?;
    let kept_dir: std::path::PathBuf = cache.join(KEPT_MACHINE_TYPES_DIR_NAME);
    let kept_path: std::path::PathBuf =
        kept_answer_path(kept_dir.as_path(), project, KEPT_SHAPE, "");
    let kept: std::collections::BTreeMap<String, KeptZone> = read_kept_zones(kept_path.as_path())?;
    let now_ms: i64 = system_clock_ms();
    // What: the kept zones of the searched zones that are young enough.
    // Why:  a zone without a young answer makes the kept file insufficient.
    let mut young: Vec<&KeptZone> = Vec::with_capacity(zones.len());
    for zone in zones {
        let answer = kept.get(zone.as_str())?;
        if !kept_answer_is_fresh(answer.read_at_ms, now_ms) {
            return None;
        }
        young.push(answer);
    }
    // What: the wanted type names, each once, in wanted order.
    // Why:  today's known records keep any type whose name is wanted.
    let mut names: Vec<String> = Vec::new();
    for (name, _zone) in wanted {
        if !names.iter().any(|known| {
            return known == name;
        }) {
            names.push(name.clone());
        }
    }
    // What: the known wanted types in zone order and type order.
    // Why:  the size map reads these records.
    let mut known: Vec<GcloudMachineType> = Vec::new();
    for answer in young {
        for kept_type in answer.types.as_slice() {
            if names.iter().any(|name| {
                return name == kept_type.name.as_str();
            }) {
                known.push(from_kept_type(kept_type));
            }
        }
    }
    // What: whether every wanted name and zone pair stands in the known records.
    // Why:  a missing pair sends today's program to Google Cloud for the machine types.
    let covered: bool = wanted.iter().all(|(name, zone)| {
        return known.iter().any(|entry| {
            return entry.name == *name && entry.zone == *zone;
        });
    });
    if !covered {
        return None;
    }
    return Some(known);
}
