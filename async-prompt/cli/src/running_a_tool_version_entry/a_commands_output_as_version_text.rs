//! What:
//! Turns what a tool command printed into the version text an entry shows.
//! Why:
//! Starship reads stdout when it is non-empty and stderr otherwise,
//! refuses output that is not valid UTF-8,
//! and keeps an output pattern's first capture group or its whole match.
//! A child that printed nothing gives no result.
//! The chosen text is then made visible for the terminal,
//! because a tool's output is text nobody vetted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function versionTextFromOutput(
//!   stdout: Buffer,
//!   stderr: Buffer,
//!   outputPattern?: OutputPattern,
//! ): string | undefined;
//! ```

/// Import the checked text conversion.
/// What:
/// `from_utf8` reads a byte slice as UTF-8 text and returns a `Result`,
/// giving an error when the bytes are not valid UTF-8.
/// Why:
/// A command's output arrives as bytes,
/// and Starship refuses output it cannot decode as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = buffer.toString('utf8');
/// // Node replaces invalid bytes; this check rejects them instead.
/// ```
use std::str::from_utf8;

/// What:
/// Import the compiled output pattern type.
/// `OutputPattern` is the pattern and its source text,
/// or `None` when the entry has no pattern.
/// Why:
/// The pattern is applied here so the runner and the tests share one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type OutputPattern } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::OutputPattern;

/// What:
/// Import the function that replaces hidden characters with visible names.
/// `visible` is this package's rule for text a terminal receives,
/// defined in the text-safety folder.
/// Why:
/// A tool's output can hold escape sequences or control characters,
/// and the design replaces every such character with a visible name before any layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// What:
/// Turns one finished command's two output streams into the version text.
/// `Option<String>` is the text or `None` when the output is not UTF-8,
/// matches nothing,
/// or is empty.
/// Why:
/// The prompt shows only the kept text of a successful command,
/// and a command that printed nothing has no value to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionTextFromOutput(stdout: Buffer, stderr: Buffer, outputPattern?: OutputPattern): string | undefined {
///   const out = decodeUtf8(stdout);
///   const err = decodeUtf8(stderr);
///   if (out === undefined || err === undefined) return undefined;
///   const chosen = out.length === 0 ? err : out;
///   if (outputPattern === undefined) {
///     const trimmed = chosen.trim();
///     return trimmed === '' ? undefined : visible(trimmed);
///   }
///   const value = outputPattern.valueIn(chosen);
///   return value === undefined || value === '' ? undefined : visible(value);
/// }
/// ```
pub fn version_text_from_output(
    stdout: &[u8],
    stderr: &[u8],
    output_pattern: Option<&OutputPattern>,
) -> Option<String> {
    // What:
    // `from_utf8(stdout)` checks the bytes and borrows them as `&str`.
    // `.ok()` drops the error into `None`,
    // and the first `?` returns `None` from this function when stdout is not UTF-8.
    // Why:
    // Starship's command runner rejects output that is not valid UTF-8,
    // whichever stream it came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdoutText = decodeUtf8(stdout);
    // if (stdoutText === undefined) return undefined;
    // ```
    let stdout_text: &str = from_utf8(stdout).ok()?;
    // What:
    // The second `?` does the same check for stderr.
    // Why:
    // A command whose stderr is unreadable is treated as failed,
    // as Starship's `exec_timeout` decodes both streams before choosing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderrText = decodeUtf8(stderr);
    // if (stderrText === undefined) return undefined;
    // ```
    let stderr_text: &str = from_utf8(stderr).ok()?;
    // What:
    // `if stdout_text.is_empty()` chooses stderr only when stdout is empty.
    // Why:
    // Starship's `get_command_string_output` uses stdout when it has any character and stderr otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = stdoutText.length === 0 ? stderrText : stdoutText;
    // ```
    let chosen_output: &str = if stdout_text.is_empty() {
        stderr_text
    } else {
        stdout_text
    };
    // What:
    // `if let Some(pattern)` runs only when the entry has an output pattern.
    // Why:
    // An entry without a pattern keeps its whole trimmed output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outputPattern !== undefined) { ... }
    // ```
    if let Some(pattern) = output_pattern {
        // What:
        // `pattern.value_in(chosen_output)` returns the first capture group or whole match,
        // or `None` when the pattern does not match.
        // Why:
        // The output pattern is the declared way an entry picks its version from a program's message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = outputPattern.valueIn(chosenOutput);
        // ```
        let matched: Option<String> = pattern.value_in(chosen_output);
        // What:
        // `?` returns `None` when the pattern did not match.
        // Why:
        // A command whose output does not look like the entry's version gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (matched === undefined) return undefined;
        // ```
        let value: String = matched?;
        if value.is_empty() {
            return None;
        }
        // What:
        // `visible(&value)` replaces every character a terminal would obey or hide with a visible name,
        // returning an owned `String`.
        // `Some(...)` wraps the owned text as the present case of `Option`.
        // Why:
        // The caller needs to tell a matched version from no result,
        // and the text must be safe for the terminal before any layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return visible(value);
        // ```
        return Some(visible(&value));
    }
    // What:
    // `.trim()` removes whitespace at both ends of the borrowed output.
    // Why:
    // A command such as `zig version` ends its version with a newline,
    // and a prompt must not show that line ending as part of the version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = chosenOutput.trim();
    // ```
    let trimmed: &str = chosen_output.trim();
    if trimmed.is_empty() {
        return None;
    }
    // What:
    // `visible(trimmed)` returns an owned `String` with every hidden character replaced by a visible name.
    // `Some(...)` wraps it as the present case of `Option`.
    // Why:
    // A version command that printed nothing visible content gives no result,
    // and the text must be safe for the terminal before any layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return visible(trimmed);
    // ```
    return Some(visible(trimmed));
}
