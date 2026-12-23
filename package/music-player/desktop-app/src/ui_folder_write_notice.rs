//! Window binding for the folder write failure notice.
//!
//! What:
//! `wire` registers the OK and Learn more callbacks on the window,
//! `show_notice` writes one decided view into the window,
//! `clear_notice` closes the notice while leaving the Settings line,
//! and `apply_preview_from_env` is the preview entry that shows a chosen notice in the running app.
//! Why:
//! the notice is one component with two placements,
//! and its Learn more action only hands the help address to the host;
//! opening the address is left to whoever later connects a real browser,
//! which this preview entry and the tests do not do.

/// Imports the cell type that records the address Learn more handed over.
use std::cell::RefCell;

/// Imports the component handle trait for the window callbacks.
use slint::{
    ComponentHandle,
    SharedString,
};

/// Imports the decided notice type and the situations the preview shows.
use music_player::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};
/// Imports the view builder that splits the text and builds the help address.
use music_player::folder_write_notice::{
    FolderWriteNoticeView,
    notice_view,
};
/// Imports the window whose properties and callbacks are wired.
use crate::AppWindow;

thread_local! {
    /// What:
    /// the last help address the Learn more callback received.
    /// Why:
    /// the preview entry and the tests check that the address reaches the callback without opening anything.
    static LEARNED_URL: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What:
/// `wire` registers the folder write notice's two callbacks on the window.
/// Why:
/// OK closes the notice through `clear_notice` and Learn more records the address without opening it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wire(app: AppWindow): void { app.onFolderWriteNoticeDismiss(clearNotice); app.onFolderWriteNoticeLearnMore((url) => record(url)); }
/// ```
pub(crate) fn wire(app: &AppWindow) {
    // What:     `app.as_weak()` makes a weak handle that does not keep the window alive. `.clone()` copies the handle for a second closure.
    // Why:      the callbacks run on the event-loop thread after the window exists, and each needs its own handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const weak = new WeakRef(app);
    // ```
    let dismiss_weak = app.as_weak();
    // What:     `on_folder_write_notice_dismiss` registers the OK action's handler.
    // Why:      OK closes the notice while the Settings line stays for as long as the folder cannot be written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.onFolderWriteNoticeDismiss(() => { const window = dismissWeak.deref(); if (window) clearNotice(window); });
    // ```
    app.on_folder_write_notice_dismiss(move || {
        if let Some(window) = dismiss_weak.upgrade() {
            clear_notice(&window);
        }
    });
    // What:     `LEARNED_URL.with` stores the address inside the thread's `RefCell`. `*borrow_mut() = ...` writes through the guard.
    // Why:      the host callback receives the address and opens nothing itself in this preview or tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.onFolderWriteNoticeLearnMore((url) => { lastUrl = url.toString(); });
    // ```
    app.on_folder_write_notice_learn_more(record_learned_url);
}

/// What:
/// `record_learned_url(url)` records the help address the Learn more callback received.
/// Why:
/// the preview entry and the tests check that the address reaches the callback without opening anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordLearnedUrl(url: string): void { lastUrl = url; }
/// ```
#[cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "the thread-local with call runs the closure immediately and keeps no reference to it"
    )
)]
fn record_learned_url(url: SharedString) {
    tracing::info!(
        url = %url,
        "folder write notice Learn more handed the help address to its callback"
    );
    LEARNED_URL.with(|learned| {
        *learned.borrow_mut() = Some(url.to_string());
    });
}

