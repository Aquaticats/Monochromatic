//! Names the desktop session this program runs in,
//! so that a server opens no window for a link opened on another screen,
//! or with another user's folders.
//!
//! On Linux the desktop session is the display and the user's folders:
//! the full path of the Wayland socket,
//! and the home,
//! settings and data folder.
//! A display named by no Wayland variable is the usual socket `wayland-0` in the runtime folder when a socket
//! stands there,
//! as libwayland connects to it.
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
/// Ask a file whether it is a socket.
/// What:
///     `FileTypeExt` is the Unix addition to a file's kind that gives it `is_socket`,
///     because the standard library knows only file,
/// folder and symbolic link.
/// Why:
///     Only a socket named `wayland-0` in the runtime folder reaches a compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Stats } from 'node:fs';
/// ```
use std::os::unix::fs::FileTypeExt;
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

/// What:
///     The constant `wayland-0`:
///     the socket libwayland connects to when `WAYLAND_DISPLAY` is not set.
///     `&str` is borrowed text built into the program.
/// Why:
///     When that socket stands in `XDG_RUNTIME_DIR`,
///     it is this desktop's display.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USUAL_WAYLAND_SOCKET_NAME = 'wayland-0';
/// ```
const USUAL_WAYLAND_SOCKET_NAME: &str = "wayland-0";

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
///     Whether this program's environment offers a Wayland desktop:
///     `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` not empty,
///     or a socket named `wayland-0` in `XDG_RUNTIME_DIR`.
/// Why:
///     The windows speak Wayland alone,
///     so a start without one says what it needs instead of looking for an X11 server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const waylandDesktopIsAvailable = () => waylandDesktopNamedBy((name) => process.env[name]);
/// ```
pub fn wayland_desktop_is_available() -> bool {
    return wayland_desktop_named_by(|name| return std::env::var_os(name));
}

/// What:
///     Whether the variables `variable` read offer a Wayland desktop:
///     `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` not empty,
///     or a socket named `wayland-0` in `XDG_RUNTIME_DIR` when neither is set.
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
    if set("WAYLAND_DISPLAY").is_some() || set("WAYLAND_SOCKET").is_some() {
        return true;
    }
    // What:     `.is_some()` asks whether the usual socket stands in the runtime folder.
    // Why:      Without a variable libwayland still connects there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return usualWaylandSocketName(variable) !== undefined;
    // ```
    return usual_wayland_socket_name(&variable).is_some();
}

