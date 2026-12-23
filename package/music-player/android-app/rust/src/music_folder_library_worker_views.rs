//! Opening answers and look answers copied into the opened folder's view.
//!
//! What:
//! these helpers filter launch entries,
//! levels and kept record paths to the opened folder and strip its cache-root prefix.
//! Why:
//! the worker module stays under the file line limit while every answer uses one prefix rule.

/// Import the library type.
use truepeak_core::music_folder_library::MusicFolderLibrary;
/// Import the opening answer for the test view.
#[cfg(test)]
use truepeak_core::music_folder_library::OpenAnswer;
/// Import the launch entry and level shapes.
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    Level,
};
/// Import the path translation between the opened folder and the cache root.
use crate::music_folder_paths::to_opened_path;
/// Import the worker's opening summary shape.
use super::music_folder_library_worker::OpenSummary;

/// Copy one opening answer into the opened folder's view.
#[cfg(test)]
pub(super) fn open_summary(
    answer: &OpenAnswer,
    opened_prefix: &[u8],
) -> OpenSummary {
    return OpenSummary {
        launch_list: opened_entries(opened_prefix, &answer.launch_list),
        levels: opened_levels(opened_prefix, answer.levels.clone()),
        damaged_start: answer.damaged_start,
        newer_format: answer.newer_format,
    };
}

/// Copy the library's current opening answer into the opened folder's view.
pub(super) fn open_summary_from_library(
    library: &MusicFolderLibrary,
    opened_prefix: &[u8],
) -> OpenSummary {
    return OpenSummary {
        launch_list: opened_entries(opened_prefix, &library.launch_list()),
        levels: opened_levels(opened_prefix, library.levels()),
        damaged_start: library.damaged_start(),
        newer_format: library.newer_format(),
    };
}

/// Filter and strip launch entries to the opened folder.
pub(super) fn opened_entries(
    opened_prefix: &[u8],
    entries: &[LaunchEntry],
) -> Vec<LaunchEntry> {
    let mut out: Vec<LaunchEntry> = Vec::new();
    for entry in entries {
        if let Some(path) = to_opened_path(opened_prefix, &entry.path) {
            out.push(LaunchEntry {
                path,
                duration_secs: entry.duration_secs,
                level: entry.level,
            });
        }
    }
    return out;
}

/// Filter and strip level paths to the opened folder.
pub(super) fn opened_levels(
    opened_prefix: &[u8],
    levels: Vec<(Vec<u8>, Level)>,
) -> Vec<(Vec<u8>, Level)> {
    let mut out: Vec<(Vec<u8>, Level)> = Vec::new();
    for (path, level) in levels {
        if let Some(opened) = to_opened_path(opened_prefix, &path) {
            out.push((opened, level));
        }
    }
    return out;
}

/// Filter and strip kept record paths to the opened folder.
pub(super) fn opened_fact_paths(
    opened_prefix: &[u8],
    facts: &[truepeak_core::appended_records::TrackFact],
) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    for fact in facts {
        if let Some(opened) = to_opened_path(opened_prefix, &fact.path) {
            out.push(opened);
        }
    }
    return out;
}
