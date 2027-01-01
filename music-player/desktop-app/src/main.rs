//! Binary entry point.
//!  Loads the window wiring modules and hands the startup sequence to `main_running_the_window`,
//!  which builds the Slint window,
//!  spawns the engine on its own thread,
//!  and wires the two together:
//!  UI callbacks send `Command`s to the engine,
//!  and engine `Update`s are applied to the window's properties from the event-loop thread.
//!  Also handles CLI path arguments and the file-open dialog.
//!
//! On Windows the executable is linked for the GUI subsystem,
//! so a double-click opens no console window;
//!  `main` attaches to the console of the parent process first,
//! so `--version` and the logs still print in a terminal
//! (`src/console_attach.rs`,
//! `doc/decision/music-player-windows-gui-subsystem.md`).
//!  The unit-test build of this binary keeps the console subsystem so the test harness prints as usual.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

/// What:
///      `mod slint_generated;` loads the sibling `slint_generated.rs` module,
///           the private lint boundary around Rust emitted by Slint.
///  That file carries the generated-code Clippy allowances,
///  while package-owned Rust remains under the manifest's denied `implicit_return` and shadow lints.
/// Why:
///       Slint's generated output needs restriction-lint exemptions that must not leak into maintained modules,
///  and keeping the boundary in its own file keeps those exemption lines out of this file's max-lines budget;
///  see `doc/troubleshooting/slint-generated-rust-implicit-return.md`.
/// Gotcha:
///    The direct attribute on `slint::include_modules!()` is ignored by rustc;
///  a module boundary is required for the lint level to apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace SlintGenerated {
///   export * from './app.slint.generated';
/// }
/// ```
mod slint_generated;

/// Imports every public Slint binding from the generated-only lint boundary.
use slint_generated::*;

/// What:
///      `mod ui_progress;` loads the sibling `ui_progress.rs` module into this binary crate.
/// Why:
///       The progress debounce bridge uses generated Slint types,
///  so it belongs beside `main.rs`,
///  not in the reusable library crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiProgress from "./ui_progress";
/// ```
mod ui_progress;

/// Playback mode conversion and displayed-page scope projection.
mod ui_playback;

/// Window binding for the library screen:
/// applies engine updates to the UI-thread state and pushes the projected view into `AppWindow`.
mod ui_screen;

/// The folder picker's models,
/// built only while it is on screen.
mod ui_picker;

/// Pure conversions from the shared player-content model into the flat track list and the folder picker lists that the window shows.
mod ui_screen_rows;

/// Plain-language message for an event the user did not ask about:
/// a file that left the folder.
mod ui_notices;

/// What:
/// `mod ui_system_notices;` words what came about by itself and reports it to the system notification (D148).
/// Why:
/// these messages are not drawn in the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiSystemNotices from "./ui_system_notices";
/// ```
mod ui_system_notices;

/// The window's answers to a folder that goes away while the player runs.
mod ui_folder_gone;

/// Page selection on the screen state:
/// the cached page index,
/// the selected page,
/// and the pages' measures.
mod ui_screen_pages;

/// Scroll requests for the track list:
/// which projection scrolls the list,
/// and to which row.
mod ui_screen_scroll;

/// The pixel height of a text's lines,
/// rounded the way Slint rounds a text's preferred height.
mod ui_screen_text_height;

/// Coalesced projection for updates that arrive in bursts.
mod ui_screen_throttle;

/// Pure library screen state and its projection into the window's view model.
mod ui_screen_view;

/// Window binding for the Licenses page that the Licenses row of Settings opens.
mod ui_licenses;

/// Window binding for the Permissions page that the Permissions row of Settings opens.
mod ui_permissions;

/// Window binding for the Search route:
/// opens and closes it,
/// sends each query edit to the Search service,
/// and activates a result.
mod ui_search;

/// Window binding for the Settings page and the template editor.
mod ui_settings;

/// Pure models for the Settings template rows and the template editor page.
mod ui_settings_model;

/// Window binding for the Text size setting:
/// the stepper and reset callbacks of Settings,
/// and the `TextSize` global.
mod ui_text_size;

/// What:
///     `mod ui_memory;` loads the window binding for the Memory for track levels setting (D144).
/// Why:
///     The Settings row,
///     the Memory page and the cache actor share one apply path there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiMemory from "./ui_memory";
/// ```
mod ui_memory;

/// What:
/// `mod ui_app_volume;` loads the window binding for the app's own volume slider in Settings (D194).
/// Why:
/// the slider is heard while it moves and saved when the drag ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiAppVolume from "./ui_app_volume";
/// ```
mod ui_app_volume;

/// Pure template helpers for the desktop window:
/// track fields from display paths,
/// the playing-track subtitle,
/// and the offset conversion the template editor needs.
mod ui_templates;

/// Pure Search page model:
/// the rows,
/// emphasis segments and status text for one query.
mod ui_search_model;

