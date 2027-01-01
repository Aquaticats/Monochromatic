//! The mark of the playing song in the Search results.
//!
//! What:
//! `project_playback` moves the mark when another song starts,
//! when the song pauses,
//! and when the library is read again,
//! and changes only the rows whose mark differs.
//! Why:
//! Search can stay open beside the player,
//! so its list has to say what plays now and not what played when it was filled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function projectPlayback(): void { ... }
//! ```

/// Imports the rows model that the window draws,
/// kept by the module that fills it.
use super::ROWS;
/// Imports the screen state,
/// which knows the current song and the rows shown last.
use crate::ui_screen::write_screen;
/// Imports the result type and kind,
/// to find the result of the current song.
use search_core::search_results::{
    SearchResult,
    SearchResultKind,
};
/// Imports the model trait,
/// whose functions read and replace one row.
use slint::Model;

/// What:
/// `current_result_row` gives the row whose result names the current track,
/// or none when the current song has no result row.
/// Why:
/// a library read again can give the song a new number while the shown results still hold the old one,
/// so the song is recognized by its library name first and its number breaks a tie.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentResultRow(results, currentIndex, currentName, names): number | undefined { ... }
/// ```
fn current_result_row(
    results: &[SearchResult],
    current_index: Option<usize>,
    current_name: &str,
    names: &[String],
) -> Option<usize> {
    // The `?` operator returns `None` from this function at once when no song is current.
    let index: usize = current_index?;
    // A walked list can set the index before a name arrives; the name tells songs apart after renumbering.
    let name: &str = if current_name.is_empty() {
        names.get(index).map(String::as_str).unwrap_or("")
    } else {
        current_name
    };
    // An empty name cannot match a result.
    if name.is_empty() {
        return None;
    }
    // Remember the first row with the same name in case no row has the same number too.
    let mut by_name: Option<usize> = None;
    for (position, result) in results.iter().enumerate() {
        // A folder result never names a track.
        if result.kind != SearchResultKind::Track {
            continue;
        }
        // A different library name is a different song.
        if result.name_in_library != name {
            continue;
        }
        // The same number and name is the current song even when duplicate names exist.
        if result.index_in_library == Some(index) {
            return Some(position);
        }
        if by_name.is_none() {
            by_name = Some(position);
        }
    }
    return by_name;
}

/// What:
/// `project_playback` updates the Search rows whose current or playing flag changed.
/// Why:
/// a song change or a play/pause message must move the bar,
/// the soft fill and the spoken state without rebuilding the list,
/// moving its scroll or ring,
/// or touching the keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function projectPlayback(app: AppWindow): void {
///   if (route !== Search) return;
///   const row = currentResultRow(results, currentIndex, trackName, names);
///   for each row position changed: setRowData(position, { ...row, current, playing });
/// }
/// ```
pub(crate) fn project_playback() {
    // Collect the changed positions and release the state borrow before touching the window.
    let changed: Vec<(usize, bool, bool)> = {
        // Borrow the screen state to change the rows it remembers.
        let mut state = write_screen();
        // Leave other pages untouched; no visible Search row needs an update unless Search is open with rows.
        if state.route != crate::ui_screen_view::Route::Search || state.search_ui.rows.is_empty() {
            return;
        }
        // The row that should carry the mark now.
        let desired: Option<usize> = current_result_row(
            &state.search_ui.results,
            state.current_index,
            state.track_name.as_str(),
            state.names.as_slice(),
        );
        // Whether the current song plays now.
        let playing: bool = state.playing;
        // A result and its row share one position.
        let result_count: usize = state.search_ui.results.len();
        // At most the row that stops and the row that starts change.
        let mut changes: Vec<(usize, bool, bool)> = Vec::with_capacity(2);
        for (position, row) in state.search_ui.rows.iter_mut().enumerate() {
            // A row beyond the results has no song to mark.
            if position >= result_count {
                break;
            }
            // Only the current result carries both flags.
            let current: bool = desired == Some(position);
            let row_playing: bool = current && playing;
            if row.current != current || row.playing != row_playing {
                row.current = current;
                row.playing = row_playing;
                changes.push((position, current, row_playing));
            }
        }
        changes
    };
    // Nothing changed means no model access is needed.
    if changed.is_empty() {
        return;
    }
    // Take the installed rows model that the window draws.
    let Some(model) = ROWS.with(std::cell::RefCell::clone).into_inner() else {
        tracing::warn!("the Search rows model was not installed");
        return;
    };
    for (position, current, playing) in changed {
        // Read the model row before changing its two flags.
        let Some(mut row) = model.row_data(position) else {
            continue;
        };
        if row.current == current && row.playing == playing {
            continue;
        }
        row.current = current;
        row.playing = playing;
        model.set_row_data(position, row);
    }
}
