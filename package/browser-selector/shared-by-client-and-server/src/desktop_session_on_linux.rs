//! Names the desktop session this program runs in,
//! so that a server opens no window for a link opened on another screen.
//!
//! On Linux the desktop session is the Wayland display,
//! named here by the full path of its socket.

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
///     The full path of the Wayland socket this program would draw on,
///     or empty text where the environment names none.
/// Why:
///     The client puts it into its request and the server compares it with its own.
///     Both call this function,
///     so they name one display the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function desktopSessionOfThisProcess(): string;
/// ```
pub fn desktop_session_of_this_process() -> OsString {
    // What:     `std::env::var_os` reads one variable as an `Option`, Rust's "a value or nothing".
    //           `.filter(...)` keeps it only when it is not empty; `|value| ...` is an arrow function with its
    //           parameter between the bars. `let Some(display) = ... else { ... };` takes the value out, or
    //           runs the block, which must leave the function. `OsString::new()` is empty text.
    // Why:      A program outside a Wayland session has no display to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const display = process.env.WAYLAND_DISPLAY || undefined;
    // if (display === undefined) return '';
    // ```
    let Some(display) =
        std::env::var_os("WAYLAND_DISPLAY").filter(|value| return !value.is_empty())
    else {
        return OsString::new();
    };
    // What:     `Path::new(&display)` views the text as a path; `.is_absolute()` asks whether it starts at the
    //           root.
    // Why:      Wayland allows both a full path and a name inside the runtime folder.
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
    // Why:      The same display has to be named by the same text in the client and in the server.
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