/// Scroll anchoring for Search results that are re-ranked while the user looks at them (D111).
mod ui_search_anchor;

/// Applying Search answers to the window,
/// in place.
mod ui_search_apply;

/// Breaking Search names and folders into two lines at most (D207).
mod ui_search_layout;

/// Window callbacks for the library screen:
/// each user action becomes engine commands.
mod ui_wire;

/// Whether the system asks for less motion,
/// and what the player does then (D172).
mod system_motion;
/// Window focus callback that reports a lost front.
mod ui_window_focus;
/// Raising the standing winit window on Wayland through xdg_activation_v1.
/// Wayland and its crates are on Linux only.
#[cfg(target_os = "linux")]
mod wayland_activation;

/// The deck published to the system's media controls,
/// and their buttons answered (D160).
mod media_controls_feed;

/// Controls that are made once the window has a handle,
/// as Windows asks;
/// other systems compile it for its tests only.
#[cfg(any(windows, test))]
mod media_controls_start;

/// Platform file actions behind the track menu:
/// copy the file name,
/// move to the trash,
/// and restore from the trash for Undo.
mod ui_files;

/// The trash asked for on a thread of its own,
/// so the window draws and answers while a track goes to the trash or comes back.
mod ui_trash;

/// What:
///     `mod main_window_leaving;` declares the sibling file that takes the window off the screen at the end.
/// Why:
///     The entry file stays readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { letTheWindowGo } from './main_window_leaving';
/// ```
mod main_window_leaving;

/// Taking back at quit what Windows still shows of the player's notifications.
#[cfg(windows)]
mod notifications_taken_back_at_quit;

/// Songs a later start hands to the player that already runs (D171).
mod songs_from_a_later_start;
/// Keyboard shortcuts for the player:
/// each key becomes a `ShortcutRequest`,
/// the `keymap` classifier names the action,
/// and the action runs against the window and the host (D102,
/// D106).
mod ui_keys;

/// What each classified shortcut does (D102,
/// D106).
mod ui_keys_actions;

/// What:
///      `mod ui_keys_row_actions;` loads the sibling `ui_keys_row_actions.rs`:
/// what the shortcuts of a focused track row and of the track menu do.
/// Why:
///       Row and menu actions share the menu ring,
/// and they fill a file of their own beside the other action groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiKeysRowActions from "./ui_keys_row_actions";
/// ```
mod ui_keys_row_actions;

/// Requests for keyboard focus from the Rust side (Alt+1,
/// Alt+2,
/// Escape out of a field).
mod ui_keys_focus;

/// The host of keyboard actions:
/// what a shortcut can ask of the application beyond the window.
mod ui_host;

/// The keyboard ring inside the folder picker and the track list (D106).
mod ui_lists;

/// Key hint badges and shortcut texts on the window (D106).
mod ui_hints;

/// The window's observable state as one log line,
/// for the end-to-end run.
mod ui_state_log;

/// What:
///      `mod test_modules;` declares the binary's test modules,
///           each in its own `src/<name>_tests.rs` file,
///           from one sibling list.
/// Why:
///       `main.rs` wires the window and the engine,
///           and the test list belongs in one place of its own,
///           which also keeps this file inside the code-line budget of `AGENTS.md` rule `MXL`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testModules from "./test_modules";
/// ```
#[cfg(test)]
mod test_modules;

/// What:
///      `pub(crate) use test_modules::{...};` re-exports the test helpers under the crate root's own names:
///           the shared window-test helpers,
///           the pixel-rendering helpers,
///           the focus-ring helper,
///           the synthetic library,
///           the scratch root and the one deadline of every wait.
/// Why:
///       the other test files reach them as `crate::ui_test_support` and the like,
///           and those paths must keep answering now that the declarations live in `test_modules.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { uiTestSupport, uiRenderSupport, uiFocusRingTests, scaleLibraryTests, testScratch } from "./test_modules";
/// ```
#[cfg(test)]
pub(crate) use test_modules::{
    scale_library_tests,
    test_scratch,
    ui_focus_ring_tests,
    ui_render_support,
    ui_test_shortcuts,
    ui_test_support,
    ui_text_fit,
    wine_for_tests,
};

/// Window binding for the track menu:
/// opens it for a row,
/// and runs the chosen action.
mod ui_menu;

/// Window side of the show-in-file-manager package:
/// its wording of the two answers and the Wayland activation token.
mod ui_show_in_file_manager;

/// The file details dialog:
/// shows a track's placeholders at once and fills in its size and header when read.
mod ui_file_details;

/// Pure track menu model:
/// the rows,
/// icons and dividers for one track.
mod ui_menu_model;

/// The file size of the track menu,
/// read away from the window thread.
mod ui_menu_size;

/// Window binding for the broken-keystore notices and the system unlock prompt.
mod keystore_notices;

/// Pure wrapper around the shared keystore notice decision,
/// its wording and its screen-row classification.
mod keystore_notices_model;

