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

/// The function under test,
/// from the file beside this one.
use super::desktop_session_named_by;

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

/// Two X11 displays of one user are two sessions,
/// a Wayland display goes before an X11 one,
/// and no display is no session.
#[test]
fn x11_displays_tell_sessions_apart_where_there_is_no_wayland_display() {
    let first = session(&[("DISPLAY", ":1"), HOME]);
    assert_ne!(first, session(&[("DISPLAY", ":2"), HOME]));
    assert_ne!(first, session(&[WAYLAND, ("DISPLAY", ":1"), HOME]));
    assert_eq!(
        session(&[WAYLAND, ("DISPLAY", ":1"), HOME]),
        session(&[WAYLAND, HOME])
    );
    assert_eq!(session(&[HOME]), OsString::new());
}
