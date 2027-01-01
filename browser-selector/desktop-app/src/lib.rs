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
//! - `temporary_copy_of_a_profile_database.rs`:
//!   the copy a Firefox database is read from.
//! - `profiles.rs`:
//!   what a profile is,
//!   and the profile list of Firefox.
//! - `helium_profiles.rs`:
//!   the profile list of Helium.
//! - `registered_applications_through_gio_on_linux.rs`:
//!   the desktop's browsers,
//!   and opening with one.
//! - `browser_choices.rs`:
//!   the picker's rows.
//! - `browser_discovery_on_linux.rs`:
//!   finding them.
//! - `target.rs`:
//!   reading the link or path.
//! - `picker_window.rs`:
//!   the window.
//! - `picker_on_its_own.rs`:
//!   the picker in a process of its own,
//!   without a server.
//! - `mapped_pages_on_linux.rs`:
//!   which pages of its memory a process has at hand
//!   (part of the server's program and not of this library,
//!   as the files that follow are).
//! - `server_private_pages_on_linux.rs`:
//!   locking the server's own private pages in memory.
//! - `client_file_kept_in_memory_on_linux.rs`:
//!   keeping the client's program file in memory.
//! - `byte_intervals.rs`:
//!   adding and subtracting byte intervals.
//! - `file_page_priority_on_linux.rs`:
//!   which files are offered first.
//! - `file_pages_helper_on_linux.rs`:
//!   one helper program and its conversation.
//! - `present_file_pages_on_linux.rs`:
//!   finding the server's present file pages.
//! - `held_file_pages_record_on_linux.rs`:
//!   the keeper's record and its pass outcome.
//! - `held_file_pages_on_linux.rs`:
//!   asking helper programs to hold the files the server uses.
//! - `server_pages_kept_in_memory_on_linux.rs`:
//!   when both of these happen:
//!   after a window closes.
//! - `lines_about_changes_to_the_browser_list_on_linux.rs`:
//!   the bounded log lines about changes.
//! - `changes_waking_the_browser_list_reading_thread_on_linux.rs`:
//!   what a changed path means and why a change wakes the reading thread.
//! - `gio_monitor_thread_of_the_browser_list_on_linux.rs`:
//!   the thread that hears GIO's monitor.
//! - `browser_list_kept_in_memory_on_linux.rs`:
//!   the picker's rows,
//!   read again only after a change.
//! - `holding_file_pages_on_linux.rs`:
//!   locking the files the server names
//!   (the whole work of the helper program).
//! - `picker_server_open_request_actions.rs`:
//!   connecting one window's actions to its request.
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

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Finding the picker's rows.
#[path = "browser_discovery_on_linux.rs"]
pub mod browser_discovery;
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
/// The desktop's registered browsers.
#[path = "registered_applications_through_gio_on_linux.rs"]
pub mod registered_applications;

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
/// The profile list of Helium.
/// What:
///     `pub(crate) mod` offers the module to the files of this crate only.
/// Why:
///     Only the discovery of browsers reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as heliumProfiles from './helium_profiles.ts';
/// ```
pub(crate) mod helium_profiles;
/// The picker that runs on its own.
pub mod picker_on_its_own;
/// The picker window.
pub mod picker_window;
/// What a profile is,
/// and the profile list of Firefox.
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
/// The copy a Firefox database is read from.
pub(crate) mod temporary_copy_of_a_profile_database;

/// Which libraries the identity of a build covers.
#[cfg(test)]
mod identity_of_this_build_tests;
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
