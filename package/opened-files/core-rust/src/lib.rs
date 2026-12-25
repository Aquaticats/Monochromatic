//! Hands the files named by a second start to a program that already runs,
//! or takes the name of the program that runs first and answers later starts.
//!
//! On Linux the talk is the session bus and the freedesktop interface `org.freedesktop.Application`:
//!
//! - A start asks for the application's well-known name,
//!   the desktop entry's name without `.desktop`.
//! - The start that gets the name serves the interface at the object path the freedesktop specification
//!   derives from the name,
//!   and goes on as the program.
//! - A later start finds the name taken and sends `Open` with the named files as `file:` addresses,
//!   in the order it named them,
//!   then ends without becoming a program.
//! - A later start without files,
//!   and a start whose `Open` is refused or not answered in time,
//!   goes on as a program of its own and serves nobody.
//! - On every other system the crate compiles and always answers that there is no bus.
//!
//! What it hands the program is a list of paths and the activation token the caller forwarded,
//! a `file:` address's percent escapes decoded back into the path's bytes,
//! also names that are not UTF-8.
//! The program decides what those files mean;
//! nothing here looks at a file or writes one.
//!
//! Everything waits a stated bound,
//! so a stalled bus or a holder that does not answer cannot hold a start.
//! The earlier program gives the name up with [`Holder::release_name`],
//! which a program calls as the first step of quitting.

/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     Received paths and the paths of a start are kept and handed over whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Imports the length of time.
/// What:
///     `Duration` is a length of time,
///     a count of seconds and nanoseconds.
/// Why:
///     Every bus step has a bound its caller can state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///     `delivery` holds the queue and callback used by Linux,
///     macOS and Windows.
/// Why:
///     Those systems receive opens while the program runs and hand them on the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as delivery from "./delivery";
/// ```
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod delivery;
/// What:
///     `linux` holds the Linux implementation,
///     the one that talks over a session bus.
/// Why:
///     The Linux code needs `zbus`,
///     which no other target compiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as linux from "./linux"; // Linux only
/// ```
#[cfg(target_os = "linux")]
mod linux;
/// What:
///     `macos` holds the macOS implementation,
///     which receives AppKit's open URLs through an added delegate method.
/// Why:
///     The macOS code needs the Objective-C runtime,
///     which no other target compiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as macos from "./macos"; // macOS only
/// ```
#[cfg(target_os = "macos")]
mod macos;
/// What:
///     `windows` holds the Windows implementation,
///     which serves a named pipe for a later start of the same person's session.
/// Why:
///     The Windows code needs the `windows` crate,
///     which no other target compiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as windows from "./windows"; // Windows only
/// ```
#[cfg(target_os = "windows")]
mod windows;
/// What:
///     `not_linux` holds the stand-in for every other system.
/// Why:
///     The crate must compile on the systems without a bus,
///     AppKit or a Windows named pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as notLinux from "./not_linux"; // other systems
/// ```
#[cfg(all(not(target_os = "linux"), not(target_os = "macos"), not(target_os = "windows")))]
mod not_linux;

/// What:
///     `platform` names whichever of `linux`,
///     `macos` and `not_linux` the target compiled.
/// Why:
///     One definition below calls it on every system without a `cfg` of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const platform = isLinux ? linux : isMacos ? macos : notLinux;
/// ```
#[cfg(target_os = "linux")]
use linux as platform;
/// The same name on macOS.
#[cfg(target_os = "macos")]
use macos as platform;
/// The same name on Windows.
#[cfg(target_os = "windows")]
use windows as platform;
/// The same name on every other system.
#[cfg(all(not(target_os = "linux"), not(target_os = "macos"), not(target_os = "windows")))]
use not_linux as platform;

/// What:
///     `install_macos_open_handler` adds the AppKit delegate method that receives Finder's
///     opened songs and folders.
/// Why:
///     The player calls this after Slint has made its event loop and before it runs;
///     a missing winit class or delegate logs one line and returns,
///     never a panic.
///     On Linux and Windows it does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installMacosOpenHandler(): void;
/// ```
pub use platform::install_macos_open_handler;

