//! Window binding for the folder write Settings line (D147).
//!
//! What:
//! `wire` registers the Settings line's Learn more callback on the window,
//! and `record_learned_url` hands the release-pinned help address to the host without opening anything itself.
//! Why:
//! the notification itself is posted by the system and nothing is drawn in the window for it;
//! Settings keeps this one line with its link for as long as the folder cannot be written.

/// What:
/// `Mutex` guards the last help address the callback received.
/// Why:
/// the window callback and the tests read and reset this one value from their own threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // single-threaded JS needs no lock; no import is needed.
/// ```
use std::sync::Mutex;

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
/// `LEARNED_URL` holds the last help address the Learn more callback received.
/// Why:
/// the tests check that the address reaches the callback without opening anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let learnedUrl: string | undefined;
/// ```
static LEARNED_URL: Mutex<Option<String>> = Mutex::new(None);

/// What:
/// `record_learned_url` stores the help address the Settings line handed over.
/// Why:
/// the Slint callback receives one value and this named handler keeps it for the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordLearnedUrl(url: string): void { learnedUrl = url; }
/// ```
fn record_learned_url(url: SharedString) {
    tracing::info!(
        url = %url,
        "folder write Settings line Learn more handed the help address to its callback"
    );
    // What:     `LEARNED_URL.lock()` takes the lock around the stored value.
    // Why:      the callback and test threads share the one static.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guard = learnedUrlLock;
    // ```
    let mut guard = LEARNED_URL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // What:     `*guard = Some(url.to_string())` copies the help address into the stored option.
    // Why:      `SharedString::to_string()` makes an owned `String` that outlives the callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // *guard = url.toString();
    // ```
    *guard = Some(url.to_string());
}

/// What:
/// `wire` registers the Settings line's Learn more callback on the window.
/// Why:
/// Learn more records the address without opening it,
/// keeping opening the page outside this window callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wire(app: AppWindow): void { app.onFolderWriteNoticeLearnMore(recordLearnedUrl); }
/// ```
pub(crate) fn wire(app: &AppWindow) {
    // What:     `on_folder_write_notice_learn_more` registers the named handler function.
    // Why:      the line is drawn inside Settings and hands its link out through this callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.onFolderWriteNoticeLearnMore(recordLearnedUrl);
    // ```
    app.on_folder_write_notice_learn_more(record_learned_url);
}

/// What:
/// `learned_url` gives the last help address Learn more handed to its callback.
/// Why:
/// the tests prove the Settings line received the release-pinned address without opening anything.
#[cfg(test)]
pub(crate) fn learned_url() -> Option<String> {
    // What:     `LEARNED_URL.lock()` reads the stored value, recovering from a poisoned lock.
    // Why:      a panicking test must not hide the last recorded address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return learnedUrl;
    // ```
    let guard = LEARNED_URL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // What:     `guard.clone()` copies the optional address out. Tail expression.
    // Why:      the caller gets its own value after the lock drops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return guard;
    // ```
    return guard.clone();
}

/// What:
/// `reset_learned_url` forgets the recorded address.
/// Why:
/// each test starts from no recorded click.
#[cfg(test)]
pub(crate) fn reset_learned_url() {
    // What:     `LEARNED_URL.lock()` takes the lock around the stored value.
    // Why:      resetting must not race another test thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // learnedUrl = undefined;
    // ```
    let mut guard = LEARNED_URL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // What:     `*guard = None` clears the last help address.
    // Why:      the next test starts clean.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // *guard = undefined;
    // ```
    *guard = None;
}
