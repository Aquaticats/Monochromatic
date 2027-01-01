//! The open folder's part of the screen state:
//! its name,
//! whether it is being read,
//! away,
//! denied or ambiguous,
//! and the Settings line for a folder write notice.

/// Import the window whose folder fields are written.
/// What:
///     `AppWindow` is the window Slint generates.
/// Why:
///     the heading and the Settings line are properties on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from "./app_window";
/// ```
use crate::AppWindow;
/// Import what redraws the screen and reaches its state.
/// What:
///     `project` redraws from the state;
///     `write_screen` borrows the state to change it.
/// Why:
///     each folder message is stored and then drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { project, writeScreen } from "./ui_screen";
/// ```
use crate::ui_screen::{
    project,
    write_screen,
};
/// Import the folder write notice view.
/// What:
///     `FolderWriteNoticeView` holds the Settings line and help address of one notice.
/// Why:
///     the window copies both strings from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderWriteNoticeView } from "music-player/folder_write_notice";
/// ```
use music_player::folder_write_notice::FolderWriteNoticeView;

/// Show the opened folder's name and cancel a pending file-details look.
/// Why:
/// the heading names the folder just opened,
/// and the old dialog no longer belongs to the screen.
pub(super) fn show_source_root(
    app: &AppWindow,
    name: &Option<String>,
) {
    crate::ui_file_details::cancel_pending();
    {
        let mut state = write_screen();
        state.set_source_root_name(name.clone());
    }
    project(app);
}

/// Show the folder the player waits for,
/// and whether its drive answered that it is away.
/// Why:
/// the empty window says which folder it waits for.
pub(super) fn show_folder_away(
    app: &AppWindow,
    name: &str,
    answering: bool,
) {
    {
        let mut state = write_screen();
        state.reading = false;
        state.set_source_root_name(Some(name.to_string()));
        // `Some(...)` is the present value of an `Option`.
        state.folder_away = Some(answering);
    }
    project(app);
}

/// Show a folder by its name when it is denied or two mounted folders fit it equally.
/// Why:
/// the window words each refusal with its own message.
pub(super) fn show_folder_denied_or_two_fit(
    app: &AppWindow,
    name: &str,
    two_fit: bool,
) {
    {
        let mut state = write_screen();
        state.reading = false;
        state.set_source_root_name(Some(name.to_string()));
        state.folder_two_fit = two_fit;
        state.folder_denied = !two_fit;
    }
    project(app);
}

/// Show the folder that is now being read.
/// Why:
/// the heading names it while the walk runs,
/// and a pending file-details look is cancelled.
pub(super) fn show_reading(
    app: &AppWindow,
    name: &str,
) {
    crate::ui_file_details::cancel_pending();
    tracing::info!(name = %name, "the folder is being read");
    {
        let mut state = write_screen();
        state.walked = false;
        state.reading = true;
        state.set_source_root_name(Some(name.to_string()));
    }
    project(app);
}

/// Put a folder write notice's Settings line and help address on the window,
/// or clear both when no notice stands.
/// Why:
/// the Settings page shows the line and opens the help page while the notice lasts.
pub(super) fn apply_folder_write_notice(
    app: &AppWindow,
    view: Option<&FolderWriteNoticeView>,
) {
    match view {
        Some(notice) => {
            app.set_folder_write_notice_settings_line(slint::SharedString::from(
                notice.settings_line.as_str(),
            ));
            app.set_folder_write_notice_help_url(slint::SharedString::from(
                notice.help_url.as_str(),
            ));
        }
        None => {
            app.set_folder_write_notice_settings_line(slint::SharedString::from(""));
            app.set_folder_write_notice_help_url(slint::SharedString::from(""));
        }
    }
}
