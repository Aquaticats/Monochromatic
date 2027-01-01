//! Checks which variable gives the client its focus permission.

/// The function under test.
/// What:
///     `super::` starts a path at the module that declares this one.
/// Why:
///     Every test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { permissionNamedBy } from './picker_client_focus_permission_on_linux.ts';
/// ```
use super::permission_named_by;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is a value of the environment.
/// Why:
///     The function answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;

/// What:
///     The permission read from made-up variables.
///     `&[(&str, &str)]` lends a list of pairs of borrowed texts.
/// Why:
///     No test changes this process's environment,
///     which the other tests read at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const permissionFrom = (variables: [string, string][]) => permissionNamedBy((name) => Object.fromEntries(variables)[name]);
/// ```
fn permission_from(variables: &[(&str, &str)]) -> OsString {
    // What:     `.iter().find(|(key, _)| ...)` answers the first pair whose key matches; `.map(|(_, value)| ...)`
    //           turns the pair into its value, converted by `.into()` to `OsString`.
    // Why:      This is a lookup in a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return variables.find(([key]) => key === name)?.[1];
    // ```
    return permission_named_by(|name| {
        return variables
            .iter()
            .find(|(key, _)| return *key == name)
            .map(|(_, value)| return (*value).into());
    });
}

/// What:
///     Wayland's activation token is used,
///     an empty one is passed over,
///     and an older X11 startup identifier gives no permission.
/// Why:
///     The window speaks Wayland alone and takes the focus permission only from Wayland's variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the activation token is used', () => { });
/// ```
#[test]
fn the_activation_token_is_used_and_empty_text_and_a_startup_identifier_are_no_permission() {
    // `assert_eq!` fails unless the two are equal; the `!` marks a macro, code that writes code.
    assert_eq!(
        permission_from(&[("XDG_ACTIVATION_TOKEN", "token")]),
        "token"
    );
    assert_eq!(permission_from(&[("XDG_ACTIVATION_TOKEN", "")]), "");
    assert_eq!(permission_from(&[("DESKTOP_STARTUP_ID", "startup")]), "");
    assert_eq!(permission_from(&[]), "");
}