/// Window binding for the feedback messages and the first-run pane.
mod ui_overlays;

/// Window binding for the folder write failure notice and its preview entry.
mod ui_folder_write_notice;

/// Pure models for the first-run pane and the feedback messages.
mod ui_overlays_model;

/// The message while the system's question about notifications waits (D170).
mod ui_notification_reason;

/// The overlay's row list:
/// one model the window keeps,
/// rewritten row by row.
mod ui_overlays_rows;

/// What:
///      `mod ui_theme;` loads the sibling `ui_theme.rs` module.
/// Why:
///       It writes the OKLCH-derived theme roles into the generated `Theme` global and follows accent changes,
///           so it needs the generated window type and stays out of `main.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiTheme from "./ui_theme";
/// ```
mod ui_theme;

/// What:
///      `mod main_startup_helpers;` loads the sibling `main_startup_helpers.rs`:
/// the music folder lookup,
/// the color scheme override and the two system notifiers.
/// Why:
///       They answer startup questions from the environment,
/// so they stay out of `main.rs`,
/// which wires the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mainStartupHelpers from "./main_startup_helpers";
/// ```
mod main_startup_helpers;

/// What:
///      `mod ui_text_scale;` loads the sibling `ui_text_scale.rs` module.
/// Why:
///       The shared text scale table is written into the `Sp` global from one factor,
///  and the folder-name measurement reads the same factor,
///  so it belongs beside `main.rs` with the other window wiring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiTextScale from "./ui_text_scale";
/// ```
mod ui_text_scale;

/// What:
///      `mod ui_fold;` loads the sibling `ui_fold.rs` module.
/// Why:
///       The window's fold answer is written into the `Fold` global from one answer,
///  and the track list measures again when it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiFold from "./ui_fold";
/// ```
mod ui_fold;

/// What:
///      `mod ui_deck_labels;` loads the sibling `ui_deck_labels.rs`,
///      which measures and middle-cuts the Shuffle label.
/// Why:
///       The label is measured in Slint's shared parley font context,
///  so the split belongs beside the window wiring rather than in the pure library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiDeckLabels from "./ui_deck_labels";
/// ```
mod ui_deck_labels;

/// What:
///      `use anyhow::Result;` imports `anyhow`'s one-parameter application result alias.
///  Sibling typed results name exact error types like `slint::PlatformError`.
/// Why:
///       Startup and event-loop failures share one user-facing error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = T; // failures throw Error objects
/// ```
use anyhow::Result;

/// What:
///      `mod main_format_time;` loads the sibling `src/main_format_time.rs`,
///  the one function that writes a duration as text.
/// Why:
///       The seek bar and the duration label show the same text,
///  and the entry point itself has no formatting to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mainFormatTime from "./main_format_time";
/// ```
#[path = "main_format_time.rs"]
mod main_format_time;

/// What:
///      `pub(crate) use main_format_time::format_time;` re-exports the formatter at this module's path.
/// Why:
///       The screen projection and the update path call `crate::format_time`,
///  and only where it is declared moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { format_time } from "./main_format_time";
/// ```
pub(crate) use main_format_time::format_time;

/// What:
///      `mod main_startup_failure;` loads the sibling `src/main_startup_failure.rs`,
///  which reports a failed startup step.
/// Why:
///       The failure report has to reach a person with no terminal,
///  and it is the same path for a real failure and a forced one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mainStartupFailure from "./main_startup_failure";
/// ```
#[path = "main_startup_failure.rs"]
mod main_startup_failure;

/// Install the explicit Slint winit backend before the first window.
/// What:
///      `mod main_startup_backend;` loads the sibling `src/main_startup_backend.rs`,
///  which builds the backend with the Wayland app-id hook.
/// Why:
///       The entry point keeps the wiring and the backend setup stays in a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mainStartupBackend from "./main_startup_backend";
/// ```
#[path = "main_startup_backend.rs"]
mod main_startup_backend;

/// What:
/// `mod main_running_the_window;` loads the sibling `src/main_running_the_window.rs`,
/// which builds the window,
/// starts the engine,
/// wires the window's callbacks and the engine's updates,
/// and runs the event loop until the window closes.
/// Why:
/// the entry point stays a small wrapper that reports a failed start as the exit status,
/// and the startup sequence sits in a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mainRunningTheWindow from "./main_running_the_window";
/// ```
#[path = "main_running_the_window.rs"]
mod main_running_the_window;

/// What:
///      `fn main() -> Result<()>`.
///  The entry point.
///  The return type is `anyhow`'s success-or-error enum:
///  `Ok(())` (success with the unit value,
///  like `void`) or `Err(anyhow::Error)`.
///  Returning `Err` from `main` makes the process exit non-zero and prints the error.
/// Why:
///       Propagate window/backend failure (e.g. no display server) as the exit status,
///  rather than panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<void> { ... } // throws on platform failure
/// ```
fn main() -> Result<()> {
    return main_running_the_window::run();
}
