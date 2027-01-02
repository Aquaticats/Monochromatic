//! What:
//!     Reads one limit in milliseconds from an environment variable,
//!     or answers the limit the caller names.
//! Why:
//!     Every provider lets a variable shorten its waits,
//!     so that a test needs no real minute,
//!     and all of them read it as today's program does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const configured = Math.trunc(Number(process.env[variable] ?? ''));
//! return Number.isFinite(configured) && configured > 0 ? configured : fallback;
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each command reads its own limit from the environment of who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Trims what JavaScript's `Number` ignores around a number.
use monochromatic_javascript_text::trim_javascript;

/// Read a limit from a variable's text.
/// What:
///     `fn milliseconds_of_text(raw: &str, fallback: u64) -> u64` cuts the number toward zero as `Math.trunc` does,
///     and answers the fallback for anything that is no number above zero.
/// Why:
///     A wrong value must never turn a limit off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function millisecondsOfText(raw: string, fallback: number): number { ... }
/// ```
fn milliseconds_of_text(
    raw: &str,
    fallback: u64,
) -> u64 {
    return match trim_javascript(raw).parse::<f64>() {
        Ok(number) if number.is_finite() && number >= 1.0 => number as u64,
        _other => fallback,
    };
}

/// Read a limit from an environment variable.
/// What:
///     `pub(crate) fn positive_milliseconds(variable: &str, fallback: u64) -> u64` reads the variable once for each call.
/// Why:
///     One reader keeps every provider's limits alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function positiveMilliseconds(variable: string, fallback: number): number { ... }
/// ```
pub(crate) fn positive_milliseconds(
    variable: &str,
    fallback: u64,
) -> u64 {
    return positive_milliseconds_for(&WhoAsked::of_this_process(), variable, fallback);
}

/// Read a limit from who asked's environment.
/// What:
///     `positive_milliseconds_for` reads one variable from who asked and answers the limit or fallback.
///     Its sibling `positive_milliseconds` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server may set different limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function positiveMillisecondsFor(who, variable, fallback) { ... }
/// ```
pub(crate) fn positive_milliseconds_for(
    who: &WhoAsked,
    variable: &str,
    fallback: u64,
) -> u64 {
    return milliseconds_of_text(who.environment_text(variable).unwrap_or_default(), fallback);
}

/// Checks which texts are a limit and which keep the caller's.
#[cfg(test)]
#[path = "positive_milliseconds_from_the_environment_tests.rs"]
mod tests;
