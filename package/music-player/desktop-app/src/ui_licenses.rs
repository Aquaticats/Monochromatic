//! Window binding for the Licenses page that the Licenses row of Settings opens.
//!
//! What:
//! opens and closes the Licenses route and hands the page the embedded notice text one line at a time.
//! Why:
//! the notice text is about 2 MB and 40,000 lines;
//! copying it into a Slint string,
//! or one string per line,
//! at startup
//! or on every projection would cost time on a page most runs never open.
//! The page gets a model that slices the embedded text on demand,
//! built when the page opens and released when it closes.

/// Imports the instant type that times how long splitting the notices into lines takes.
use std::time::Instant;

/// Imports the focus zones that the window reports as integers.
use music_player::keymap::FocusZone;
/// Imports the embedded license notices.
use music_player::licenses::NOTICES;
/// Imports the model traits and the shared string that expose the notice text to the window.
use slint::{
    ComponentHandle,
    Model,
    ModelRc,
    ModelTracker,
    SharedString,
};

/// Imports the window that shows the notices.
use crate::AppWindow;
/// Imports the projection and the state accessors of the screen.
use crate::ui_screen::{
    project,
    read_screen,
    write_screen,
};
/// Imports the route that tells which page is open.
use crate::ui_screen_view::Route;

/// What:
/// `NoticeLines` is a read-only Slint model whose rows are the lines of a text,
/// sliced when a row is read.
/// Why:
/// the ListView of the Licenses page reads only the rows in view,
/// so only those lines are ever copied.
pub(crate) struct NoticeLines {
    /// The text the rows slice.
    text: &'static str,
    /// Byte offset where each line starts;
    /// a line ends at the next newline.
    starts: Vec<usize>,
}

/// Methods of `NoticeLines`.
impl NoticeLines {
    /// What:
    /// `new` records where each line of `text` starts.
    /// Why:
    /// one pass over the bytes is the whole cost of opening the page;
    /// a final newline ends the last line instead of starting an empty one.
    pub(crate) fn new(full_text: &'static str) -> Self {
        let text = full_text.strip_suffix('\n').unwrap_or(full_text);
        let mut starts = vec![0];
        for (index, _newline) in text.match_indices('\n') {
            starts.push(index + 1);
        }
        return Self {
            text,
            starts,
        };
    }
}

/// Model view of `NoticeLines`.
impl Model for NoticeLines {
    /// The model yields one notice line as a shared string per row.
    type Data = SharedString;

    /// What:
    /// The number of lines in the notice text.
    /// Why:
    /// The window sizes the list from it before it asks for any row.
    fn row_count(&self) -> usize {
        return self.starts.len();
    }

    /// What:
    /// One line of the notice text,
    /// without a trailing carriage return,
    /// or nothing past the last line.
    /// Why:
    /// The window asks for rows as it scrolls;
    /// the line starts were found once in `new`,
    /// so a row is only sliced out.
    fn row_data(
        &self,
        row: usize,
    ) -> Option<SharedString> {
        let start = *self.starts.get(row)?;
        let end = match self.starts.get(row + 1) {
            Some(next) => next - 1,
            None => self.text.len(),
        };
        return Some(SharedString::from(
            self.text[start..end].trim_end_matches('\r'),
        ));
    }

    /// What:
    /// The tracker that tells the window when rows change.
    /// Why:
    /// The notice text never changes after it is built,
    /// so the unit tracker,
    /// which never notifies,
    /// is enough.
    fn model_tracker(&self) -> &dyn ModelTracker {
        return &();
    }
}

/// What:
/// `wire_callbacks` registers the Licenses row and the Licenses page's Back.
/// Why:
/// split from the app's start so the window tests register the same callbacks.
pub(crate) fn wire_callbacks(app: &AppWindow) {
    let open_weak = app.as_weak();
    app.on_settings_open_licenses(move || {
        if let Some(window) = open_weak.upgrade() {
            open_licenses(&window);
        }
    });
    let back_weak = app.as_weak();
    app.on_licenses_back(move || {
        if let Some(window) = back_weak.upgrade() {
            close_licenses(&window);
        }
    });
}

/// What:
/// `open_licenses` supplies the notices to the right pane or the narrow detail page.
/// Why:
/// keep the template draft available on return and clear the focus of the removed editor field.
pub(crate) fn open_licenses(window: &AppWindow) {
    let route = read_screen().route;
    if route == Route::Licenses {
        return;
    }
    if !matches!(
        route,
        Route::Settings
            | Route::TemplateEditor
            | Route::TextSize
            | Route::Memory
            | Route::Permissions
    ) {
        tracing::warn!("the Licenses row was activated while Settings was not open; nothing opens");
        return;
    }
    crate::ui_settings::leave_page_for_route_switch(window);
    let started = Instant::now();
    let lines = NoticeLines::new(NOTICES);
    let line_count = lines.row_count();
    window.set_licenses_lines(ModelRc::new(lines));
    window.set_settings_start_on_licenses(false);
    {
        let mut state = write_screen();
        if let Some(editor) = state.editor.as_ref() {
            state.editor = Some(editor.with_focus(false));
        }
        state.route = Route::Licenses;
    }
    let focus = window.global::<crate::Focus>();
    if FocusZone::from_int(focus.get_zone()) == FocusZone::TextField {
        focus.set_zone(0);
        focus.set_label("".into());
    }
    project(window);
    tracing::info!(
        line_count,
        build_us = started.elapsed().as_micros(),
        "opened the Licenses page"
    );
    // The Licenses row handles Enter and Space itself, so no key line follows; the end-to-end run reads the route from this.
    crate::ui_state_log::emit(window, "licenses");
}

/// What:
/// `close_licenses` releases the notices and returns to the narrow list or leaves wide Settings.
/// Why:
/// only a narrow window needs to restore the list and its keyboard position.
pub(crate) fn close_licenses(window: &AppWindow) {
    if window.get_unfolded() {
        crate::ui_settings::close_settings(window);
        return;
    }
    tracing::info!("closing the Licenses page");
    window.set_licenses_lines(ModelRc::default());
    window.set_settings_start_on_licenses(true);
    {
        let mut state = write_screen();
        state.route = Route::Settings;
    }
    project(window);
    crate::ui_state_log::emit(window, "licenses-closed");
}

/// Unit tests in `ui_licenses_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "ui_licenses_tests.rs"]
mod tests;
