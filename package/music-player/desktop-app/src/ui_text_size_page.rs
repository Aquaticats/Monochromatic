//! Opening and closing the Text size page and applying typed sizes.
//!
//! What:
//! `open_text_size_page`,
//! `close_text_size_page`,
//! `back`,
//! `wire_callbacks` and the typed-size handler
//! move between the Settings list,
//! the Text size page and the player,
//! and apply a typed whole number through the same save as the buttons.
//! Why:
//! the page follows Licenses (D110,
//! D146):
//! wide,
//! its content sits in the right pane beside the list and the row is selected;
//! narrow,
//! it is a full page with Back.
//! Split from `src/ui_text_size.rs` so each file stays within the line budget.

/// Imports the size limits,
/// the text element and the sizes type.
use music_player::text_size::TextElement;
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
/// `open_text_size_page` opens the Text size route and clears the focus of the removed editor field.
/// Why:
/// the Text size row of Settings opens the page in both forms;
/// wide,
/// the list stays mounted with the row selected,
/// narrow,
/// the page fills the window with Back.
pub(crate) fn open_text_size_page(window: &AppWindow) {
    let route = read_screen().route;
    if route == Route::TextSize {
        return;
    }
    if !matches!(
        route,
        Route::Settings
            | Route::TemplateEditor
            | Route::Licenses
            | Route::Memory
            | Route::Permissions
    ) {
        tracing::warn!(
            "the Text size row was activated while Settings was not open; nothing opens"
        );
        return;
    }
    crate::ui_settings::leave_page_for_route_switch(window);
    window.set_settings_start_on_text_size(false);
    {
        let mut state = write_screen();
        if let Some(editor) = state.editor.as_ref() {
            state.editor = Some(editor.with_focus(false));
        }
        state.route = Route::TextSize;
    }
    let focus = window.global::<crate::Focus>();
    if focus.get_zone() == 7 {
        focus.set_zone(0);
        focus.set_label("".into());
    }
    project(window);
    tracing::info!("opened the Text size page");
    // The Text size row handles Enter and Space itself, so no key line follows; the end-to-end run reads the route here.
    crate::ui_state_log::emit(window, "text-size-page");
}

/// What:
/// `back` is the Back target and Escape on the Text size page.
/// Why:
/// wide,
/// Back closes Settings as Licenses does;
/// narrow,
/// Back returns to the Settings list with the Text size row focused.
pub(crate) fn back(window: &AppWindow) {
    close_text_size_page(window);
}

/// What:
/// `close_text_size_page` closes wide Settings or returns from the narrow page to the Settings list.
/// Why:
/// the narrow list is rebuilt for that form,
/// so it opens with the keyboard on the Text size row;
/// a wide window keeps the list mounted and returns to the player.
pub(crate) fn close_text_size_page(window: &AppWindow) {
    if read_screen().route != Route::TextSize {
        return;
    }
    window.set_number_editing(false);
    if window.get_unfolded() {
        crate::ui_settings::close_settings(window);
        return;
    }
    tracing::info!("closing the Text size page");
    window.set_settings_start_on_text_size(true);
    {
        let mut state = write_screen();
        state.route = Route::Settings;
    }
    project(window);
    crate::ui_state_log::emit(window, "text-size-page-closed");
}

/// What:
/// `wire_callbacks` registers the Text size row,
/// the page's Back and the typed-size callback.
/// Why:
/// split from the app's start so the window tests register the same callbacks.
pub(crate) fn wire_callbacks(app: &AppWindow) {
    let open_weak = app.as_weak();
    app.on_settings_open_text_size(move || {
        if let Some(window) = open_weak.upgrade() {
            open_text_size_page(&window);
        }
    });
    let back_weak = app.as_weak();
    app.on_text_size_back(move || {
        if let Some(window) = back_weak.upgrade() {
            back(&window);
        }
    });
    let typed_weak = app.as_weak();
    app.on_settings_set_text_size(move |index, value| {
        if let Some(window) = typed_weak.upgrade() {
            set_typed_size(&window, index, value);
        }
    });
}

/// What:
/// `set_typed_size` holds a typed size inside the limits and applies it by the same path as the buttons.
/// Why:
/// a typed size is saved the same way and shows at once;
/// an index outside the four is logged,
/// and a size that equals the current one saves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setTypedSize(window: AppWindow, index: number, value: number): void {
///   const element = TextElement.fromIndex(index);
///   if (!element) return;
///   const next = current.with(element, clamp(value));
///   if (next === current) return;
///   apply(window, next);
/// }
/// ```
fn set_typed_size(
    window: &AppWindow,
    index: i32,
    value: i32,
) {
    let Some(element) = TextElement::from_index(index) else {
        tracing::warn!(
            index,
            value,
            "ignored a typed text size for a stepper that does not exist"
        );
        return;
    };
    let current = read_screen().text_sizes;
    let held = u16::try_from(value).unwrap_or(element.default_px());
    let next = current.with(element, held);
    if next == current {
        tracing::debug!(
            ?element,
            value,
            px = current.get(element),
            "the typed text size is the one already in force; nothing changes"
        );
        return;
    }
    tracing::info!(
        ?element,
        from = current.get(element),
        to = next.get(element),
        "typed a text size"
    );
    super::apply_sizes(window, next);
}
