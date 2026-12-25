//! Binary entry point.
//!  Builds the Slint window,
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

/// Window callbacks for the library screen:
/// each user action becomes engine commands.
mod ui_wire;

/// Window focus callback that reports a lost front.
mod ui_window_focus;
/// Raising the standing winit window on Wayland through xdg_activation_v1.
/// Wayland and its crates are on Linux only.
#[cfg(target_os = "linux")]
mod wayland_activation;
/// Whether the system asks for less motion,
/// and what the player does then (D172).
mod system_motion;

/// The deck published to the system's media controls,
/// and their buttons answered (D160).
mod media_controls_feed;

/// Controls that are made once the window has a handle,
/// as Windows asks;
/// other systems compile it for its tests only.
#[cfg(any(windows, test))]
mod media_controls_start;

/// Platform file actions behind the track menu:
/// show in the file manager,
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
///      `pub(crate) use test_modules::{...};` re-exports five test helpers under the crate root's own names:
///           the shared window-test helpers,
///           the pixel-rendering helpers,
///           the focus-ring helper,
///           the synthetic library and the scratch root.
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
    wine_for_tests,
};

/// Window binding for the track menu:
/// opens it for a row,
/// and runs the chosen action.
mod ui_menu;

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

/// Imports the startup lookups and constructors that `main` calls.
use main_startup_helpers::{
    color_scheme_from_env,
    desktop_settings,
    music_dir,
    start_analysis_notifier,
    start_folder_write_notifier,
    start_state_and_event_notifier,
    start_unplayable_notifier,
};

/// Imports which system this build is for.
use music_player::notification_permission::PermissionSystem;

/// What:
///      `mod ui_font_scale;` loads the sibling `ui_font_scale.rs` module.
/// Why:
///       The OS-font-tracking scale handler uses the generated `AppWindow`,
///  so it belongs beside `main.rs`;
///  splitting it out also keeps `main.rs` under the max-lines limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as uiFontScale from "./ui_font_scale";
/// ```
mod ui_font_scale;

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
///      `use std::rc::Rc;`.
///  `Rc<T>` is a single-threaded shared-ownership pointer (reference counted).
///  Sibling:
///  `Arc<T>` (atomic refcount,
///  safe to share across threads);
///  `Box<T>` (single owner,
///  no sharing).
/// Why:
///       Several UI callbacks need to share the one `Engine`;
///  they all run on the UI thread,
///  so non-atomic `Rc` is enough (and cheaper than `Arc`'s atomic counter),
///  and we never need `Box`'s single-owner model.
/// Gotcha:
///    `Rc` is NOT thread-safe;
///  sending one across threads does not compile.
///           The cross-thread sharing below uses `Arc` instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const engine = new Engine(); // closures just capture it; GC handles sharing
/// ```
use std::rc::Rc;

/// What:
///      `use std::sync::{Arc, Mutex};`.
///  `Arc<T>` is a thread-safe shared owner
///           (atomic refcount;
///  sibling:
///  single-thread `Rc<T>`),
///  and `Mutex<T>` is a lock that lets one thread mutate `T` at a time (sibling:
///  `RwLock<T>`,
///           many readers OR one writer).
/// Why:
///       The engine update callback must be `Send`,
///  so progress debounce state cannot be an `Rc`;
///  an `Arc<Mutex<_>>` crosses into the UI callback safely and still mutates only one small state object (no need for
///           `RwLock`'s reader/writer split).
/// Gotcha:
///    a `Mutex` in Rust WRAPS the data it guards;
///  you reach the value only by locking.
///  There is no "forgot to lock" path like a bare JS object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const progressDebouncer = new ProgressDebouncer(); // GC + single thread: no lock
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///      `use std::time::Instant;`.
///  `Instant` is a monotonic timestamp (only ever moves forward).
///  Sibling:
///  `Duration`,
///  the elapsed span produced by `Instant::elapsed`;
///  `SystemTime`,
///  the wall clock that can jump.
/// Why:
///       Progress debounce decisions use elapsed time since startup,
///  which needs the monotonic `Instant`,
///  not the jumpy `SystemTime`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedAt = performance.now(); // monotonic clock
/// ```
use std::time::Instant;

/// What:
///      `use music_player::command::{Command, PlaybackMode, Update};`.
///  The message types from our library crate.
///  The package is `music-player`
///           but a Rust crate identifier cannot contain `-`,
///  so the lib crate is `music_player` (the hyphen becomes an underscore).
/// Why:
///       We build `Command`s and read `Update`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command, PlaybackMode, Update } from "music-player/command";
/// ```
use music_player::command::{
    Command,
    Update,
};