/// What:
///     `STEP_BOUND` is the longest one bus step may take:
///     a connect,
///     claiming the name,
///     sending `Open`,
///     or giving the name up.
/// Why:
///     A bus that stops answering or a holder that never replies must not hold a start.
///     Three seconds is the bound the player's notifier threads already put on every bus step
///     (`package/desktop-notification/core-rust/src/linux/dbus_step_bound.rs`):
///     on a private bus a connect and one call took 0.043 s under a host load average of 12 to 49,
///     and a test there fails when either alone takes a tenth of the bound.
///     A loaded host keeps room;
///     a stalled peer still ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_BOUND = 3_000; // milliseconds
/// ```
pub const STEP_BOUND: Duration = Duration::from_secs(3);

/// What:
///     `Opened` is what one `Open` call says the program is to open.
/// Why:
///     A holder hands the paths and the activation token to the program as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Opened = { paths: string[]; activationToken?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    /// The files that were named,
    /// in the order the caller named them.
    /// An address that is not a `file:` address is left out and logged.
    pub paths: Vec<PathBuf>,
    /// The activation token the caller forwarded,
    /// from `activation-token` in its platform data,
    /// or `desktop-startup-id` when that key is absent.
    /// `Option` is a value or nothing;
    /// `String` is owned,
    /// unlike the borrowed `&str`,
    /// so the value survives the call that read it.
    pub activation_token: Option<String>,
}

/// What:
///     `Started` says what became of one start's ask.
/// Why:
///     The program ends without a window on `HandedOver`,
///     and goes on to build its window otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Started = { kind: 'handedOver' } | { kind: 'holding'; holder: Holder } | { kind: 'alone' };
/// ```
pub enum Started {
    /// Another start holds the name and took the files;
    /// this start has nothing left to do.
    HandedOver,
    /// No one held the name;
    /// this start holds it now and serves later starts.
    Holding(
        /// What keeps the name for as long as this start runs,
        /// and hands over the files later starts send.
        Holder,
    ),
    /// There is no bus,
    /// or the name was taken and this start had no files to hand over,
    /// or the holder did not take them;
    /// this start goes on as a program of its own and serves nobody.
    Alone,
}

/// Offers the platform's holder type under this crate's root.
/// What:
///     `Holder` is the name this start took,
///     through which it receives later starts and gives the name up.
/// Why:
///     The Linux type holds a bus connection;
///     the stand-in of the other systems holds nothing and is never made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Holder } from './linux'; // or './not_linux'
/// ```
pub use platform::Holder;

/// What:
///     `hand_over_or_serve` asks the session bus for `app_id`,
///     hands `paths` to whoever holds it,
///     or takes the name itself and serves later opens.
///     `&[PathBuf]` is a borrowed list,
///     the sibling of the owned `Vec<PathBuf>`,
///     and `&str` is borrowed text.
///     `bound` is the longest any one bus step may take.
/// Why:
///     A start calls this once before it opens a window,
///     a cache or a sound output:
///     `HandedOver` ends the start,
///     `Holding` or `Alone` lets the program go on.
///     On a system without this bus it returns `Started::Alone` at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverOrServe(appId: string, paths: string[], bound: number): Started
/// ```
pub fn hand_over_or_serve(
    app_id: &str,
    paths: &[PathBuf],
    bound: Duration,
) -> Started {
    // What:     Hands the three arguments to the platform implementation,
    //           which returns its `Started` value here.
    // Why:      The Linux and stand-in code share one public entry point and one doc.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return platform.handOverOrServe(appId, paths, bound);
    // ```
    return platform::hand_over_or_serve(app_id, paths, bound);
}

/// What:
///     `#[cfg(all(test, not(target_os = "linux"), not(target_os = "macos"), not(target_os = "windows")))]`
///     compiles the stub's tests only for test builds on the other systems;
///     `#[path]` names the sidecar file they live in.
/// Why:
///     Linux,
///     macOS and Windows have no stub to test,
///     and their tests live beside their own modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (!isLinux && !isMacos && !isWindows && isTest) import './lib_tests';
/// ```
#[cfg(all(test, not(target_os = "linux"), not(target_os = "macos"), not(target_os = "windows")))]
#[path = "lib_tests.rs"]
mod tests;