/// What:
/// `show_notice` writes a decided notice view and its placement into the window.
/// Why:
/// the notice card and the Settings line share the title and help address from one view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showNotice(app: AppWindow, view: FolderWriteNoticeView, placement: number): void {
///   app.folderWriteNoticeTitle = view.title; app.folderWriteNoticeBody = view.body; ...
///   app.folderWriteNoticePlacement = placement;
/// }
/// ```
pub(crate) fn show_notice(
    app: &AppWindow,
    view: &FolderWriteNoticeView,
    placement: i32,
) {
    // What:     Each setter copies an owned Rust string into a Slint `SharedString`.
    // Why:      the window draws the title, paragraph, link, prominence, placement and Settings line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.folderWriteNoticeTitle = view.title;
    // ```
    app.set_folder_write_notice_title(SharedString::from(view.title.as_str()));
    app.set_folder_write_notice_body(SharedString::from(view.body.as_str()));
    app.set_folder_write_notice_help_url(SharedString::from(view.help_url.as_str()));
    app.set_folder_write_notice_prominent(view.prominent);
    app.set_folder_write_notice_placement(placement);
    app.set_folder_write_notice_settings_line(SharedString::from(view.settings_line.as_str()));
}

/// What:
/// `clear_notice` closes the notice card by clearing its title,
/// body and placement.
/// Why:
/// OK closes the notice;
/// the Settings line is separate and stays while the folder cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearNotice(app: AppWindow): void { app.folderWriteNoticePlacement = 0; app.folderWriteNoticeTitle = ""; app.folderWriteNoticeBody = ""; app.folderWriteNoticeProminent = false; }
/// ```
pub(crate) fn clear_notice(app: &AppWindow) {
    app.set_folder_write_notice_placement(0);
    app.set_folder_write_notice_title(SharedString::new());
    app.set_folder_write_notice_body(SharedString::new());
    app.set_folder_write_notice_prominent(false);
}

/// What:
/// `learned_url` gives the last help address Learn more handed to its callback.
/// Why:
/// the preview entry's tests prove the callback received the release-pinned address without opening anything.
#[cfg(test)]
pub(crate) fn learned_url() -> Option<String> {
    return LEARNED_URL.with(|learned| return learned.borrow().clone());
}

/// What:
/// `reset_preview_state` forgets the recorded address and the window's notice properties.
/// Why:
/// each test and preview capture starts from no notice.
#[cfg(test)]
pub(crate) fn reset_preview_state(app: &AppWindow) {
    LEARNED_URL.with(|learned| {
        *learned.borrow_mut() = None;
    });
    app.set_folder_write_notice_help_url(SharedString::new());
    app.set_folder_write_notice_settings_line(SharedString::new());
    clear_notice(app);
}

/// What:
/// `preview_facts` builds the decision for one preview key,
/// `short` or `long`.
/// Why:
/// the preview entry shows two real design texts without writing a second copy of their words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function previewNotice(key: string): FolderWriteFailureNotice { const situation = key === "short" ? "fullDrive" : "sharedFolder"; return { situation, text: situation.text("") }; }
/// ```
fn preview_notice(key: &str) -> Option<FolderWriteFailureNotice> {
    // What:     `match key` picks the short or the long design text by preview key.
    // Why:      an unknown key must show nothing rather than guess a text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const situation = key === "short" ? "fullDrive" : key === "long" ? "sharedFolder" : undefined;
    // ```
    let situation: FolderWriteFailureSituation = match key {
        // The shortest text: a full drive, one of the three change texts.
        "short" => FolderWriteFailureSituation::FullDrive,
        // The longest text: a shared folder that refuses writes.
        "long" => FolderWriteFailureSituation::SharedFolder,
        // Any other key names no preview text.
        _ => return None,
    };
    // What:     `situation.text("")` fills the design's words for the situation without a system reason. Tail expression.
    // Why:      both preview texts ignore the system reason and keep the design's wording.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { situation, text: situation.text("") };
    // ```
    return Some(FolderWriteFailureNotice {
        text: situation.text(""),
        situation,
    });
}

