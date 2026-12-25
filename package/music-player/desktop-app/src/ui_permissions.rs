//! Opening and closing the Permissions page (D152).
//!
//! What:
//! `open_permissions_page`,
//! `close_permissions_page` and `wire_callbacks` move between the Settings list,
//! the Permissions page and the player.
//! Why:
//! the page follows Licenses,
//! Text size and Memory:
//! wide,
//! it sits in the right pane beside the list and the row is selected;
//! narrow,
//! it is a full page with Back.
//! On Linux it holds its title alone.
//! On macOS and Windows `wire_notification_permission` gives it the row for notifications,
//! whose words come from a watch on a thread of its own.

/// Imports the component handle,
/// the trait that gives the window `as_weak`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new WeakRef(app), so there is nothing to import.
/// ```
use slint::ComponentHandle;

/// Imports the window,
/// the type the Slint compiler generated from `ui/app_window.slint`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow } from "./app_window";
/// ```
use crate::AppWindow;
/// Imports the watch on the notification permission,
/// what it needs of a system and what it tells.
use music_player::notification_permission::{
    Listener,
    PermissionSystem,
    PermissionWatch,
    SystemSettings,
};
/// Imports what the system says about the permission.
use monochromatic_desktop_notification::notice::Permission;
/// Imports `project`,
/// which writes the screen state into the window,
/// and the two accessors that read and change that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { project, readScreen, writeScreen } from "./ui_screen";
/// ```
use crate::ui_screen::{
    project,
    read_screen,
    write_screen,
};
/// Imports the route that names the page shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Route } from "./ui_screen_view";
/// ```
use crate::ui_screen_view::Route;

/// What:
/// `status_words` is what the row says of the permission.
/// Why:
/// Android's page says "Allowed" or "Not allowed";
/// a system that cannot say yet (Windows before the first toast) gets words of its own,
/// proposed.
pub(crate) fn status_words(permission: Permission) -> &'static str {
    return match permission {
        Permission::Allowed => "Allowed",
        Permission::NotAsked | Permission::Refused => "Not allowed",
        Permission::NothingToAsk => "Not known yet",
    };
}

/// What:
/// `wire_notification_permission` shows the row where the system has the permission,
/// and starts the watch behind it.
///     `impl FnOnce() -> Settings` builds the system's side on the watch's thread;
///     `Option<PermissionWatch>` is "a watch or nothing".
/// Why:
/// Linux keeps the page as it was,
/// and a test plays the other systems.
/// `changed` runs after the permission differs from what it was.
pub(crate) fn wire_notification_permission<Settings: SystemSettings>(
    app: &AppWindow,
    system: Option<PermissionSystem>,
    settings: impl FnOnce() -> Settings + Send + 'static,
    changed: impl Fn() + Send + 'static,
) -> Option<PermissionWatch> {
    // `?` returns `None` at once when this system has no row.
    let played = system?;
    app.set_notifications_row(true);
    let shown = app.as_weak();
    let asking = app.as_weak();
    let watch = PermissionWatch::spawn(
        played,
        settings,
        Listener::new(
            move |permission| {
                // The window is changed on its own thread only; `let _` ignores a closed event loop.
                let _ = shown.upgrade_in_event_loop(move |window| {
                    window.set_notifications_status(status_words(permission).into());
                });
            },
            changed,
        )
        // The window says what the permission is for while the system's question waits (D170).
        .with_question(move |waiting| {
            let _ = asking.upgrade_in_event_loop(move |window| {
                crate::ui_notification_reason::asking(&window, waiting);
            });
        }),
    );
    crate::ui_notification_reason::wire(watch.clone());
    // `.clone()` gives each callback its own handle to the same watch.
    let pressed = watch.clone();
    app.on_notifications_pressed(move || pressed.press());
    let appeared = watch.clone();
    app.on_permissions_page_shown(move || appeared.read_again());
    // `Some` marks the watch as present.
    return Some(watch);
}

