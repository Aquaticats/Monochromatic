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
///     The variables that can hold the permission,
///     the one to use first at the front:
///     Wayland's activation token,
///     then the startup identifier of the older way.
///     `[&str; 2]` is a list of exactly two borrowed texts.
/// Why:
///     A desktop sets one of them,
///     or both for programs of either kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VARIABLES = ['XDG_ACTIVATION_TOKEN', 'DESKTOP_STARTUP_ID'] as const;
/// ```
pub(crate) const VARIABLES: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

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
    // What:     `first_set` is given `std::env::var_os`, the function that reads one variable as an `Option`, Rust's
    //           "a value or nothing". A function's name without `()` passes the function itself.
    // Why:      A test hands in values of its own in that place, so no test changes the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return firstSet((name) => process.env[name]);
    // ```
    return first_set(|name| return std::env::var_os(name));
}

/// What:
///     The value of the first of `VARIABLES` that `read` answers with a text that is not empty,
///     or empty text.
///     `impl Fn(&str) -> Option<OsString>` is any function or closure that takes a name and answers
///     "a value or nothing".
/// Why:
///     A variable set to nothing gives no permission,
///     so the next one is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstSet(read: (name: string) => string | undefined): string;
/// ```
fn first_set(read: impl Fn(&str) -> Option<OsString>) -> OsString {
    // `for name in VARIABLES` walks the two names in their order.
    for name in VARIABLES {
        // What:     `if let Some(value) = ...` runs the block when there is a value, naming it `value`.
        //           `.filter(|value| ...)` keeps a value only when the test holds; `|value| ...` is an arrow function
        //           with its parameter between the bars, and `!` is "not".
        // Why:      See the function's own comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = read(name); if (value !== undefined && value !== '') return value;
        // ```
        if let Some(value) = read(name).filter(|value| return !value.is_empty()) {
            return value;
        }
    }
    // `OsString::new()` is empty text; `::` walks a path of names, as `.` walks an object.
    return OsString::new();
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