/// What:
/// `apply_preview_from_env` reads `MUSIC_PLAYER_PREVIEW_FOLDER_WRITE_NOTICE` and shows the requested notice.
/// Why:
/// the pictures are taken from the running app,
/// and this is the preview entry that puts the notice on screen
/// while opening it for real folders is another task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyPreviewFromEnv(app: AppWindow): boolean {
///   const spec = process.env.MUSIC_PLAYER_PREVIEW_FOLDER_WRITE_NOTICE;
///   if (!spec) return false;
///   const [placementKey, textKey, settingsKey] = spec.split("-");
///   const placement = placementKey === "room" ? 1 : placementKey === "overlay" ? 2 : 0;
///   const notice = previewNotice(textKey);
///   showNotice(app, noticeView(notice), placement);
///   if (settingsKey === "settings") openSettings(app);
///   return true;
/// }
/// ```
pub(crate) fn apply_preview_from_env(app: &AppWindow) -> bool {
    // What:     `std::env::var` reads the preview variable, and `Ok(spec)` matches only when it is set and UTF-8.
    // Why:      a normal launch has no preview variable and returns before touching the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const specResult = readEnv("MUSIC_PLAYER_PREVIEW_FOLDER_WRITE_NOTICE");
    // ```
    let Ok(spec): Result<String, std::env::VarError> =
        std::env::var("MUSIC_PLAYER_PREVIEW_FOLDER_WRITE_NOTICE")
    else {
        return false;
    };
    // What:     `spec.split('-')` yields the placement, text key and optional `settings` part.
    // Why:      the preview entry takes a compact value such as `room-short` or `overlay-long-settings`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = spec.split("-");
    // ```
    let mut parts = spec.split('-');
    // What:     `next().unwrap_or("")` takes the next part or an empty string when the value is short.
    // Why:      a malformed value must show nothing instead of panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const placementKey = parts[0] ?? "";
    // ```
    let placement_key: &str = parts.next().unwrap_or("");
    // The text key chooses between the shortest and the longest design text.
    let text_key: &str = parts.next().unwrap_or("");
    // The optional last key opens Settings to show the line there.
    let settings_key: &str = parts.next().unwrap_or("");
    // What:     `match placement_key` maps the placement name to the window's 1 or 2. Tail expression of the block.
    // Why:      an unknown placement shows nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const placement = placementKey === "room" ? 1 : placementKey === "overlay" ? 2 : 0;
    // ```
    let placement: i32 = match placement_key {
        // Placement 1 takes room from the list under the top bar.
        "room" => 1,
        // Placement 2 floats over the end of the list above the player's controls.
        "overlay" => 2,
        // Any other name draws no placement.
        _ => 0,
    };
    // What:     `preview_notice(text_key)` builds the chosen design text, or `None` for an unknown key.
    // Why:      only the two named texts are previewed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notice = previewNotice(textKey);
    // ```
    let notice: Option<FolderWriteFailureNotice> = preview_notice(text_key);
    // What:     `let Some(decided) = notice` unwraps the present case or returns `false` for an unknown text key.
    // Why:      a malformed preview request must leave the app untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (notice === undefined) return false;
    // ```
    let Some(decided): Option<FolderWriteFailureNotice> = notice else {
        return false;
    };
    // What:     `notice_view(&decided)` builds the title, paragraph, prominence, help address and Settings line.
    // Why:      `show_notice` writes exactly what a real caller will pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view = noticeView(decided);
    // ```
    let view: FolderWriteNoticeView = notice_view(&decided);
    // What:     `show_notice` writes the view and placement into the window.
    // Why:      the preview entry is the only thing that shows the notice in the running app.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showNotice(app, view, placement);
    // ```
    show_notice(app, &view, placement);
    // What:     `settings_key == "settings"` opens the Settings page after the notice is set.
    // Why:      the Settings line is captured from the running app through the same preview entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (settingsKey === "settings") openSettings(app);
    // ```
    if settings_key == "settings" {
        crate::ui_settings::open_settings(app);
    }
    // What:     The boolean tail expression says the preview entry handled the launch. Tail expression.
    // Why:      the caller and tests can tell a preview run from a normal one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}
