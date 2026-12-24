//! Opening and closing the Memory page and applying typed sizes.
//!
//! What:
//! `open_memory_page`,
//! `close_memory_page`,
//! `back`,
//! `wire_callbacks` and the typed-size handler
//! move between the Settings list,
//! the Memory page and the player,
//! and apply a typed whole MB through the same save as the buttons.
//! Why:
//! the page follows Licenses and Text size (D110,
//! D146):
//! wide,
//! its content sits in the right pane beside the list and the row is selected;
//! narrow,
//! it is a full page with Back.
//! Split from `src/ui_memory.rs` so each file stays within the line budget.

/// Imports the component handle that reaches the window.
use slint::ComponentHandle;

/// Imports the window.
use crate::AppWindow;
/// Imports the projection and the state accessors of the screen.
use crate::ui_screen::{
    project,
    read_screen,
    write_screen,
};
/// Imports the route that names the page shown.
use crate::ui_screen_view::Route;

/// What:
/// `open_memory_page` opens the Memory route and clears the focus of the removed editor field.
/// Why:
/// the Memory for track levels row opens the page in both forms;
/// wide,
/// the list stays mounted with the row selected,
/// narrow,
/// the page fills the window with Back.
pub(crate) fn open_memory_page(window: &AppWindow) {
    let route = read_screen().route;
    if route == Route::Memory {
        return;
    }
    if !matches!(
        route,
        Route::Settings
            | Route::TemplateEditor
            | Route::Licenses
            | Route::TextSize
            | Route::Permissions
    ) {
        tracing::warn!("the Memory row was activated while Settings was not open; nothing opens");
        return;
    }
    crate::ui_settings::leave_page_for_route_switch(window);
    window.set_settings_start_on_memory(false);
    {
        let mut state = write_screen();
        if let Some(editor) = state.editor.as_ref() {
            state.editor = Some(editor.with_focus(false));
        }
        state.route = Route::Memory;
    }
    let focus = window.global::<crate::Focus>();
    if focus.get_zone() == 7 {
        focus.set_zone(0);
        focus.set_label("".into());
    }
    project(window);
    tracing::info!("opened the Memory page");
    crate::ui_state_log::emit(window, "memory-page");
}

/// What:
/// `back` is the Back target and Escape on the Memory page.
/// Why:
/// wide,
/// Back closes Settings as Licenses does;
/// narrow,
/// Back returns to the Settings list with the Memory row focused.
pub(crate) fn back(window: &AppWindow) {
    close_memory_page(window);
}

/// What:
/// `close_memory_page` closes wide Settings or returns from the narrow page to the Settings list.
/// Why:
/// the narrow list is rebuilt for that form,
/// so it opens with the keyboard on the Memory row;
/// a wide window keeps the list mounted and returns to the player.
pub(crate) fn close_memory_page(window: &AppWindow) {
    if read_screen().route != Route::Memory {
        return;
    }
    window.set_number_editing(false);
    if window.get_unfolded() {
        crate::ui_settings::close_settings(window);
        return;
    }
    tracing::info!("closing the Memory page");
    window.set_settings_start_on_memory(true);
    {
        let mut state = write_screen();
        state.route = Route::Settings;
    }
    project(window);
    crate::ui_state_log::emit(window, "memory-page-closed");
}

/// What:
/// `wire_callbacks` registers the Memory row,
/// the page's Back and the typed-size callback.
/// Why:
/// split from the app's start so the window tests register the same callbacks.
pub(crate) fn wire_callbacks(app: &AppWindow) {
    let open_weak = app.as_weak();
    app.on_settings_open_memory(move || {
        if let Some(window) = open_weak.upgrade() {
            open_memory_page(&window);
        }
    });
    let back_weak = app.as_weak();
    app.on_memory_back(move || {
        if let Some(window) = back_weak.upgrade() {
            back(&window);
        }
    });
    let typed_weak = app.as_weak();
    app.on_settings_set_memory(move |value| {
        if let Some(window) = typed_weak.upgrade() {
            super::set_typed_memory(&window, value);
        }
    });
}
