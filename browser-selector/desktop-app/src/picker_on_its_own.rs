//! The picker that runs on its own:
//! one process for one link or file,
//! without a server.
//! A choice opens the browser from this process,
//! which then ends.
//! The server program is this when its first argument says so,
//! which is what the client runs where it cannot use a server.

/// A borrowed piece of the operating system's text.
/// What:
///     `OsStr` is text which need not be valid Unicode.
///     Its siblings are `str` and the owned `OsString`.
/// Why:
///     The first argument is compared with `--help` without being decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is the owned form of `OsStr`.
/// Why:
///     The arguments are collected into a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;

/// The desktop's color scheme,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top;
///     `::` walks a path of names,
///     as `.` walks an object.
/// Why:
///     The first frame must carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as colorScheme from './color_scheme_from_the_desktop_portal_on_linux.ts';
/// ```
use crate::color_scheme;
/// The picker window and what it shows.
/// What:
///     The module `picker_window` of this crate.
/// Why:
///     The server's windows are made by the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pickerWindow from './picker_window.ts';
/// ```
use crate::picker_window;
/// The desktop session this program runs in.
/// What:
///     The shared crate's module that names it and says whether the desktop offers Wayland.
/// Why:
///     The window speaks Wayland alone and says what it needs when there is none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as desktopSession from '@monochromatic-dev/browser-selector-shared/desktop-session';
/// ```
use browser_selector_shared_by_client_and_server::desktop_session;

/// The methods every Slint window has.
/// What:
///     `ComponentHandle` is Slint's trait (a set of methods,
///     like a TS interface) with `as_weak`,
///     `run` and `hide`.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BrowserWindow } from 'electron';
/// ```
use slint::ComponentHandle;

