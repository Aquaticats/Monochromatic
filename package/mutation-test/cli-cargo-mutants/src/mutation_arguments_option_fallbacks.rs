//! What:
//!  Shared fallback and error-text helpers for the launcher option parser.
//! Why:
//!  Flags and environment variables follow Node's nullish-coalescing rule,
//!  and every missing-argument error carries the same usage suffix.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // flag ?? environment[variable]
//! // `${message}\n\n${launcherUsage}`
//! ```

/// Import the environment map read by fallbacks.
use crate::mutation_arguments_launcher_options::Environment;
/// Import the usage text appended to required-option errors.
use crate::mutation_arguments_launcher_usage::launcher_usage;

/// What:
///  Read a flag or its environment fallback without treating empty text as absent.
/// Why:
///  The TypeScript nullish coalescing keeps an empty string and validates it later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// flag ?? environment[variable]
/// ```
pub fn flag_or_environment<'a>(
    flag: Option<&'a String>,
    environment: &'a Environment,
    variable: &str,
) -> Option<&'a str> {
    return match flag {
        Some(value) => Some(value.as_str()),
        None => environment.get(variable).map(String::as_str),
    };
}

/// What:
///  Return the launcher usage text after a required-option error sentence.
/// Why:
///  Every missing-argument rejection appends the same help text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${message}\n\n${launcherUsage}`
/// ```
pub fn with_usage(message: &str) -> String {
    return format!("{message}\n\n{}", launcher_usage());
}
