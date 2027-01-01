//! Names the desktop session this program runs in,
//! so that a server opens no window for a link opened on another screen,
//! or with another user's folders.
//!
//! On Linux the desktop session is the display and the user's folders:
//! the full path of the Wayland socket,
//! and the home,
//! settings and data folder.
//! The server lists the browsers and profiles of its own folders,
//! so a program that runs with a home of its own must not be served by it,
//! nor start the server the desktop then uses.

/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is a path or a value of the environment,
///     which need not be valid Unicode.
///     Its siblings are `String` (always valid UTF-8) and the borrowed `OsStr`.
/// Why:
///     The session is a path,
///     and a path is not promised to be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     as `str` is to `String`.
/// Why:
///     It answers whether the display's name is already a full path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAbsolute } from 'node:path';
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
///     as `String` is to `str`.
/// Why:
///     The user's folders are put together here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// The runtime folder of this login,
/// from the connection's file.
/// What:
///     `crate::` starts a path at this crate's own top.
/// Why:
///     A display named without its folder is in that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runtimeFolder } from './connection_between_client_and_server_on_linux.ts';
/// ```
use crate::connection_between_client_and_server::runtime_folder;

/// What:
///     The sentence a program says when the desktop offers no Wayland display.
/// Why:
///     The client,
///     the server and the picker on its own all open windows and say it in the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NEEDS_WAYLAND_DESKTOP = 'Browser Selector needs a Wayland desktop. It cannot open its window on X11 or without one.';
/// ```
pub const NEEDS_WAYLAND_DESKTOP: &str =
    "Browser Selector needs a Wayland desktop. It cannot open its window on X11 or without one.";

/// What:
///     Whether this program's environment names a Wayland display:
///     `WAYLAND_DISPLAY` or `WAYLAND_SOCKET`,
///     neither of them empty.
/// Why:
///     The windows speak Wayland alone,
///     so a start without one says what it needs instead of looking for an X11 server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const waylandDesktopIsAvailable = () => (process.env.WAYLAND_DISPLAY ?? '') !== '' || (process.env.WAYLAND_SOCKET ?? '') !== '';
/// ```
pub fn wayland_desktop_is_available() -> bool {
    return wayland_desktop_named_by(|name| return std::env::var_os(name));
}

/// What:
///     Whether the variables `variable` reads name a Wayland display.
///     `impl Fn(&str) -> Option<OsString>` is any function from a name to a value or nothing.
/// Why:
///     A test gives the variables of its own instead of changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function waylandDesktopNamedBy(variable: (name: string) => string | undefined): boolean;
/// ```
pub fn wayland_desktop_named_by(variable: impl Fn(&str) -> Option<OsString>) -> bool {
    // `.filter(...)` keeps a value only when it is not empty.
    let set = |name: &str| return variable(name).filter(|value| return !value.is_empty());
    // `||` is "or"; `.is_some()` is true when a value is there.
    return set("WAYLAND_DISPLAY").is_some() || set("WAYLAND_SOCKET").is_some();
}

/// What:
///     The name of the desktop session this program runs in,
///     or empty text where the environment names no Wayland display.
/// Why:
///     The client puts it into its request and the server compares it with its own.
///     Both call this function,
///     so they name one session the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const desktopSessionOfThisProcess = () => desktopSessionNamedBy((name) => process.env[name]);
/// ```
pub fn desktop_session_of_this_process() -> OsString {
    // What:     `|name| ...` is an arrow function; `std::env::var_os` reads one variable as an `Option`, Rust's
    //           "a value or nothing".
    // Why:      The rules below take the variables from a function, so a test can give them its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return desktopSessionNamedBy((name) => process.env[name]);
    // ```
    return desktop_session_named_by(|name| return std::env::var_os(name));
}

/// What:
///     The name of the session that these variables describe:
///     the display,
///     then the home,
///     settings and data folder,
///     each on a line of its own;
///     empty text where they name no display.
///     `impl Fn(&str) -> Option<OsString>` is "any function from a name to a value or nothing".
/// Why:
///     The text is only compared,
///     never taken apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function desktopSessionNamedBy(variable: (name: string) => string | undefined): string;
/// ```
pub fn desktop_session_named_by(variable: impl Fn(&str) -> Option<OsString>) -> OsString {
    // What:     `.filter(...)` keeps a value only when it is not empty.
    // Why:      An empty variable means the same as none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const set = (name: string) => variable(name) || undefined;
    // ```
    let set = |name: &str| return variable(name).filter(|value| return !value.is_empty());
    // What:     `let Some(display) = set("WAYLAND_DISPLAY") else { return OsString::new(); };` takes a value out
    //           of an `Option`, or leaves with empty text.
    // Why:      On Linux the windows speak Wayland alone, so a display of another kind names no session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const display = set('WAYLAND_DISPLAY');
    // if (display === undefined) return '';
    // ```
    let Some(display) = set("WAYLAND_DISPLAY") else {
        return OsString::new();
    };
    let mut session = full_path_of_the_wayland_socket(display);
    // `.map(PathBuf::from)` turns the text into a path; `.unwrap_or_default()` is an empty path without one.
    let home = set("HOME").map(PathBuf::from).unwrap_or_default();
    // What:     `folder(name, usual)` is the folder the variable names when it is a full path, and otherwise the
    //           usual one below the home; `.is_some_and(...)` asks a question of a value that may be missing.
    // Why:      A program with the variable set to the usual folder and one without it have the same folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = (name, usual) => (isAbsolute(set(name) ?? '') ? set(name) : join(home, usual));
    // ```
    let folder = |name: &str, usual: &str| {
        return set(name)
            .map(PathBuf::from)
            .filter(|path| return path.is_absolute())
            .unwrap_or_else(|| return home.join(usual));
    };
    let settings = folder("XDG_CONFIG_HOME", ".config");
    let data = folder("XDG_DATA_HOME", ".local/share");
    // `[&home, ...]` lends the three paths; `.push(...)` appends to the text.
    for path in [&home, &settings, &data] {
        session.push("\n");
        session.push(path);
    }
    return session;
}

/// What:
///     The full path of the Wayland socket that `WAYLAND_DISPLAY` names.
/// Why:
///     Wayland allows both a full path and a name inside the runtime folder,
///     and the same display has to be named by the same text in the client and in the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullPathOfTheWaylandSocket(display: string): string;
/// ```
fn full_path_of_the_wayland_socket(display: OsString) -> OsString {
    // What:     `Path::new(&display)` views the text as a path; `.is_absolute()` asks whether it starts at the
    //           root.
    // Why:      A full path needs no folder in front.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isAbsolute(display)) return display;
    // ```
    if Path::new(&display).is_absolute() {
        return display;
    }
    // What:     `match` on the `Result`: with a folder, `.join` appends the name to it and `.into_os_string()`
    //           turns the path back into plain text; without one, the name stays as it is.
    // Why:      The name alone still tells two displays apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder === undefined ? display : join(folder, display);
    // ```
    match runtime_folder() {
        Ok(folder) => return folder.join(display).into_os_string(),
        Err(_) => return display,
    }
}

/// What:
///     `#[cfg(test)]` compiles the next line only for tests.
/// Why:
///     The rules above are tried with variables of the test's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A separate *.unit.test.ts file.
/// ```
#[cfg(test)]
#[path = "desktop_session_on_linux_tests.rs"]
mod desktop_session_on_linux_tests;
