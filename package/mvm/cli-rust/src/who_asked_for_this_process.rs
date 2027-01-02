//! What:
//!     Builds who asked from this process's own facts.
//! Why:
//!     `main` builds the process's value once at the program start,
//!     and the compatibility paths of providers not moved yet build it at their call,
//!     so no file of the command folders names `of_this_process`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function whoAskedForThisProcess() { return WhoAsked.ofThisProcess(); }
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds one caller's words,
/// environment,
/// folder,
/// home,
/// streams and ending request.
///     Its sibling is the server's value built from one request's parts.
/// Why:
///     This file is the one place that builds the process's value from this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Build who asked from this process's facts.
/// What:
///     `who_asked_for_this_process` calls `WhoAsked::of_this_process()` to copy this process's words,
///     environment,
///     folder,
///     home,
///     streams and ending request.
///     Its sibling is `WhoAsked::from_parts`,
/// which a server and a test build from parts.
/// Why:
///     `main` builds the process's value once at the program start,
///     and the compatibility paths of providers not moved yet build it at their call,
///     so no file of the command folders names `of_this_process`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoAskedForThisProcess() { return WhoAsked.ofThisProcess(); }
/// ```
pub fn who_asked_for_this_process() -> WhoAsked {
    return WhoAsked::of_this_process();
}
