//! What the window does when the open folder or its drive goes away while the player runs

/// Import the window type.
/// What:
///     `AppWindow` is the window generated from the `.slint` files.
/// Why:
///     The notice and the line under the title are set on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from './main';
/// ```
use crate::AppWindow;
/// Import what the engine tells the window.
/// What:
///     `Update` is the message from the engine.
/// Why:
///     Three of its kinds are answered here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from './command';
/// ```
use music_player::command::Update;

/// Apply one of the updates about a folder that went away.
/// The list,
/// its lengths and its peaks stay as they are;
/// only the line under the title changes (D150).
/// What the person just did is answered in the window (D148).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apply(app: AppWindow, update: Update): void
/// ```
pub(crate) fn apply(
    app: &AppWindow,
    update: &Update,
) {
    // What:     `match` picks the arm by the update's kind, like a `switch` on a tag.
    // Why:      Each of the three does its own thing.
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (update.kind) { ... }
    // ```
    match update {
        Update::FolderGone {
            name,
            ejected,
        } => {
            crate::ui_screen::project(app);
            // The line under the title says what is so, however the folder went (D150).
            app.set_folder_missing(true);
            // A person who pressed eject needs no message about it.
            if !ejected {
                crate::ui_system_notices::folder_gone(name);
            }
        }
        Update::FolderBack => {
            {
                let mut state = crate::ui_screen::write_screen();
                state.folder_away = None;
            }
            crate::ui_screen::project(app);
            crate::ui_system_notices::folder_back(app);
        }
        Update::TapFolderGone {
            name,
        } => {
            crate::ui_overlays::show_notice(app, &crate::ui_notices::folder_away_message(name));
        }
        // A refused watch came about by itself, so it is a lasting system notification (D148),
        // and nothing is drawn in the window.
        Update::FolderWatchRefused {
            name,
            refused,
        } => {
            if *refused {
                crate::ui_system_notices::folder_not_watched(name);
            } else {
                crate::ui_system_notices::folder_watched_again();
            }
        }
        // `_` is every other kind, which the caller never hands over.
        _ => {}
    }
}
