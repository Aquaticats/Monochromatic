//! When two programs are in the same desktop session and when they are not.

/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is what a variable of the environment holds.
/// Why:
///     The variables here are the test's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// An owned path.
/// What:
///     `PathBuf` is a path this test owns,
///     the sibling of the borrowed `Path`.
/// Why:
///     Each test makes a runtime folder of its own for a socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// The function under test,
/// from the file beside this one.
use super::desktop_session_named_by;
/// Whether a Wayland display is offered,
/// from the file beside this one.
use super::wayland_desktop_named_by;

/// What:
///     The session of a program whose environment holds these variables and no others.
///     `&[(&str, &str)]` lends a list of names with values.
/// Why:
///     Each test says only what differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const session = (variables: [string, string][]) => desktopSessionNamedBy((name) => new Map(variables).get(name));
/// ```
fn session(variables: &[(&str, &str)]) -> OsString {
    return desktop_session_named_by(|name| {
        // `.find(...)` answers the first pair with this name; `.map(...)` takes its value.
        return variables
            .iter()
            .find(|(key, _)| return *key == name)
            .map(|(_, value)| return OsString::from(value));
    });
}

/// The Wayland display of the tests.
const WAYLAND: (&str, &str) = ("WAYLAND_DISPLAY", "/run/a/wayland-0");
/// Its user's home.
const HOME: (&str, &str) = ("HOME", "/home/a");

/// What:
///     A folder of this test's own inside the runtime folder the test process was given.
///     `&str` is the folder's last part.
/// Why:
///     A socket named `wayland-0` is made here and never in the runtime folder of the person running the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeFolder(name: string): string;
/// ```
fn runtime_folder(name: &str) -> PathBuf {
    // `.expect(...)` takes the value out of the result or stops the test with the words.
    let fresh = std::env::var_os("XDG_RUNTIME_DIR").expect("the test has a runtime folder");
    // `.join(name)` appends the folder's last part; `create_dir_all` makes it and any parent.
    let folder = PathBuf::from(fresh).join(name);
    std::fs::create_dir_all(&folder).expect("make a runtime folder of this test");
    return folder;
}

/// What:
///     Whether the variables name a Wayland desktop,
///     through `wayland_desktop_named_by`.
///     `&[(&str, &str)]` lends a list of names with values.
/// Why:
///     Two tests ask it about the variables of a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offered = (variables: [string, string][]) => waylandDesktopNamedBy((name) => new Map(variables).get(name));
/// ```
fn offered(variables: &[(&str, &str)]) -> bool {
    return wayland_desktop_named_by(|name| {
        return variables
            .iter()
            .find(|(key, _)| return *key == name)
            .map(|(_, value)| return OsString::from(value));
    });
}

/// A program with another home is in another session:
/// it has other browsers and profiles.
#[test]
fn another_home_or_settings_or_data_folder_is_another_session() {
    let desktop = session(&[WAYLAND, HOME]);
    for other in [
        ("HOME", "/tmp/disposable"),
        ("XDG_CONFIG_HOME", "/tmp/settings"),
        ("XDG_DATA_HOME", "/tmp/data"),
    ] {
        // The first pair with a name wins, so the other home stands before the usual one.
        assert_ne!(session(&[other, WAYLAND, HOME]), desktop, "{other:?}");
    }
}

/// The usual folders named by their variables,
/// empty variables and names that are no full path change nothing.
#[test]
fn the_same_folders_said_another_way_are_the_same_session() {
    let desktop = session(&[WAYLAND, HOME]);
    for same in [
        ("XDG_CONFIG_HOME", "/home/a/.config"),
        ("XDG_DATA_HOME", "/home/a/.local/share"),
        ("XDG_CONFIG_HOME", ""),
        ("XDG_CONFIG_HOME", "settings"),
    ] {
        assert_eq!(session(&[same, WAYLAND, HOME]), desktop, "{same:?}");
    }
}

/// A Wayland display names the session,
/// an X11 display alone names none,
/// and an X11 display beside a Wayland display changes nothing.
#[test]
fn only_a_wayland_display_names_a_session() {
    let desktop = session(&[WAYLAND, HOME]);
    assert_eq!(session(&[("DISPLAY", ":1"), HOME]), OsString::new());
    assert_eq!(session(&[("DISPLAY", ":2"), HOME]), OsString::new());
    assert_eq!(session(&[WAYLAND, ("DISPLAY", ":1"), HOME]), desktop);
    assert_eq!(session(&[HOME]), OsString::new());
}

