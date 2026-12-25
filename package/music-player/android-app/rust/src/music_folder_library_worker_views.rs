//! Opening answers and look answers copied into the opened folder's view.
//!
//! What:
//! these helpers filter launch entries,
//! levels,
//! touched rows and kept record paths to the opened folder and strip its cache-root prefix.
//! Why:
//! the worker module stays under the file line limit while every answer uses one prefix rule.

/// Import the library type.
use truepeak_core::music_folder_library::MusicFolderLibrary;
/// Import the launch entry shape.
use truepeak_core::facts_of_a_library::LaunchEntry;
/// Import the level shape,
/// which only the tests' copy of the opening's levels names.
#[cfg(test)]
use truepeak_core::facts_of_a_library::Level;
/// A sorted set of paths
/// (its sibling `HashSet` has no order),
/// the shape the owner collects touched tracks in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set.
/// ```
use std::collections::BTreeSet;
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
    // What:     `match` gives the saved place when the library has one,
    //           and then keeps it only when `to_opened_path` finds it inside the opened folder.
    // Why:      A place outside the opened folder is left out, as optional chaining would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = library.lastListeningState();
    // const path = state && toOpenedPath(openedPrefix, state.path);
    // const lastPlace = path && { path, positionSecs: state.positionSecs, writtenAtNanos: state.writtenAtNanos };
    // ```
    let last_place: Option<ListeningState> = match library.last_listening_state() {
        Some(state) => match to_opened_path(opened_prefix, &state.path) {
            Some(path) => Some(ListeningState {
                path,
                position_secs: state.position_secs,
                written_at_nanos: state.written_at_nanos,
            }),
            None => None,
        },
        None => None,
    };
    return OpenSummary {
        launch_list: opened_entries(opened_prefix, &library.launch_list()).into(),
        more_follows: false,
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
                size: entry.size,
                time_nanos: entry.time_nanos,
                duration_secs: entry.duration_secs,
                level: entry.level,
            });
        }
    }
    return out;
}

/// Filter and strip level paths to the opened folder.
#[cfg(test)]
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

/// Filter and strip paths to the opened folder.
/// `impl Iterator` takes any sequence of borrowed paths,
/// as TS's `Iterable<Uint8Array>`.
pub(crate) fn opened_paths<'a>(
    opened_prefix: &[u8],
    paths: impl Iterator<Item = &'a Vec<u8>>,
) -> Vec<Vec<u8>> {
    // What:     `for` visits each path and keeps the ones `to_opened_path` turns into a path below the opened folder.
    // Why:      A path outside the opened folder is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = [];
    // for (const path of paths) { const opened = toOpenedPath(openedPrefix, path); if (opened) out.push(opened); }
    // return out;
    // ```
    let mut out: Vec<Vec<u8>> = Vec::new();
    for path in paths {
        if let Some(opened) = to_opened_path(opened_prefix, path) {
            out.push(opened);
        }
    }
    return out;
}

/// The rows of the touched tracks,
/// named below the opened folder.
/// A track the list holds no longer gets a row with nothing in it,
/// which tells the app that what it knew about the track no longer counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedRows(prefix: Uint8Array, library: Library, touched: Set<Uint8Array>): LaunchEntry[]
/// ```
pub(crate) fn opened_rows(
    opened_prefix: &[u8],
    library: &MusicFolderLibrary,
    touched: &BTreeSet<Vec<u8>>,
) -> Vec<LaunchEntry> {
    let mut out: Vec<LaunchEntry> = Vec::with_capacity(touched.len());
    for path in touched {
        // `let ... else` leaves this turn for a track outside the opened folder, which the app knows nothing of.
        let Some(opened) = to_opened_path(opened_prefix, path) else {
            continue;
        };
        // `match` takes the lookup apart: `Some` for a track the list holds, `None` for one that left it.
        let row: LaunchEntry = match library.launch_entry(path) {
            Some(entry) => LaunchEntry {
                path: opened,
                size: entry.size,
                time_nanos: entry.time_nanos,
                duration_secs: entry.duration_secs,
                level: entry.level,
            },
            None => LaunchEntry {
                path: opened,
                size: 0,
                time_nanos: 0,
                duration_secs: None,
                level: None,
            },
        };
        out.push(row);
    }
    return out;
}
