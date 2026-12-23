//! What:
//!     Naming the program a person should type in one screen line,
//!     with its full path quoted when the path has spaces.
//! Why:
//!     After going back the word `wfwc` starts the older program,
//!     so the screen must name the new program the person started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programInvocation(program: string, argumentsText: string): string
//! ```

/// What:
///     `program_invocation` writes one program path with optional arguments as it can be typed.
/// Why:
///     A path with spaces is wrapped in quotes,
///     while a path without spaces and an empty argument list stays the plain path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programInvocation(program: string, argumentsText: string): string {
///   const quoted = program.includes(' ') ? `"${program}"` : program;
///   return argumentsText.length === 0 ? quoted : `${quoted} ${argumentsText}`;
/// }
/// ```
pub fn program_invocation(
    program: &str,
    arguments_text: &str,
) -> String {
    // `quoted` adds quotes only when the path has a space, as a command line needs it.
    let quoted: String = if program.contains(' ') {
        format!("\"{program}\"")
    } else {
        program.to_string()
    };
    if arguments_text.is_empty() {
        // An empty tail returns the quoted program alone.
        return quoted;
    }
    // A non-empty tail follows the quoted program after one space.
    return format!("{quoted} {arguments_text}");
}
