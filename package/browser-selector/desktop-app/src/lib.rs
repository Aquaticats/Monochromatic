//! What the programs of this package share:
//! the messages between the picker server and its client,
//! the connection that carries them,
//! and the picker itself
//! (finding browsers,
//! reading the address,
//! showing the window and opening the choice).
//!
//! What only Linux has stands in files whose names say so,
//! behind module names that do not,
//! so another system's file can take the place of each.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lines_written_to_standard_error.rs`:
//!   a program's own lines.
//! - `messages_between_client_and_server.rs`:
//!   how a list of fields travels.
//! - `native_text_as_bytes_on_unix.rs`:
//!   paths and arguments as bytes.
//! - `requests_and_answers_of_client_and_server.rs`:
//!   what the client and the server say.
//! - `connection_between_client_and_server_on_linux.rs`:
//!   the socket and who is on it.
//! - `desktop_session_on_linux.rs`:
//!   which screen a program runs on.
//! - `color_scheme_from_the_desktop_portal_on_linux.rs`:
//!   dark or light.
//! - `focus_permission_through_winit_on_linux.rs`:
//!   which window may take the keyboard.
//! - `profiles.rs`:
//!   the profile lists of Firefox and Helium.
//! - `registered_applications_through_gio_on_linux.rs`:
//!   the desktop's browsers,
//!   and opening with one.
//! - `browser_choices.rs`:
//!   the picker's rows.
//! - `browser_discovery_on_linux.rs`:
//!   finding them.
//! - `target.rs`:
//!   reading the link or path.
//! - `fontconfig_calls_on_linux.rs`:
//!   the few calls into fontconfig.
//! - `interface_font_through_fontconfig_on_linux.rs`:
//!   which files the desktop's interface font is.
//! - `fonts_of_picker_windows.rs`:
//!   the fonts the windows draw with.
//! - `picker_window.rs`:
//!   the window.
//! - `picker_on_its_own.rs`:
//!   the program the desktop runs.
//! - `picker_server_open_requests.rs`:
//!   the server's windows (part of the server's program,
//!   not of the library).
//! - `picker_server_conversations.rs`:
//!   the server's connections (part of the server's program).

/// The color scheme of the desktop.
/// What:
///     `#[path = "..."] pub mod name;` makes the named file a module of this crate under that module name,
///     and `pub` offers it to the programs.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as colorScheme from './color_scheme_from_the_desktop_portal_on_linux.ts';
/// ```
#[path = "color_scheme_from_the_desktop_portal_on_linux.rs"]
pub mod color_scheme;
/// The connection between the client and the server.
#[path = "connection_between_client_and_server_on_linux.rs"]
pub mod connection_between_client_and_server;
/// The desktop session a program runs in.
#[path = "desktop_session_on_linux.rs"]
pub mod desktop_session;
/// The permission to take the keyboard focus.
#[path = "focus_permission_through_winit_on_linux.rs"]
pub mod focus_permission;
/// The operating system's text as bytes.
#[path = "native_text_as_bytes_on_unix.rs"]
pub mod native_text;
/// The calls into fontconfig.
/// What:
///     `pub(crate) mod` offers the module to the files of this crate only.
/// Why:
///     Only the finding of the interface font calls them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fontconfigCalls from './fontconfig_calls_on_linux.ts';
/// ```
#[path = "fontconfig_calls_on_linux.rs"]
pub(crate) mod fontconfig_calls;
/// Finding the desktop's interface font.
#[path = "interface_font_through_fontconfig_on_linux.rs"]
pub(crate) mod interface_font;
/// The desktop's registered browsers.
#[path = "registered_applications_through_gio_on_linux.rs"]
pub mod registered_applications;
/// Finding the picker's rows.
#[path = "browser_discovery_on_linux.rs"]
pub mod browser_discovery;

/// The picker's rows.
/// What:
///     `pub mod name;` makes the file of that name a module of this crate and offers it to the programs.
/// Why:
///     Both programs choose from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as browserChoices from './browser_choices.ts';
/// ```
pub mod browser_choices;
/// The fonts of the picker's windows.
pub mod fonts_of_picker_windows;
/// A program's own lines on standard error.
pub mod lines_written_to_standard_error;
/// How a list of fields travels.
pub mod messages_between_client_and_server;
/// The picker that runs on its own.
pub mod picker_on_its_own;
/// The picker window.
pub mod picker_window;
/// The profile lists of Firefox and Helium.
/// What:
///     `pub(crate) mod` offers the module to the files of this crate only.
/// Why:
///     Only the discovery of browsers reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as profiles from './profiles.ts';
/// ```
pub(crate) mod profiles;
/// What the client and the server say to each other.
pub mod requests_and_answers_of_client_and_server;
/// Reading the incoming link or path.
pub(crate) mod target;

/// What:
///     `#[cfg(test)]` compiles the next line only for tests.
/// Why:
///     These tests read addresses and profile lists from disposable folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A separate *.unit.test.ts file.
/// ```
#[cfg(test)]
mod tests;
