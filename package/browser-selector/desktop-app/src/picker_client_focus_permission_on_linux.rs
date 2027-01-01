//! The permission to take the keyboard focus that the desktop gave this program,
//! as Linux desktops hand it over:
//! in the environment.
//! The client puts it into its request,
//! and the server's new window uses it.

/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is a value of the environment,
///     which need not be valid Unicode.
///     Its siblings are `String` (always valid UTF-8) and the borrowed `OsStr`.
/// Why:
///     The request carries the permission exactly as it arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;

/// What:
///     The variable that holds Wayland's activation token.
///     `&str` is borrowed text.
/// Why:
///     The window speaks Wayland alone,
///     and a desktop hands the permission in this variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACTIVATION_TOKEN_VARIABLE = 'XDG_ACTIVATION_TOKEN';
/// ```
pub(crate) const ACTIVATION_TOKEN_VARIABLE: &str = "XDG_ACTIVATION_TOKEN";

/// What:
///     The permission this process was started with,
///     or empty text when it has none.
///     `pub(crate)` offers it to the other files of this program.
/// Why:
///     The window the server opens may take the focus only with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function focusPermissionOfThisProcess(): string;
/// ```
pub(crate) fn of_this_process() -> OsString {
    // What:     `permission_named_by` is given `std::env::var_os`, the function that reads one variable as an
    //           `Option`, Rust's "a value or nothing". A function's name without `()` passes the function itself.
    // Why:      A test hands in values of its own in that place, so no test changes the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return permissionNamedBy((name) => process.env[name]);
    // ```
    return permission_named_by(|name| return std::env::var_os(name));
}

/// What:
///     The value `read` answers for Wayland's activation token when it is not empty,
///     or empty text.
///     `impl Fn(&str) -> Option<OsString>` is any function or closure that takes a name and answers
///     "a value or nothing".
/// Why:
///     A variable set to nothing gives no permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permissionNamedBy(read: (name: string) => string | undefined): string;
/// ```
fn permission_named_by(read: impl Fn(&str) -> Option<OsString>) -> OsString {
    // What:     `.filter(|value| ...)` keeps a value only when the test holds; `|value| ...` is an arrow function
    //           with its parameter between the bars, and `!` is "not". `.unwrap_or_default()` is `.unwrap()` with
    //           the empty text for "nothing".
    // Why:      An empty variable gives no permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return read('XDG_ACTIVATION_TOKEN') || '';
    // ```
    return read(ACTIVATION_TOKEN_VARIABLE)
        .filter(|value| return !value.is_empty())
        .unwrap_or_default();
}

/// What:
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path = "..."] mod ...;` makes the named file a module of this one.
/// Why:
///     The tests of this file stand beside it,
///     and see its private names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A separate *.unit.test.ts file.
/// ```
#[cfg(test)]
#[path = "picker_client_focus_permission_on_linux_tests.rs"]
mod picker_client_focus_permission_on_linux_tests;
