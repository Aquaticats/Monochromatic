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
    let offered = |variables: &[(&str, &str)]| {
        return wayland_desktop_named_by(|name| {
            return variables
                .iter()
                .find(|(key, _)| return *key == name)
                .map(|(_, value)| return OsString::from(value));
        });
    };
    assert!(offered(&[WAYLAND]));
    assert!(offered(&[("WAYLAND_SOCKET", "3")]));
    assert!(!offered(&[("WAYLAND_DISPLAY", ""), ("WAYLAND_SOCKET", "")]));
    assert!(!offered(&[("WAYLAND_DISPLAY", "")]));
    assert!(!offered(&[("DISPLAY", ":1")]));
    assert!(!offered(&[]));
}