/// What:
///     Puts `WAYLAND_DISPLAY` into this process's environment when it names no display,
///     `WAYLAND_SOCKET` is not set,
///     and a socket named `wayland-0` stands in `XDG_RUNTIME_DIR`.
/// Why:
///     winit chooses its Wayland backend from `WAYLAND_DISPLAY` and `WAYLAND_SOCKET` alone,
///     and the picker's window cannot be made without it.
/// Gotcha:
///     It changes the environment,
///     so it runs before the program starts any thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nameTheUsualWaylandSocketForWinit(): void;
/// ```
pub fn name_the_usual_wayland_socket_for_winit() {
    // `|name| ...` is an arrow function reading one variable of this process as an `Option`, Rust's "a value or
    // nothing".
    let variable = |name: &str| return std::env::var_os(name);
    // `.filter(...)` keeps a value only when it is not empty.
    let set = |name: &str| return variable(name).filter(|value| return !value.is_empty());
    if set("WAYLAND_DISPLAY").is_some() || set("WAYLAND_SOCKET").is_some() {
        return;
    }
    // What:     `let Some(display) = ... else { return; };` takes the name out of an `Option`, or leaves.
    // Why:      Without such a socket no name is handed to the window system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const display = usualWaylandSocketName(variable);
    // if (display === undefined) return;
    // ```
    let Some(display) = usual_wayland_socket_name(&variable) else {
        return;
    };
    // What:     `unsafe { std::env::set_var(name, value) }` writes one variable of this process's environment.
    //           The `unsafe` keyword marks that the caller promises no other thread reads the environment meanwhile.
    // Why:      winit reads `WAYLAND_DISPLAY` when the window system is made.
    // Gotcha:   Rust 2024 makes changing the environment unsafe because another thread reading it at the same time
    //           is undefined behaviour.
    // SAFETY:   Each caller runs this before the program starts any thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.env.WAYLAND_DISPLAY = display;
    // ```
    unsafe {
        std::env::set_var("WAYLAND_DISPLAY", display);
    }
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
///     which is the usual `wayland-0` socket in the runtime folder when no Wayland variable names one,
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
    // What:     `wayland_display_named_by(&variable)` answers `WAYLAND_DISPLAY`, or the usual `wayland-0` socket
    //           in `XDG_RUNTIME_DIR` when a socket stands there and neither Wayland variable names a display.
    // Why:      On Linux the windows speak Wayland alone, and a program without the variable still sits at the
    //           desktop libwayland would connect to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const display = waylandDisplayNamedBy(variable);
    // if (display === undefined) return '';
    // ```
    let Some(display) = wayland_display_named_by(&variable) else {
        return OsString::new();
    };
    let mut session = full_path_of_the_wayland_socket(display, &variable);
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
///     The display that the variables name:
///     `WAYLAND_DISPLAY` when it is not empty,
///     else the usual socket `wayland-0` in `XDG_RUNTIME_DIR` when no `WAYLAND_SOCKET` is set and a socket stands
///     there,
///     and nothing when neither names one.
/// Why:
///     libwayland connects to the usual socket when the variable is unset,
///     so both programs of one desktop name it the same after one of them was started without the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waylandDisplayNamedBy(variable: (name: string) => string | undefined): string | undefined;
/// ```
fn wayland_display_named_by(variable: &impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    // `.filter(...)` keeps a value only when it is not empty.
    let set = |name: &str| return variable(name).filter(|value| return !value.is_empty());
    if let Some(display) = set("WAYLAND_DISPLAY") {
        return Some(display);
    }
    // What:     `if set("WAYLAND_SOCKET").is_some() { return None; }` leaves when a socket number names the display.
    // Why:      A display named by its socket number has no path, and the usual socket is not its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (set('WAYLAND_SOCKET') !== undefined) return undefined;
    // ```
    if set("WAYLAND_SOCKET").is_some() {
        return None;
    }
    return usual_wayland_socket_name(variable);
}

/// What:
///     The usual Wayland socket's name `wayland-0` when it is a socket in the runtime folder the variables name,
///     or nothing.
/// Why:
///     Only a real socket reaches a compositor;
///     a folder without `XDG_RUNTIME_DIR`,
///     an ordinary file of that name or no file offers no desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usualWaylandSocketName(variable: (name: string) => string | undefined): string | undefined {
///   const runtime = variable('XDG_RUNTIME_DIR');
///   if (runtime === undefined || !isAbsolute(runtime)) return undefined;
///   try { return statSync(join(runtime, 'wayland-0')).isSocket() ? 'wayland-0' : undefined; } catch { return undefined; }
/// }
/// ```
fn usual_wayland_socket_name(variable: &impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    // What:     `runtime_folder_named_by(variable)?` takes the runtime folder out of the `Option`; the `?` leaves
    //           this function with `None` when there is none.
    // Why:      Without such a folder no usual socket can stand there.
    // Gotcha:   `?` works only in a function that answers an `Option` or a `Result`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = runtimeFolderNamedBy(variable);
    // if (folder === undefined) return undefined;
    // ```
    let folder = runtime_folder_named_by(variable)?;
    let socket = folder.join(USUAL_WAYLAND_SOCKET_NAME);
    // What:     `std::fs::metadata(&socket)` asks the file's kind, following a symbolic link;
    //           `.is_ok_and(|metadata| ...)` is true only when that worked and `.file_type().is_socket()` holds.
    // Why:      An ordinary file or a name that is not there reaches no compositor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let standsASocket = false;
    // try { standsASocket = statSync(socket).isSocket(); } catch {}
    // if (!standsASocket) return undefined;
    // ```
    let stands_a_socket =
        std::fs::metadata(&socket).is_ok_and(|metadata| return metadata.file_type().is_socket());
    if !stands_a_socket {
        return None;
    }
    // What:     `Some(OsString::from(USUAL_WAYLAND_SOCKET_NAME))` wraps the socket's name as an owned value.
    // Why:      The session is named by the display's name, as `WAYLAND_DISPLAY` could name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return USUAL_WAYLAND_SOCKET_NAME;
    // ```
    return Some(OsString::from(USUAL_WAYLAND_SOCKET_NAME));
}

/// What:
///     The runtime folder the variables name,
///     when `XDG_RUNTIME_DIR` is not empty and is a full path.
///     `Option<PathBuf>` is "a folder or nothing".
/// Why:
///     A relative path would name a different folder in every current folder,
///     as the variable's specification says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeFolderNamedBy(variable: (name: string) => string | undefined): string | undefined {
///   const folder = variable('XDG_RUNTIME_DIR');
///   return folder !== undefined && isAbsolute(folder) ? folder : undefined;
/// }
/// ```
fn runtime_folder_named_by(variable: &impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    // `.map(PathBuf::from)` turns the value into a path; `.filter(|folder| ...)` keeps it when `.is_absolute()` holds.
    return variable("XDG_RUNTIME_DIR")
        .filter(|value| return !value.is_empty())
        .map(PathBuf::from)
        .filter(|folder| return folder.is_absolute());
}

/// What:
///     The full path of the Wayland socket that `display` names.
/// Why:
///     Wayland allows both a full path and a name inside the runtime folder,
///     and the same display has to be named by the same text in the client and in the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullPathOfTheWaylandSocket(display: string, variable: (name: string) => string | undefined): string;
/// ```
fn full_path_of_the_wayland_socket(
    display: OsString,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> OsString {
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
    // What:     `match` on the `Option`: with a folder, `.join` appends the name to it and `.into_os_string()`
    //           turns the path back into plain text; without one, the name stays as it is.
    // Why:      The name alone still tells two displays apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder === undefined ? display : join(folder, display);
    // ```
    match runtime_folder_named_by(variable) {
        Some(folder) => return folder.join(display).into_os_string(),
        None => return display,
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
