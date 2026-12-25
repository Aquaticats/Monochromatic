//! What the picker's two programs that show a window share,
//! the server and the picker on its own:
//! finding browsers,
//! reading the address,
//! showing the window and opening the choice.
//!
//! What the server and its client share stands in a crate of its own,
//! `../shared-by-client-and-server`,
//! because the client must not link this one:
//! this library links GIO,
//! SQLite and Slint.
//!
//! What only Linux has stands in files whose names say so,
//! behind module names that do not,
//! so another system's file can take the place of each.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `identity_of_this_build.rs`:
//!   the text the client and the server of one build agree on
//!   (part of this library and of the client's program).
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
//!   the picker in a process of its own,
//!   without a server.
//! - `picker_server_open_requests.rs`:
//!   the server's windows (part of the server's program,
//!   not of the library).
//! - `picker_server_conversations.rs`:
//!   the server's connections (part of the server's program).
//! - `picker_client_focus_permission_on_linux.rs`:
//!   the permission to take the focus that the desktop gave the client
//!   (part of the client's program,
//!   as the three that follow are).
//! - `picker_client_starting_a_program_on_linux.rs`:
//!   starting what the user chose.
//! - `picker_client_server_program_on_linux.rs`:
//!   the server program beside the client,
//!   started in the background or in the client's place.
//! - `picker_client_conversation.rs`:
//!   one link's conversation with the server.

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
/// The permission to take the keyboard focus.
#[path = "focus_permission_through_winit_on_linux.rs"]
pub mod focus_permission;
/// The text the client and the server of one build agree on.
pub mod identity_of_this_build;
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