/// What:
///      `use music_player::cli::Cli;`.
///  The clap-derived argument-parser struct from our library crate (its fields are `start_playing` and `paths`).
/// Why:
///       `main` calls `Cli::parse()` to turn the command line into that struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cli } from "music-player/cli";
/// ```
/// The Windows build parses through `cli::parse_with_color` instead,
/// so it names neither `Cli` nor the trait.
#[cfg(not(windows))]
use music_player::cli::Cli;

/// What:
///      `use music_player::engine::Engine;`.
///  The controller handle.
/// Why:
///       We spawn it and send commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Engine } from "music-player/engine";
/// ```
use music_player::engine::Engine;

/// What:
///      `use music_player::progress::ProgressDebouncer;`.
///  The pure debounce state shared with the binary-only UI bridge.
/// Why:
///       The binary owns the state object;
///  `ui_progress` owns the Slint wiring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressDebouncer } from "music-player/progress";
/// ```
use music_player::progress::ProgressDebouncer;

/// What:
///      `use music_player::session::Session;`.
///  The saved-state record.
/// Why:
///       We load it on launch to restore the last session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from "music-player/session";
/// ```
use music_player::session::Session;

/// What:
///      `use music_player::launcher::{self, Launcher};`.
///  The desktop-shell integration:
///  `self` re-imports the MODULE itself (so `launcher::set_window_app_id` still resolves),
///  and `Launcher` pulls in the struct that emits KDE taskbar progress.
/// Why:
///       `main` installs the app-id hook via the module path and constructs a `Launcher`,
///  so it needs both the module and the type in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as launcher from "music-player/launcher";
/// import { Launcher } from "music-player/launcher";
/// ```
use music_player::launcher::{
    self,
    Launcher,
};

/// What:
/// `use music_player::sweep_gate::SweepGate;`.
/// The pause gate of the background analysis sweep.
/// Why:
/// the indicator's Pause and Resume buttons stop and restart the sweep workers through it (D107).
use music_player::sweep_gate::SweepGate;

/// What:
///      `use clap::Parser;`.
///  The `Parser` TRAIT whose `parse()` method reads the process arguments into a `Cli`.
///  The matching `#[derive(Parser)]` MACRO lives beside the struct in `cli.rs`;
///  here we import only the trait so we can CALL `Cli::parse()` (a trait method needs its trait in scope).
/// Why:
///       Without the trait in scope,
///  `Cli::parse()` would not resolve.
/// Gotcha:
///    in Rust a method can come from a TRAIT,
///  and the trait must be imported to call it,
///  even though `Cli` is already in scope.
///  There is no TS analogue:
///  TS methods always live on the value itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from "some-cli-parser";
/// ```
#[cfg(not(windows))]
use clap::Parser;

/// What:
/// the startup steps that end the program when they fail,
/// and the debug-build hook that fails one on purpose.
/// Why:
/// a failed double-click start on Windows is reported in a message box (`src/startup_failure.rs`).
use music_player::startup_failure::StartupStep;

/// What:
///      `use i_slint_backend_winit::Backend;`.
///  Slint's winit backend,
///  built explicitly so a window-attributes hook can run.
/// Why:
///       The default backend selector gives no hook to set the Wayland app id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend } from "slint-winit-backend";
/// ```
use i_slint_backend_winit::Backend;

/// What:
///      `use slint::{ComponentHandle, Model, SharedString, VecModel};`.
///           `ComponentHandle` is the trait giving `.as_weak()`/`.run()` on the window;
///  `Model` is the trait whose `.iter()` reads a list property back (we re-read the full `queue` model to repaginate);
///  `SharedString` is Slint's cheap-to-clone string (sibling:
///  `String`,
///  which would force a fresh allocation on every clone);
///  `VecModel` builds the list model behind a list property.
///  (The `ModelRc` a setter wants is produced by `.into()`,
///  so it needs no import.)
/// Why:
///       Needed to drive the window,
///  read its `queue`,
///  and set its list props;
///           `SharedString` over `String` because Slint clones these strings often
///           and a refcounted clone is far cheaper than reallocating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentHandle, Model, SharedString, VecModel } from "slint";
/// ```
use slint::ComponentHandle;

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

