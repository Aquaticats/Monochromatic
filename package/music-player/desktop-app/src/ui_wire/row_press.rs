//! What a press on a shown row sends to the engine,
//! and the page on screen as the engine is told it.
//! The engine's list can be newer than the one the row was drawn from,
//! so a press names the song and a page is named by its identity.

/// Imports the command the press sends.
use music_player::command::Command;
/// Imports the row activation rule.
use music_player::row_activation::{
    RowActivation,
    row_activation_for,
};

/// Imports the host through which actions leave the window.
use crate::ui_host::Host;
/// Imports the read access to the screen state.
use crate::ui_screen::read_screen;

/// What:
/// `play_row` handles a click,
/// a tap or Enter on a track row and the activation of a Search result that names a track:
/// the selected row toggles play and pause,
/// any other row becomes the selected row and stays paused,
/// or also starts at once when Auto-play on select is on.
/// Why:
/// the user's rule (D124) is that selecting and playing are separate intents;
/// `SelectIndex` loads paused and pauses whatever was playing,
/// and only a second click on the now-selected row starts it,
/// so no double-click detection is needed.
/// D129 lets the user ask for the old behavior,
/// where the selection also starts the track.
/// A selected row
/// that was restored and never loaded,
/// or whose load failed,
/// starts or retries through the same toggle as the Play button;
/// a row whose file cannot be opened stays the selected row (D128) with the setting on or off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const playRow = (index: number) => send(rowActivationFor(autoPlayOnSelect, current === index), index);
/// ```
pub(crate) fn play_row(
    engine: &dyn Host,
    index: usize,
) {
    let (current, auto_play_on_select, shown) = {
        let state = read_screen();
        (
            state.current_index,
            state.auto_play_on_select,
            state.paths.get(index).cloned(),
        )
    };
    // The song the row shows, taken now: the row number alone names another one once the engine has a new list.
    let Some(path) = shown else {
        tracing::debug!(row = index, "a press on a row that shows no song");
        return;
    };
    send_row_activation(
        engine,
        index,
        path,
        row_activation_for(auto_play_on_select, current == Some(index)),
    );
}

/// What:
/// `play_row_now` is the explicit Play item of the track menu:
/// the selected row toggles play and pause,
/// any other row is selected and starts at once,
/// whatever Auto-play on select says.
/// Why:
/// a menu item named Play asks to hear that track,
/// unlike a click on a row or a Search result,
/// which only select it unless the user turned Auto-play on select on (D124,
/// D127,
/// D129).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const playRowNow = (index: number) => send(rowActivationFor(true, current === index), index);
/// ```
pub(crate) fn play_row_now(
    engine: &dyn Host,
    index: usize,
    path: &std::path::Path,
) {
    let is_current: bool = {
        let state = read_screen();
        let current: Option<&std::path::Path> = match state.current_index {
            Some(row) => state.paths.get(row).map(std::path::PathBuf::as_path),
            None => None,
        };
        current == Some(path)
    };
    send_row_activation(
        engine,
        index,
        path.to_path_buf(),
        row_activation_for(true, is_current),
    );
}

/// What:
/// `send_row_activation` maps what a row activation does to the engine commands that do it.
/// Why:
/// the row click,
/// Enter,
/// the Search result and the menu Play share the mapping,
/// so they cannot differ;
/// the engine gets the song's path with the row,
/// because its list can be newer than the one the row was drawn from.
fn send_row_activation(
    engine: &dyn Host,
    row: usize,
    path: std::path::PathBuf,
    activation: RowActivation,
) {
    crate::keystore_notices::note_track_picked();
    engine.send(Command::PressRow {
        row,
        path,
        activation,
    });
}

/// What:
/// `send_shown_page` tells the engine which folder page is on screen.
/// Why:
/// shuffle-this-page and in-order play from it,
/// and its identity means the same page in a list the window does not show yet.
pub(crate) fn send_shown_page(engine: &dyn Host) {
    let shown: Option<String> = read_screen().shown_page_identity();
    if let Some(identity) = shown {
        engine.send(Command::SelectPage(identity));
    }
}