/// What:
///     Shows a picker with its actions bound to the one request of this process.
///     `arguments` are the command line's arguments after the program's own words;
///     `Vec<OsString>` is an owned list of owned texts.
///     `anyhow::Result<()>` is "done,
///     or any failure with its explanation".
/// Why:
///     Every desktop invocation gives the user a choice,
///     even for a single installed browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function run(argumentsGiven: string[]): void;
/// ```
pub fn run(arguments: Vec<OsString>) -> anyhow::Result<()> {
    // What:     `.into_iter()` turns the list into a cursor that hands over one element at a time, and `.next()`
    //           takes the first one as an `Option`, "a value or nothing".
    // Why:      `--help` is looked for before anything else. Paths do not need to be UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, ...rest] = argumentsGiven;
    // ```
    let mut rest = arguments.into_iter();
    let first = rest.next();
    // What:     `.as_deref()` lends the text inside the `Option`, and `Some(...)` is its "there is a value" case.
    //           `OsStr::new("--help")` views the fixed text as operating system text.
    // Why:      Help is printed without opening a window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first === '--help') { console.log(usage); return; }
    // ```
    if first.as_deref() == Some(OsStr::new("--help")) {
        // `println!` prints a line; the `!` marks a macro, code that writes code.
        println!("Usage: monochromatic-browser-selector URL-or-file");
        return Ok(());
    }
    // What:     `.as_deref()` lends the text inside the `Option`; `OsStr::new("--version")` views the fixed text as
    //           operating system text.
    // Why:      The version is printed without opening a window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first === '--version') { console.log(`${name} ${version}`); return; }
    // ```
    if first.as_deref() == Some(OsStr::new("--version")) {
        // `println!` prints a line on standard output; `env!("CARGO_PKG_VERSION")` is the package's version,
        // read while the program is compiled.
        println!(
            "monochromatic-browser-selector {}",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    // What:     `desktop_session::wayland_desktop_is_available()` is true when `WAYLAND_DISPLAY` or
    //           `WAYLAND_SOCKET` names a Wayland display, or when a socket named `wayland-0` stands in
    //           `XDG_RUNTIME_DIR`; `anyhow::anyhow!(...)` builds the failure the words tell; `Err(...)` is that
    //           failure, which `?` would return and this `return Err` returns at once.
    // Why:      The window speaks Wayland alone, so a start without one says what it needs before reading the
    //           portal or making Slint's context, even when `DISPLAY` offers an X11 display.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!desktopSession.waylandDesktopIsAvailable()) return fail(desktopSession.NEEDS_WAYLAND_DESKTOP);
    // ```
    if !desktop_session::wayland_desktop_is_available() {
        return Err(anyhow::anyhow!(desktop_session::NEEDS_WAYLAND_DESKTOP));
    }
    // What:     `desktop_session::name_the_usual_wayland_socket_for_winit()` writes `WAYLAND_DISPLAY` when the
    //           process has no Wayland variable and a socket named `wayland-0` stands in `XDG_RUNTIME_DIR`.
    // Why:      winit reads only the variables when it chooses the Wayland backend, and this runs before any thread
    //           starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desktopSession.nameTheUsualWaylandSocketForWinit();
    // ```
    desktop_session::name_the_usual_wayland_socket_for_winit();

    // What:     The portal's answer is read first, then Slint's context (its global state) is made or reused and
    //           given the scheme. `.map_err(|error| ...)` turns Slint's error into `anyhow`'s, with the arrow
    //           function's parameter between the bars, and `?` returns it at once.
    // Why:      The window is mapped with the desktop's color scheme from its first frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ensureContext().colorScheme = colorSchemeOfTheDesktop();
    // ```
    let scheme = color_scheme::color_scheme_of_the_desktop();
    let context = slint::private_unstable_api::ensure_context()
        .map_err(|error| return anyhow::anyhow!("{error}"))?;
    context.set_color_scheme(scheme);

    // What:     `first.into_iter()` walks zero or one argument, `.chain(rest)` appends the others, and
    //           `.collect()` gathers them into a list. `Vec<OsString>` is that list's type.
    // Why:      The content depends on how many there are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = first === undefined ? [] : [first, ...rest];
    // ```
    let given: Vec<OsString> = first.into_iter().chain(rest).collect();
    // `&given` lends the list; `gio::glib::current_dir()` is the folder relative paths are read against.
    let content = picker_window::content_for(&given, &gio::glib::current_dir());
    let picker =
        picker_window::new_picker(&content).map_err(|error| return anyhow::anyhow!("{error}"))?;
    // What:     `let picker_window::Content { address, choices, .. } = content;` takes two parts out of the record
    //           and drops the rest.
    // Why:      The action below keeps them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { address, choices } = content;
    // ```
    let picker_window::Content {
        address,
        choices,
        ..
    } = content;
    // What:     `.as_weak()` is a handle that does not keep the window alive.
    // Why:      The window keeps the action, so a strong handle would keep itself alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = new WeakRef(picker);
    // ```
    let window = picker.as_weak();
    // What:     `move |index| { ... }` is an arrow function that takes over the values it names.
    // Why:      It runs when a row is chosen, after this function's locals would be out of reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.onOpenChoice((index) => { });
    // ```
    picker.on_open_choice(move |index| {
        // What:     `let Ok(row) = usize::try_from(index) else { return; };` converts the window's whole number into
        //           `usize`, the type lists are indexed with (not `i32`), or leaves when it is negative.
        // Why:      The markup counts in `i32`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index < 0) return;
        // ```
        let Ok(row) = usize::try_from(index) else {
            return;
        };
        // `.get(row)` answers the row or nothing.
        let Some(choice) = choices.get(row) else {
            return;
        };
        // `if let Err(error) = ...` runs the block when opening failed; `&address` lends the address.
        if let Err(error) = choice.open(&address) {
            // What:     `window.upgrade()` answers the window while it still exists.
            // Why:      The message goes into it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const picker = window.deref(); if (picker) picker.message = couldNotOpen(choice.label, String(error));
            // ```
            if let Some(picker_window) = window.upgrade() {
                picker_window.set_message(picker_window::could_not_open(
                    &choice.label,
                    &error.to_string(),
                ));
            }
            return;
        }
        // `&& let` runs the block when the window still exists and hiding it fails.
        if let Some(picker_window) = window.upgrade()
            && let Err(error) = picker_window.hide()
        {
            picker_window.set_message(error.to_string().into());
        }
    });
    let cancel_window = picker.as_weak();
    picker.on_cancel(move || {
        if let Some(picker_window) = cancel_window.upgrade()
            && let Err(error) = picker_window.hide()
        {
            picker_window.set_message(error.to_string().into());
        }
    });
    // `run` shows the window and returns when it is closed.
    picker
        .run()
        .map_err(|error| return anyhow::anyhow!("{error}"))?;
    return Ok(());
}