/// What:
///     A Wayland display is offered by either Wayland variable when it is not empty;
///     an X11 display and empty variables offer none.
/// Why:
///     The window programs refuse to start where no Wayland desktop is offered,
///     even when `DISPLAY` is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only Wayland display variables offer a Wayland desktop', () => { });
/// ```
#[test]
fn only_wayland_display_variables_offer_a_wayland_desktop() {
    assert!(offered(&[WAYLAND]));
    assert!(offered(&[("WAYLAND_SOCKET", "3")]));
    assert!(!offered(&[("WAYLAND_DISPLAY", ""), ("WAYLAND_SOCKET", "")]));
    assert!(!offered(&[("WAYLAND_DISPLAY", "")]));
    assert!(!offered(&[("DISPLAY", ":1")]));
    assert!(!offered(&[]));
}

/// What:
///     A program without `WAYLAND_DISPLAY` or `WAYLAND_SOCKET`,
///     where a real socket named `wayland-0` stands in
///     `XDG_RUNTIME_DIR`,
///     sits at the session of that display and is offered a Wayland desktop.
///     Empty Wayland variables mean the same as missing ones.
/// Why:
///     libwayland connects to `wayland-0` in `XDG_RUNTIME_DIR` when the variable is unset,
///     so a link opened by a program that handed no wayland variable on belongs to the desktop that runs there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the usual socket stands for a missing or empty variable', () => { });
/// ```
#[test]
fn the_usual_socket_wayland_0_stands_for_a_missing_or_empty_variable() {
    let runtime = runtime_folder("usual-socket-stands");
    // A listening socket at `wayland-0` is kept alive by this binding for the test's length.
    let _socket = std::os::unix::net::UnixListener::bind(runtime.join("wayland-0"))
        .expect("bind a socket named wayland-0");
    let runtime_text = runtime.to_str().expect("a UTF-8 runtime folder");
    let usual = runtime.join("wayland-0");
    let usual_text = usual.to_str().expect("a UTF-8 socket path");
    let desktop = session(&[("WAYLAND_DISPLAY", usual_text), HOME]);
    for variables in [
        vec![("XDG_RUNTIME_DIR", runtime_text), HOME],
        vec![
            ("WAYLAND_DISPLAY", ""),
            ("WAYLAND_SOCKET", ""),
            ("XDG_RUNTIME_DIR", runtime_text),
            HOME,
        ],
    ] {
        assert_eq!(session(&variables), desktop, "{variables:?}");
        assert!(offered(&variables), "{variables:?}");
    }
    // With `WAYLAND_SOCKET` naming the display, the usual socket is not taken and the session has no path.
    assert_eq!(
        session(&[
            ("WAYLAND_SOCKET", "3"),
            ("XDG_RUNTIME_DIR", runtime_text),
            HOME
        ]),
        OsString::new()
    );
}

/// What:
///     An ordinary file named `wayland-0` in `XDG_RUNTIME_DIR` names no session and offers no Wayland desktop.
/// Why:
///     Only a socket reaches a compositor,
///     so a file of that name must still bring the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an ordinary file named wayland-0 is no socket', () => { });
/// ```
#[test]
fn an_ordinary_file_named_wayland_0_offers_no_desktop() {
    let runtime = runtime_folder("usual-file");
    std::fs::write(runtime.join("wayland-0"), b"").expect("write an ordinary file");
    let runtime_text = runtime.to_str().expect("a UTF-8 runtime folder");
    let variables = [("XDG_RUNTIME_DIR", runtime_text), HOME];
    assert_eq!(session(&variables), OsString::new());
    assert!(!offered(&variables));
}

/// What:
///     With `WAYLAND_DISPLAY` set to `wayland-1`,
///     a socket named `wayland-0` in the same runtime folder does not
///     replace the desktop the variable names.
/// Why:
///     Two desktops of one person are told apart by the variable,
///     and a link of one never reaches the other's server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an explicit display is not replaced by the usual socket', () => { });
/// ```
#[test]
fn an_explicit_wayland_display_is_not_replaced_by_the_usual_socket() {
    let runtime = runtime_folder("two-desktops");
    let _socket = std::os::unix::net::UnixListener::bind(runtime.join("wayland-0"))
        .expect("bind a socket named wayland-0");
    let runtime_text = runtime.to_str().expect("a UTF-8 runtime folder");
    let other = runtime.join("wayland-1");
    let other_text = other.to_str().expect("a UTF-8 display path");
    let explicit = session(&[
        ("WAYLAND_DISPLAY", "wayland-1"),
        ("XDG_RUNTIME_DIR", runtime_text),
        HOME,
    ]);
    assert_eq!(explicit, session(&[("WAYLAND_DISPLAY", other_text), HOME]));
    assert_ne!(
        explicit,
        session(&[("XDG_RUNTIME_DIR", runtime_text), HOME])
    );
}
