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
    return milliseconds_of_text(
        std::env::var(variable).unwrap_or_default().as_str(),
        fallback,
    );
}

/// Checks which texts are a limit and which keep the caller's.
#[cfg(test)]
#[path = "positive_milliseconds_from_the_environment_tests.rs"]
mod tests;
