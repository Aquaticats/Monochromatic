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

/// Imports the instant type that times how long splitting the notices into blocks takes.
use std::time::Instant;

/// Imports the shared notice splitter and its block types.
use license_notice_blocks::{
    LicenseBlock as NoticeBlock,
    LicenseBlockKind as NoticeBlockKind,
    split_license_notices,
};
/// Imports the focus zones that the window reports as integers.
use music_player::keymap::FocusZone;
/// Imports the embedded license notices.
use music_player::licenses::NOTICES;
/// Imports the model traits and the shared string that expose the notice blocks to the window.
use slint::{
    ComponentHandle,
    Model,
    ModelRc,
    ModelTracker,
    SharedString,
};

/// Imports the projection and the state accessors of the screen.
use crate::ui_screen::{
    project,
    read_screen,
    write_screen,
};
/// Imports the route that tells which page is open.
use crate::ui_screen_view::Route;
/// Imports the window that shows the notices and its block types.
use crate::{
    AppWindow,
    LicenseBlock,
    LicenseBlockKind,
};

/// What:
/// `NoticeBlocks` is a read-only Slint model whose rows are the blocks the shared splitter found.
/// Why:
/// the ListView of the Licenses page reads only the blocks in view,
/// so a block's text becomes a Slint string only when its row is asked for.
pub(crate) struct NoticeBlocks {
    /// The blocks cut from the notice text,
    /// in file order.
    blocks: Vec<NoticeBlock>,
}

/// Methods of `NoticeBlocks`.
impl NoticeBlocks {
    /// What:
    /// `new` cuts `text` into the bounded notice blocks.
    /// Why:
    /// one linear pass over the text is the whole cost of opening the page,
    /// and the page gets blocks of bounded size that show titles,
    /// prose and lines as the format asks.
    pub(crate) fn new(text: &str) -> Self {
        return Self {
            blocks: split_license_notices(text),
        };
    }
}

/// What:
/// `fn slint_kind(kind: NoticeBlockKind) -> LicenseBlockKind` maps a shared block kind to the Slint enum.
/// Why:
/// the shared crate knows neither Slint nor Android,
/// so the window's model translates its two values while keeping one order of kinds.
fn slint_kind(kind: NoticeBlockKind) -> LicenseBlockKind {
    // Each shared kind becomes the same-named kind the page compares against.
    return match kind {
        NoticeBlockKind::Section => LicenseBlockKind::Section,
        NoticeBlockKind::Subsection => LicenseBlockKind::Subsection,
        NoticeBlockKind::Prose => LicenseBlockKind::Prose,
        NoticeBlockKind::Lines => LicenseBlockKind::Lines,
    };
}

/// Model view of `NoticeBlocks`.
impl Model for NoticeBlocks {
    /// The model yields one notice block as a Slint record per row.
    type Data = LicenseBlock;

    /// What:
    /// The number of blocks in the notice text.
    /// Why:
    /// The window sizes the list from it before it asks for any row.
    fn row_count(&self) -> usize {
        return self.blocks.len();
    }

    /// What:
    /// One block of the notice text,
    /// with its kind and its text,
    /// or nothing past the last block.
    /// Why:
    /// The window asks for rows as it scrolls;
    /// the splitter ran once in `new`,
    /// so a row is only converted for the window.
    fn row_data(
        &self,
        row: usize,
    ) -> Option<LicenseBlock> {
        let block: &NoticeBlock = self.blocks.get(row)?;
        return Some(LicenseBlock {
            kind: slint_kind(block.kind),
            text: SharedString::from(block.text.as_str()),
        });
    }

    /// What:
    /// The tracker that tells the window when rows change.
    /// Why:
    /// The notice blocks never change after they are built,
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
    let blocks = NoticeBlocks::new(NOTICES);
    let block_count = blocks.row_count();
    window.set_licenses_blocks(ModelRc::new(blocks));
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
        block_count,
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
    window.set_licenses_blocks(ModelRc::default());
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
