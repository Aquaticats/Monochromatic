//! What an app plays,
//! shown in the system's media controls,
//! and the presses that come back:
//! MPRIS on Linux,
//! the System Media Transport Controls on Windows,
//! Now Playing on macOS.
//! All of the talking happens on a thread of the crate's own,
//! so no caller waits for a bus or a system service.
//!
//! The files,
//! each using only those listed before it:
//! `what_the_app_says_and_hears`,
//! `when_the_system_is_told`,
//! `what_a_press_asks_for`,
//! `what_playwire_is_told`,
//! `the_position_command_of_the_mac` (only there),
//! `media_controls_thread`.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `#[cfg(all(test, target_os = "linux"))]` compiles the next item only into the test program on Linux.
/// Why:
///     These tests start a `dbus-daemon` of their own,
///     which only Linux has here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (isTest && process.platform === 'linux') await import('./linux_private_bus_tests.ts');
/// ```
#[cfg(all(test, target_os = "linux"))]
mod linux_player_in_a_child_process_tests;
/// The tests of the Linux side on a private bus.
#[cfg(all(test, target_os = "linux"))]
mod linux_private_bus_tests;
/// The crate's thread,
/// which holds `playwire`.
mod media_controls_thread;
/// The Mac's position command,
/// which the crate answers itself.
#[cfg(target_os = "macos")]
mod the_position_command_of_the_mac;
/// Which request a press stands for.
mod what_a_press_asks_for;
/// The words of `playwire`,
/// filled from the app's.
mod what_playwire_is_told;
/// What:
///     `mod name;` says that the file `name.rs` is part of this library.
///     Without `pub` it is private to it.
/// Why:
///     The words an app and this crate exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './what_the_app_says_and_hears.ts';
/// ```
mod what_the_app_says_and_hears;
/// The rules of when a publication reaches the system.
mod when_the_system_is_told;
/// The tests of the Windows side,
/// read and pressed from a second process.
#[cfg(all(test, windows))]
mod windows_media_controls_session_tests;

/// What:
///     `pub use` offers a name from a private file to the users of the library.
/// Why:
///     These names are the whole of what the crate offers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MediaControlsThread } from './media_controls_thread.ts';
/// ```
pub use media_controls_thread::MediaControlsThread;
/// Offers the words an app and this crate exchange.
pub use what_the_app_says_and_hears::{
    Identity,
    NowPlaying,
    Request,
};