/// What:
/// `open_permissions_page` opens the Permissions route and clears the focus of the removed editor field.
/// `&AppWindow` lends the window to this function without giving it away.
/// Why:
/// the Permissions row opens the page in both forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPermissionsPage(window: AppWindow): void
/// ```
pub(crate) fn open_permissions_page(window: &AppWindow) {
    // What:     `let route = ...` copies the current page out of the screen state.
    // Why:      Which page is open decides whether this one may open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const route = readScreen().route;
    // ```
    let route = read_screen().route;
    if route == Route::Permissions {
        return;
    }
    // What:     `matches!(value, A | B)` is true when the value is one of the listed variants.
    //           `Route::Settings` is the `Settings` variant of the `Route` enum, a closed set of names.
    // Why:      The row exists only inside Settings, so any other page refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!["settings", "templateEditor", "licenses", "textSize", "memory"].includes(route)) return;
    // ```
    if !matches!(
        route,
        Route::Settings
            | Route::TemplateEditor
            | Route::Licenses
            | Route::TextSize
            | Route::Memory
    ) {
        tracing::warn!("the Permissions row was activated while Settings was not open; nothing opens");
        return;
    }
    crate::ui_settings::leave_page_for_route_switch(window);
    window.set_settings_start_on_permissions(false);
    // What:     A bare `{ }` block limits how long `state` lives.
    // Why:      `write_screen` locks the state until `state` is dropped, and `project` reads it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { const state = writeScreen(); ... }
    // ```
    {
        // What:     `mut` marks a variable that may be changed.
        // Why:      The route and the editor are replaced in it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = writeScreen();
        // ```
        let mut state = write_screen();
        // What:     `if let Some(editor) = ...` runs only when an editor value exists; `.as_ref()` borrows it
        //           without moving it out, and `Some(...)` wraps the changed copy back up.
        // Why:      The editor field is gone with its page, so it must not count as focused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state.editor) state.editor = state.editor.withFocus(false);
        // ```
        if let Some(editor) = state.editor.as_ref() {
            state.editor = Some(editor.with_focus(false));
        }
        state.route = Route::Permissions;
    }
    // What:     `window.global::<crate::Focus>()` reaches the Slint `Focus` singleton; `::<...>` names which one.
    // Why:      Zone 7 is a text field, and the field being left would otherwise keep that zone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const focus = window.global(Focus);
    // ```
    let focus = window.global::<crate::Focus>();
    if focus.get_zone() == 7 {
        focus.set_zone(0);
        // What:     `.into()` converts the text literal into Slint's own string type.
        // Why:      The setter takes that type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // focus.label = "";
        // ```
        focus.set_label("".into());
    }
    project(window);
    tracing::info!("opened the Permissions page");
    // The row handles Enter and Space itself, so no key line follows; an end-to-end run reads the route here.
    crate::ui_state_log::emit(window, "permissions-page");
}

/// What:
/// `close_permissions_page` closes wide Settings or returns from the narrow page to the Settings list.
/// It is what Back and Escape run.
/// Why:
/// the narrow list is rebuilt for that form,
/// so it opens with the keyboard on the Permissions row;
/// a wide window keeps the list mounted and returns to the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closePermissionsPage(window: AppWindow): void
/// ```
pub(crate) fn close_permissions_page(window: &AppWindow) {
    if read_screen().route != Route::Permissions {
        return;
    }
    if window.get_unfolded() {
        crate::ui_settings::close_settings(window);
        return;
    }
    tracing::info!("closing the Permissions page");
    window.set_settings_start_on_permissions(true);
    {
        let mut state = write_screen();
        state.route = Route::Settings;
    }
    project(window);
    crate::ui_state_log::emit(window, "permissions-page-closed");
}

/// What:
/// `wire_callbacks` registers the Permissions row and the page's Back.
/// Why:
/// split from the app's start so the window tests register the same callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wireCallbacks(app: AppWindow): void
/// ```
pub(crate) fn wire_callbacks(app: &AppWindow) {
    // What:     `app.as_weak()` makes a handle that does not keep the window alive.
    // Why:      The window stores this callback; a strong handle would keep itself alive for ever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openWeak = new WeakRef(app);
    // ```
    let open_weak = app.as_weak();
    // What:     `move || { ... }` is a closure with no parameters that takes `open_weak` with it.
    // Why:      It runs long after this function has returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.onSettingsOpenPermissions(() => { const window = openWeak.deref(); if (window) openPermissionsPage(window); });
    // ```
    app.on_settings_open_permissions(move || {
        // `upgrade` gives the window back while it still exists.
        if let Some(window) = open_weak.upgrade() {
            open_permissions_page(&window);
        }
    });
    let back_weak = app.as_weak();
    app.on_permissions_back(move || {
        if let Some(window) = back_weak.upgrade() {
            close_permissions_page(&window);
        }
    });
}
