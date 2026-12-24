//! Window binding for the folder write Settings line (D147).
//!
//! What:
//! `wire` registers the Settings line's Learn more callback on the window,
//! which hands the release-pinned help address to the opener it is given.
//! Why:
//! the notification itself is posted by the system and nothing is drawn in the window for it;
//! Settings keeps this one line with its link for as long as the folder cannot be written.

/// What:
/// `SharedString` is the reference-counted UTF-8 string that Slint hands to a callback.
/// Why:
/// the Learn more callback receives the help address as a `SharedString`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedString = string;
/// ```
use slint::SharedString;

/// Imports the window whose callback is wired.
use crate::AppWindow;

/// What:
/// `wire` registers the Settings line's Learn more callback on the window.
/// `impl Fn(&str) + 'static` is any function that takes a borrowed text and holds nothing that could end before it does.
/// Why:
/// the app passes the desktop's opener and a window test passes one that only records,
/// so no test starts a browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wire(app: AppWindow, openHelp: (url: string) => void): void { app.onFolderWriteNoticeLearnMore(openHelp); }
/// ```
pub(crate) fn wire(
    app: &AppWindow,
    open_help: impl Fn(&str) + 'static,
) {
    // What:     `move |url: SharedString|` is a closure that takes `open_help` along; `&url` lends the text.
    // Why:      the line is drawn inside Settings and hands its link out through this callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.onFolderWriteNoticeLearnMore((url) => openHelp(url));
    // ```
    app.on_folder_write_notice_learn_more(move |url: SharedString| {
        tracing::info!(url = %url, "folder write Settings line Learn more opens the help page");
        open_help(&url);
    });
}
