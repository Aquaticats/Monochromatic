//! Window binding for the folder write Settings line (D147).
//!
//! What:
//! `wire` registers the Settings line's Learn more callback on the window,
//! and the callback hands the release-pinned help address to the host without opening anything itself.
//! Why:
//! the notification itself is posted by the system and nothing is drawn in the window for it;
//! Settings keeps this one line with its link for as long as the folder cannot be written.

/// Imports the cell type that records the address Learn more handed over.
use std::cell::RefCell;

/// Imports the shared string that carries the help address.
use slint::SharedString;

/// Imports the window whose callback is wired.
use crate::AppWindow;

thread_local! {
    /// What:
    /// the last help address the Learn more callback received.
    /// Why:
    /// the tests check that the address reaches the callback without opening anything.
    static LEARNED_URL: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What:
/// `wire` registers the Settings line's Learn more callback on the window.
/// Why:
/// Learn more records the address without opening it,
/// keeping opening the page outside this window callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wire(app: AppWindow): void { app.onFolderWriteNoticeLearnMore((url) => record(url)); }
/// ```
pub(crate) fn wire(app: &AppWindow) {
    // What:     `on_folder_write_notice_learn_more` registers the Settings line's handler.
    // Why:      the line is drawn inside Settings and hands its link out through this callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.onFolderWriteNoticeLearnMore((url) => { lastUrl = url.toString(); });
    // ```
    app.on_folder_write_notice_learn_more(move |url: SharedString| {
        tracing::info!(
            url = %url,
            "folder write Settings line Learn more handed the help address to its callback"
        );
        LEARNED_URL.with(|learned| {
            *learned.borrow_mut() = Some(url.to_string());
        });
    });
}

/// What:
/// `learned_url` gives the last help address Learn more handed to its callback.
/// Why:
/// the tests prove the Settings line received the release-pinned address without opening anything.
#[cfg(test)]
pub(crate) fn learned_url() -> Option<String> {
    return LEARNED_URL.with(|learned| return learned.borrow().clone());
}

/// What:
/// `reset_learned_url` forgets the recorded address.
/// Why:
/// each test starts from no recorded click.
#[cfg(test)]
pub(crate) fn reset_learned_url() {
    LEARNED_URL.with(|learned| {
        *learned.borrow_mut() = None;
    });
}