/// What:
///      `use main_startup_failure::{...}` brings the two helpers `main` calls.
/// Why:
///       Each fallible step asks `forced_failure` first,
///  and `finish_step` then turns the outcome into a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { finish_step, forced_failure } from "./main_startup_failure";
/// ```
use main_startup_failure::{
    finish_step,
    forced_failure,
};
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
    // What:     `let _setup_mutex = hold();`. Windows only: open the named mutex setup and removal
    //           check, and keep the guard alive until `main` returns so the name is held while the
    //           player runs. On other systems this line is absent.
    // Why:      Inno Setup's `AppMutex` asks the person to close a running player before installing or
    //           removing it, instead of leaving the program file behind.
    // Gotcha:   The leading underscore keeps the binding quiet while still keeping the guard alive to
    //           the end of `main`; dropping it earlier would close the mutex.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const _setupMutex = hold(); // win32 only; kept alive until main returns
    // ```
    #[cfg(windows)]
    let _setup_mutex = music_player::windows_setup_mutex::hold();
    // What:     `let console_attach = attach_parent_console();`. Windows only: attach to the console of the
    //           parent process and repair stdout and stderr (a handle the parent passed on is kept).
    // Why:      The Windows executable is a GUI-subsystem program, which starts with no console. This runs before
    //           the logger and before `Cli::parse()`, because both print. A double-click start has no parent
    //           console; the attach then fails, nothing is printed anywhere and no window opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const consoleAttach = attachParentConsole(); // win32 only
    // ```
    #[cfg(windows)]
    let console_attach = music_player::console_attach_win32::attach_parent_console();
    // What:     `let console_colors = enable_console_colors();`. Windows only: switch every console behind stdout and
    //           stderr to interpret ANSI color sequences, and measure what each handle does with them.
    // Why:      The logger and clap write colors only where they become colors: never into a file, never as literal
    //           ESC characters on a console without VT processing (`src/console_color.rs`).
    #[cfg(windows)]
    let console_colors = music_player::console_attach_win32::enable_console_colors();
    // What:     `music_player::logging::init();`. Install the stderr tracing subscriber
    //           before anything else, so startup events have a sink. Idempotent.
    // Why:      Every `tracing` event from this crate and `truepeak-core` needs a sink;
    //           `RUST_LOG` tunes the level (default `info`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // logging.init();
    // ```
    #[cfg(not(windows))]
    music_player::logging::init();
    #[cfg(windows)]
    music_player::logging::init_with_ansi(music_player::console_color::log_colors_wanted(
        console_colors.stderr,
        std::env::var("NO_COLOR").ok().as_deref(),
    ));
    // What:     `log_console_attach(&console_attach);` and `log_console_colors(&console_colors);`. Windows only: write
    //           what the attach and the color setup did at debug level, then add the panic message box.
    // Why:      Both ran before the logger existed, so their outcome is logged now. The panic hook shows a panic of the
    //           main thread in a message box when stderr reaches nobody (a double-click start).
    #[cfg(windows)]
    {
        music_player::console_attach::log_console_attach(&console_attach);
        music_player::console_color::log_console_colors(&console_colors);
        music_player::startup_failure_win32::install_panic_message_box();
    }
    // What:     `let cli = Cli::parse();`. Read and validate the command-line
    //           arguments FIRST, before any backend, window, or GPU setup.
    //           `Cli::parse()` (from the `clap::Parser` trait) reads the real process
    //           arguments; on `--help` / `--version` / a bad argument it prints and
    //           EXITS the process right here, by clap's design.
    // Why:      Parsing up front means `--help`, `--version`, and argument errors
    //           return instantly without first constructing a Slint backend and
    //           window; the parsed `cli` is consumed near the end to seed the queue.
    // Gotcha:   `Cli::parse()` itself calls `process::exit` on `--help`/bad input;
    //           that is clap's library behavior, not our code, and is the standard
    //           CLI contract (so it never returns in those cases).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cli = parseArgs(process.argv); // prints help / exits on bad args
    // ```
    #[cfg(not(windows))]
    let cli = Cli::parse();
    // Windows: the same parse, with clap's colors off when a console refused VT processing.
    #[cfg(windows)]
    let cli =
        music_player::cli::parse_with_color(music_player::console_color::cli_color(console_colors));
    // A debug-build test hook: `MUSIC_PLAYER_FORCE_STARTUP_FAILURE=panic` panics here, on the main thread.
    if let Err(error) = forced_failure(StartupStep::Panic) {
        panic!("{error}");
    }

    // What:     `if cli.licenses { ... return Ok(()) }`. Print the embedded license notices to stdout and exit before
    //           any backend, window or audio setup.
    // Why:      The notices must be reachable from the program itself (the Windows release is one executable), and
    //           printing them needs no display, so it works on a headless machine too. A closed pipe (`| head`)
    //           ends the listing without an error (`write_notices`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.licenses) { writeNotices(process.stdout); return; }
    // ```
    if cli.licenses {
        tracing::debug!("printing the license notices for --licenses");
        music_player::licenses::write_notices(&mut std::io::stdout().lock())?;
        return Ok(());
    }

    // What:     `let holder = match ... hand_over_at_start(&cli.paths, cli.start_playing)` offers this
    //           start's named files or its request to come forward to a player that already runs,
    //           or takes the application's bus name for this start.
    // Why:      Every later start ends here with success, before the backend, the window,
    //           the peak cache or the sound output is created.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let holder: Holder | null;
    // switch (handOverAtStart(cli.paths, cli.startPlaying).kind) {
    //   case 'handedOver': return;
    //   case 'holding': holder = started.holder; break;
    //   case 'alone': holder = null; break;
    // }
    // ```
    let holder: Option<Arc<monochromatic_opened_files::Holder>> =
        match songs_from_a_later_start::hand_over_at_start(&cli.paths, cli.start_playing) {
            songs_from_a_later_start::AtStart::HandedOver => return Ok(()),
            songs_from_a_later_start::AtStart::Holding(holder) => Some(holder),
            songs_from_a_later_start::AtStart::Alone => None,
        };
    // What:     On Windows the owner queued this start's own paths in its pipe gather,
    //           so the first delivered batch already combines them with later starts.
    // Why:      Twenty Explorer starts must become one opened list, not one visit plus nineteen.
    //           Other systems hand their own paths to the startup path below as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownPathsAreGathered = holder !== null && cli.paths.length > 0; // Windows only
    // ```
    let own_paths_are_gathered = cfg!(windows) && holder.is_some() && !cli.paths.is_empty();

    // What:     Install Slint's winit backend explicitly, with a window-attributes
    //           hook that stamps the Wayland app id. This `{ ... }` is a BARE BLOCK
    //           SCOPE: the locals inside (`builder`, `backend`, ...) are dropped at
    //           its closing brace. This MUST happen before the first window is
    //           created (which would lock in the default platform).
    // Why:      KDE attaches taskbar progress to the running window only when the
    //           window's app id matches the `.desktop` file; the default backend
    //           selector offers no hook to set it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.SLINT_MCP_PORT === undefined) {
    //   const backend = winitBackend({ windowAttributesHook: setWindowAppId });
    //   slint.setPlatform(backend);
    // }
    // ```
    //
    // What:     Gate the whole explicit-backend block on `SLINT_MCP_PORT` being UNSET
    //           (`std::env::var_os(...).is_none()`).
    // Why:      Slint 1.17's embedded MCP server (the `slint/mcp` feature activated by
    //           SLINT_MCP_PORT, used by the `mcp` mise task for agent-driven UI
    //           testing) only starts when SLINT ITSELF creates the backend through its
    //           selector (`with_global_context` -> `init_testing_backends` ->
    //           `mcp_server::init`). Calling `set_platform` here would bypass that path,
    //           so the server would never bind AND `SLINT_BACKEND=headless` would be
    //           ignored (a real window would open). When the port is set we therefore
    //           let Slint pick the backend, honoring SLINT_BACKEND; the Wayland app-id
    //           hook is the only thing dropped, and only for that test-only run.
    if std::env::var_os("SLINT_MCP_PORT").is_none() {
        // What:     `let mut builder = Backend::builder().with_window_attributes_hook(launcher::set_window_app_id);`.
        //           `Backend::builder()` starts a backend builder; `.with_window_attributes_hook(fn)`
        //           registers the app-id hook (passed by name). `mut` marks the
        //           binding MUTABLE because a later line may reassign `builder`.
        // Why:      The hook runs for each window Slint creates (here, the one); `mut`
        //           is needed because the software-renderer branch reassigns it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let builder = Backend.builder().withWindowAttributesHook(setWindowAppId);
        // ```
        let mut builder =
            Backend::builder().with_window_attributes_hook(launcher::set_window_app_id);
        // What:     `let force_software = match std::env::var("SLINT_BACKEND") { Ok(value) =>
        //           value.contains("software"), Err(_) => false };` is true when the variable names the software
        //           renderer. `var(...)` returns `Result<String, _>`, and an unset variable counts as false.
        // Why:      Honor the run task's software-renderer escape hatch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const forceSoftware = (process.env.SLINT_BACKEND ?? "").includes("software");
        // ```
        let force_software = match std::env::var("SLINT_BACKEND") {
            Ok(value) => value.contains("software"),
            Err(_error) => false,
        };
        // What:     `if force_software { builder = builder.with_renderer_name("software"); }`.
        //           Reassign `builder` (allowed because it is `mut`) to one pinned to
        //           the software renderer by Slint winit's renderer token. This is
        //           `software`, not Cargo's `renderer-software` feature name.
        // Why:      Match the previous behaviour for headless / no-GPU runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (forceSoftware) builder = builder.withRendererName("software");
        // ```
        if force_software {
            builder = builder.with_renderer_name("software");
        }
        // What:     `let backend = builder.build()?;`. `.build()` returns
        //           `Result<Backend, PlatformError>`; the `?` unwraps `Ok` or RETURNS
        //           the `Err` from `main` (e.g. no display server).
        // Why:      Construction can fail if `WAYLAND_DISPLAY`/`DISPLAY` is unset.
        // Gotcha:   `?` on a `Result` propagates the ERROR out of `main`; it is early
        //           return, not optional chaining.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const backend = builder.build(); // throws PlatformError on failure
        // ```
        let built = match forced_failure(StartupStep::WindowSystem) {
            Ok(()) => builder.build(),
            Err(error) => Err(error),
        };
        let backend = finish_step(StartupStep::WindowSystem, built)?;
        // What:     `slint::platform::set_platform(Box::new(backend)).expect("no Slint platform should already be set");`.
        //           `Box::new(backend)` moves the backend onto the heap behind an
        //           owning pointer (the API wants a `Box<dyn Platform>` trait object;
        //           siblings `Rc`/`Arc` would add sharing we do not need).
        //           `set_platform` returns a `Result`; `.expect(msg)` unwraps `Ok` or
        //           PANICS with `msg` on `Err`.
        // Why:      Make it the process platform so the later `AppWindow::new()` uses
        //           this backend and its hook; `.expect` because the only failure is
        //           "a platform was already set", which cannot happen here (first
        //           Slint call).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slint.setPlatform(backend); // throws if a platform was already set
        // ```
        slint::platform::set_platform(Box::new(backend))
            .expect("no Slint platform should already be set");
    }

    // What:     `let app = AppWindow::new()?;`. `AppWindow::new()` returns
    //           `Result<AppWindow, PlatformError>`; the `?` unwraps `Ok` or returns
    //           the error from `main`.
    // Why:      We need the window before wiring anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const app = new AppWindow();
    // ```
    let created = match forced_failure(StartupStep::Window) {
        Ok(()) => AppWindow::new(),
        Err(error) => Err(error),
    };
    let app = finish_step(StartupStep::Window, created)?;
    // What:     `app.global::<Theme>().set_scheme_override(color_scheme_from_env());`.
    //           Apply the color scheme override before the first frame.
    // Why:      Verification runs fix the scheme with MUSIC_PLAYER_COLOR_SCHEME; unset follows the system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.theme.schemeOverride = colorSchemeFromEnv();
    // ```
    app.global::<Theme>()
        .set_scheme_override(color_scheme_from_env());
    // What:     `ui_theme::apply_accent_override_from_env(&app);` then `ui_theme::install_accent_tracking(&app);`.
    //           Apply the optional accent override, derive the theme roles for the current root (the system accent,
    //           or the baseline when none exists), and register the callback that re-derives them on an accent change.
    // Why:      A3 and D108: the OS accent is the theme root and every other color is derived from it in OKLCH.
    //           The override comes first so the first derivation already uses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyAccentOverrideFromEnv(app);
    // installAccentTracking(app);
    // ```
    ui_theme::apply_accent_override_from_env(&app);
    ui_theme::install_accent_tracking(&app);

    // What:     `let weak = app.as_weak();`. `.as_weak()` makes a WEAK handle to the
    //           window: it does not keep the window alive, and can be sent to other
    //           threads and `upgrade()`d back to a strong handle ON the event-loop
    //           thread.
    // Why:      The engine's update callback (on another thread) needs to reach the
    //           window without owning it (which would leak or cross-thread-share the
    //           non-`Send` window).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const weak = new WeakRef(app);
    // ```
    let weak = app.as_weak();

    // What:     `ui_font_scale::apply_os_font_scale(&app);` registers the callback that
    //           scales every UI font to 0.9x the OS UI font once Slint's async portal
    //           read lands the real value.
    // Why:      Lives in a sibling module so `main.rs` stays under the max-lines limit;
    //           see `ui_font_scale.rs` for the async-portal and binding-loop rationale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyOsFontScale(app);
    // ```
    ui_font_scale::apply_os_font_scale(&app);

    // What:     `let launcher = Launcher::new();`. Construct the KDE taskbar-progress
    //           emitter (a cheap-to-clone session-bus handle, or a no-op without a
    //           bus).
    // Why:      Each update tick clones one into the event-loop closure to push the
    //           current play position to the taskbar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const launcher = Launcher.connect();
    // ```
    let launcher = Launcher::new();

    // What:     `let progress_started_at = Instant::now();`. `Instant::now()` captures
    //           a monotonic timestamp once, before update handling begins.
    // Why:      Later update callbacks turn this into elapsed time for debouncing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const progressStartedAt = performance.now();
    // ```
    let progress_started_at = Instant::now();
    // What:     `let progress_debouncer = Arc::new(Mutex::new(ProgressDebouncer::new()));`.
    //           Nested constructors: `ProgressDebouncer::new()` is the state;
    //           `Mutex::new(...)` wraps it so only one thread mutates it at a time;
    //           `Arc::new(...)` puts that behind a thread-safe shared-ownership
    //           pointer (sibling `Rc` would NOT be `Send`).
    // Why:      The engine callback is cross-thread, but all progress decisions need
    //           one shared baseline; `Arc<Mutex<_>>` is the safe cross-thread shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const progressDebouncer = new ProgressDebouncer(); // shared, no lock in JS
    // ```
    let progress_debouncer = Arc::new(Mutex::new(ProgressDebouncer::new()));

    // What:     `let engine = Rc::new(Engine::spawn(move |update| { ... }));`. Start
    //           the engine, giving it a callback that forwards each `Update` to the
    //           UI thread. `move |update| { ... }` is a MOVE closure: it takes
    //           ownership of the captures (`weak`, `launcher`, `progress_*`).
    //           `Rc::new(...)` wraps the engine so multiple UI callbacks can share it.
    // Why:      One engine, shared by all the button handlers.
    // Gotcha:   `move` here transfers OWNERSHIP of the captured variables into the
    //           closure (they cannot be used afterward), unlike a TS arrow that
    //           merely references them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engine = Engine.spawn(update => postToUiThread(() => applyUpdate(app, update)));
    // ```
    // A click on a notification itself brings the window forward. Said before the first notification is posted,
    // because only then can it be clicked on Linux. It arrives on a thread of the crate's.
    ui_window_focus::wire_notification_clicks(&app);
    let analysis_notifier = start_analysis_notifier();
    // The row for notifications on the Permissions page (macOS and Windows). Once the permission changes, a given-up
    // analysis indicator is tried again.
    let retried_notifier = analysis_notifier.clone();
    let permission_watch = ui_permissions::wire_notification_permission(
        &app,
        PermissionSystem::of_this_build(),
        desktop_settings,
        move || retried_notifier.try_again(),
    );
    let update_notifier = analysis_notifier.clone();
    let unplayable_notifier = start_unplayable_notifier();
    let unplayable_engine_notifier = unplayable_notifier.clone();
    let folder_write_notifier = start_folder_write_notifier();
    let engine_folder_write_notifier = folder_write_notifier.clone();
    // What:     `start_state_and_event_notifier(app.as_weak())` starts the notifications for what came about by itself
    //           and tells the window's handlers where to report. A weak handle does not keep the window alive.
    // Why:      D148; the Unlock button of the notification comes back to this window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stateNotifier = startStateAndEventNotifier(new WeakRef(app));
    // ```
    let state_notifier = start_state_and_event_notifier(app.as_weak());
    // The Search service answers on its own thread and takes scan batches from the engine thread (D111, D112).
    let search_service = ui_search::start_service(&app);
    // Joins the service's threads when `main` ends, before the thread-local handle is dropped during process exit.
    let _search_shutdown = ui_search::ServiceShutdown;
    let scan_service = search_service.clone();
    // `holder.clone()` is another owner of the bus name, which the engine's quit gives up first.
    let engine = Rc::new(Engine::spawn(engine_folder_write_notifier, holder.clone(), move |update| {
        // What:     post the sweep's progress to the system indicator before the window sees the update.
        // Why:      D107: the indicator runs on its own thread, so this only queues a message; the window draws no
        //           analysis indicator at all.
        if let Update::Analysis {
            done,
            total,
        } = &update
        {
            update_notifier.report(*done, *total);
        }
        // What:     hand the files that cannot be played, and the measures of those that play again, to the system
        //           notification, before the window sees the update.
        // Why:      D122: the window marks the rows and draws no message; the notifier thread posts the notification,
        //           so this only queues a message on the engine thread.  The notifier picks what concerns it, the
        //           same on every system.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // unplayableEngineNotifier.hear(update);
        // ```
        unplayable_engine_notifier.hear(&update);
        // What:     hand tracks the folder walk has found to the Search index, on the engine thread.
        // Why:      D111: Search works while the library is still being scanned; the window needs no part in it.
        if matches!(update, Update::ScanBatch { .. }) {
            if let Update::ScanBatch {
                first_index,
                names,
            } = update
            {
                scan_service.stream_batch(first_index, names);
            }
            return;
        }
        // What:     `let update_weak = weak.clone();`. `.clone()` of a weak handle is
        //           cheap (bumps a refcount); the outer closure is called repeatedly so
        //           it cannot move `weak` out, hence a fresh per-call clone under its
        //           own name.
        // Why:      Each update needs its own handle to move into the inner closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w = weak; // GC: no explicit clone needed
        // ```
        let update_weak = weak.clone();
        // What:     `let update_launcher = launcher.clone();`. Clone the progress emitter
        //           for this call (same reason as `update_weak`: the outer closure is `Fn`
        //           and may run many times).
        // Why:      The inner closure moves it to the UI thread to emit progress.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const l = launcher;
        // ```
        let update_launcher = launcher.clone();
        // What:     `let update_debouncer = Arc::clone(&progress_debouncer);`.
        //           `Arc::clone(&x)` makes another owner of the SAME shared state by
        //           bumping the atomic refcount (the `&` lends the `Arc` to clone
        //           from). Written `Arc::clone(&x)` rather than `x.clone()` to make
        //           "this is a cheap refcount bump, not a deep copy" obvious.
        // Why:      The inner event-loop closure needs to own a handle to the same
        //           debounce state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const progressDebouncerForUpdate = progressDebouncer;
        // ```
        let update_debouncer = Arc::clone(&progress_debouncer);
        // What:     `let progress_elapsed = progress_started_at.elapsed();`.
        //           `.elapsed()` returns a `Duration` measuring monotonic time since
        //           the captured `Instant`.
        // Why:      Debounce decisions use time between accepted progress updates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const progressElapsed = performance.now() - progressStartedAt;
        // ```
        let progress_elapsed = progress_started_at.elapsed();
        // What:     `let _ = slint::invoke_from_event_loop(move || { ... });`.
        //           `invoke_from_event_loop` schedules the MOVE closure to run ON the
        //           UI/event-loop thread (required for touching window properties) and
        //           returns a `Result`. `let _ =` discards that result (it errs only
        //           if the loop is gone, e.g. during shutdown).
        // Why:      Updates arrive on the engine thread but must be applied on the UI
        //           thread; failure during shutdown is safe to ignore.
        // Gotcha:   `let _ = expr` EXPLICITLY discards a value; for a `#[must_use]`
        //           `Result` it is how you say "I am intentionally ignoring this".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // queueMicrotaskOnUiThread(() => { ... });
        // ```
        let _ = slint::invoke_from_event_loop(move || {
            // What:     `if let Some(window) = update_weak.upgrade() { ... }`. `upgrade()`
            //           turns the weak handle back into `Option<AppWindow>`; the `if let
            //           Some(window)` pattern runs the body only when the window still
            //           exists, binding the strong handle under its own name.
            // Why:      The window may have closed before this scheduled closure runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const app = weak.deref(); if (app) { ... }
            // ```
            if let Some(window) = update_weak.upgrade() {
                // What:     `ui_progress::apply_update_with_progress_debounce(&window, &update_launcher, &update_debouncer, progress_elapsed, update);`.
                //           Call the bridge, lending `window`, `update_launcher`, and the
                //           debouncer by reference (`&`), and moving `progress_elapsed`
                //           and `update` in by value.
                // Why:      State updates stay immediate, while seek-bar and taskbar
                //           progress updates are rate-limited.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // uiProgress.applyUpdateWithProgressDebounce(app, launcher, progressDebouncer, progressElapsed, update);
                // ```
                ui_progress::apply_update_with_progress_debounce(
                    &window,
                    &update_launcher,
                    &update_debouncer,
                    progress_elapsed,
                    update,
                );
            }
        });
    }));
    ui_wire::wire(&app, &engine);
    // The permission is read again when the window comes to the front, not on a clock.
    let front_watch = permission_watch.clone();
    ui_window_focus::wire_front(&app, &engine, move || {
        if let Some(watch) = front_watch.as_ref() {
            watch.read_again();
        }
    });
    // Held until the event loop ends: it follows the system's "less motion" setting (D172).
    let _system_motion = system_motion::follow(&app);
    // What:     `Rc::clone(&engine) as Rc<dyn ui_host::Host>` is one more owner of the engine, seen as "what the
    //           buttons send to".
    // Why:      The system's media controls and media keys press the same buttons (D160). Started once the buttons are
    //           wired; the engine's first updates reach the deck after this, so nothing shown is missed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mediaControlsFeed.start(app, engine);
    // ```
    media_controls_feed::start(&app, Rc::clone(&engine) as Rc<dyn ui_host::Host>, engine.quit_handle());

    // What:     `if ... { } else { }` on `cli.paths.is_empty()`, whether the command line named nothing.
    // Why:      What is named takes precedence over the saved session, as a visit (D171).
    //           Nothing here asks the music's drive: the engine does that on a thread of its own,
    //           so the window comes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.paths.length > 0) { ... } else { ... }
    // ```
    if !cli.paths.is_empty() {
        // What:     `if !own_paths_are_gathered` sends the direct open only where the holder did not queue it.
        // Why:      On Windows the holder's one gathered batch carries these paths together with later starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!ownPathsAreGathered) { ... }
        // ```
        if !own_paths_are_gathered {
            // What:     `Session::load()` reads the saved session, defaults if none.
            // Why:      The saved mode holds for a visit too; a quit saves what the player then has.
            //           The `Auto-play on select` setting decides whether the selected song plays.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const session = Session.load();
            // ```
            let session = Session::load();
            engine.send(Command::OpenNamed {
                paths: cli.paths,
                start_playing: cli.start_playing,
                auto_play: session.auto_play_on_select,
                playback_mode: session.playback_mode,
            });
        }
    } else {
        // What:     `Session::load()` reads the saved session, defaults if none.
        // Why:      It lies in the app's own folder, not on the music's drive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const session = Session.load();
        // ```
        let session = Session::load();
        crate::keystore_notices::launch_folder_reopened(&app);
        // What:     `if let Some(root) = session.source_root { ... } else { ... }` runs the first block
        //           when a folder is saved.
        // Why:      A saved folder is waited for while it is away and never replaced by the music folder:
        //           the music folder is for a player that never had one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (session.sourceRoot) restoreWhenThere(...); else restoreDefault(musicDir, ...);
        // ```
        if let Some(root) = session.source_root {
            engine.send(Command::RestoreWhenThere {
                root,
                position: session.position_secs,
                playback_mode: session.playback_mode,
            });
        } else {
            // What:     `music_dir` without parentheses hands over the function itself.
            // Why:      It asks the drive, so the looking thread calls it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // engine.send({ kind: 'restoreDefault', find: musicDir });
            // ```
            engine.send(Command::RestoreDefault {
                find: music_dir,
                playback_mode: session.playback_mode,
            });
        }
    }
    // What:     `deliver_opens_to(holder, engine.sender())` hands the running player's engine every open
    //           a later start sent while the window was being built, and every one after.
    // Why:      The opens that came early waited in the holder's queue; they arrive after this start's own songs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holder) deliverOpensTo(holder, engine.sender());
    // ```
    if let Some(running_holder) = holder.as_ref() {
        songs_from_a_later_start::deliver_opens_to(running_holder, engine.sender(), app.as_weak());
    }
    // What:     `listen_for_files_opened_in_finder()` adds macOS's `application:openURLs:`
    //           to winit's delegate class now that Slint's event loop exists, before it runs.
    // Why:      macOS hands songs opened in Finder to the running app's delegate, not as arguments;
    //           on Linux and Windows this call does nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listenForFilesOpenedInFinder();
    // ```
    songs_from_a_later_start::listen_for_files_opened_in_finder();

    // What:     `app.run()?; Ok(())`. Show the window and run the event loop until
    //           it closes; `?` converts any `PlatformError` into `anyhow::Error`.
    //           When it returns, `app` and `engine` drop: the engine's `Drop` sends
    //           `Quit` and joins its thread, tearing down PipeWire.
    // Why:      Hand control to Slint.
    // Gotcha:   Rust runs DESTRUCTORS (`Drop`) at end of scope deterministically;
    //           that is what cleanly stops the engine here, with no GC or manual
    //           teardown call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await app.run();
    // return;
    // ```
    // What:     run the event loop, then close the indicator and release the sweep before the engine drops.
    // Why:      a Plasma job or notification must not outlive the app, and a sweep parked by Pause must not wait for a
    //           resume that can no longer come.
    let run_result = match forced_failure(StartupStep::EventLoop) {
        Ok(()) => app.run(),
        Err(error) => Err(error),
    };
    // What:     `end_the_process_after` starts a thread that ends the process after that time.
    // Why:      The window is closed; a thread that waits for a drive or the session bus must not keep the process.
    // In TS you'd write (pseudocode):
    // ```ts
    // setTimeout(() => process.exit(0), processExitWait).unref();
    // ```
    music_player::engine::end_the_process_after(music_player::engine::PROCESS_EXIT_WAIT);
    // What:     close the media controls feed before the event loop runs once more.
    // Why:      A media key pressed now is not answered, so it cannot start a track and move the place the quit saves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mediaControlsFeed.stop();
    // ```
    media_controls_feed::stop();
    // What:     `let_the_window_go` runs the event loop for one turn, in which the hidden window is destroyed.
    // Why:      `run` hides the window after its loop ended, and the window system hears of it only from a loop:
    //           without this turn the window stays on the screen through every wait that follows.
    // In TS you'd write (pseudocode):
    // ```ts
    // await letTheWindowGo();
    // ```
    main_window_leaving::let_the_window_go();
    // What:     `engine.quit()` stops the sound and saves the session, within its stated time.
    // Why:      It comes first of all the closing, so nothing that can stall stands before it.
    // In TS you'd write (pseudocode):
    // ```ts
    // engine.quit();
    // ```
    engine.quit();
    // A move asked for just before the quit gets its moment; a drive that never answers is left behind.
    // `_` drops the answer: the warning is logged where the wait ends.
    let _ = ui_trash::finish_within(ui_trash::QUIT_WAIT);

    analysis_notifier.shutdown();
    if let Some(watch) = permission_watch.as_ref() {
        watch.shutdown();
    }
    unplayable_notifier.shutdown();
    folder_write_notifier.shutdown();
    // Takes the lasting notifications back.
    state_notifier.shutdown();
    SweepGate::shared().close();
    finish_step(StartupStep::EventLoop, run_result)?;
    return Ok(());
}
