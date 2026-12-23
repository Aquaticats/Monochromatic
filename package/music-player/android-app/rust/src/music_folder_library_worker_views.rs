//! Opening answers and look answers copied into the opened folder's view.
//!
//! What:
//! these helpers filter launch entries,
//! levels and kept record paths to the opened folder and strip its cache-root prefix.
//! Why:
//! the worker module stays under the file line limit while every answer uses one prefix rule.

/// Import the library type.
use truepeak_core::music_folder_library::MusicFolderLibrary;
/// Import the launch entry and level shapes.
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    Level,
};
/// Import the saved place shape.
use truepeak_core::appended_records::ListeningState;
/// Import the path translation between the opened folder and the cache root.
use crate::music_folder_paths::to_opened_path;
/// Import the opening summary shape.
use crate::music_folder_library_events::OpenSummary;

/// Copy the library's opening answer into the opened folder's view.
/// A saved place outside the opened folder is left out.
pub(crate) fn open_summary(
    library: &MusicFolderLibrary,
    opened_prefix: &[u8],
) -> OpenSummary {
    // What:     `and_then` is TS's `?.`: nothing stays nothing.
    let last_place: Option<ListeningState> = library.last_listening_state().and_then(|state| {
        let path: Vec<u8> = to_opened_path(opened_prefix, &state.path)?;
        return Some(ListeningState {
            path,
            position_secs: state.position_secs,
            written_at_nanos: state.written_at_nanos,
        });
    });
    return OpenSummary {
        launch_list: opened_entries(opened_prefix, &library.launch_list()),
        #[cfg(test)]
        levels: opened_levels(opened_prefix, library.levels()),
        last_place,
        damaged_start: library.damaged_start(),
        newer_format: library.newer_format(),
    };
}

/// Filter and strip launch entries to the opened folder.
pub(crate) fn opened_entries(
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
pub(crate) fn opened_levels(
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
pub(crate) fn opened_fact_paths(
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

/// The lengths the library holds,
/// named below the opened folder.
pub(crate) fn opened_lengths(
    opened_prefix: &[u8],
    library: &MusicFolderLibrary,
) -> Vec<(Vec<u8>, f64)> {
    // What:     `Vec::new()` is an empty growable list, TS's `[]`.
    let mut out: Vec<(Vec<u8>, f64)> = Vec::new();
    for entry in opened_entries(opened_prefix, &library.launch_list()) {
        // What:     `if let Some(..)` runs only for an entry that has a length.
        if let Some(seconds) = entry.duration_secs {
            out.push((entry.path, seconds));
        }
    }
    return out;
}
