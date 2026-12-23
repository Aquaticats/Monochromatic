//! What:
//!     Deciding whether a netsh delete command succeeded from its exit code alone,
//!     never from the language of its printed sentence.
//! Why:
//!     netsh prints its deletion sentence in the Windows display language,
//!     while its exit code is the same everywhere,
//!     and the rules read afterwards show what was actually removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function netshDeleteResult(success: boolean, code: number | undefined, stdout: string, stderr: string): void
//! ```

/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A failed netsh run keeps its exit code and the output Windows printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;

/// What:
///     `netsh_delete_result` turns one finished netsh delete process into success or an error:
///     a zero exit code is success whatever the printed words are,
///     and a non-zero exit code becomes an `AccessError` with its code and output.
/// Why:
///     The deletion count comes from reading the firewall rules afterwards,
///     so a localized sentence such as the German one cannot make a successful removal look failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function netshDeleteResult(success: boolean, code: number | undefined, stdout: string, stderr: string): void
/// ```
pub(crate) fn netsh_delete_result(
    success: bool,
    code: Option<i32>,
    stdout: &str,
    stderr: &str,
) -> Result<(), AccessError> {
    if success {
        // `Ok(())` is the success variant carrying Rust's empty unit value, like `return;` in TypeScript.
        return Ok(());
    }
    let exit_code: i32 = code.unwrap_or(-1);
    // `trim()` strips the leading and trailing line breaks netsh adds around its output.
    let stdout_text: &str = stdout.trim();
    // `String::new()` starts the owned failure text with no characters.
    let mut message: String = format!("netsh exited with {exit_code}");
    if !stdout_text.is_empty() {
        // `push_str` appends borrowed text to the owned failure text.
        message.push_str(": ");
        message.push_str(stdout_text);
    }
    // `trim()` removes the trailing line break from the error stream too.
    let stderr_text: &str = stderr.trim();
    if !stderr_text.is_empty() {
        message.push_str(": ");
        message.push_str(stderr_text);
    }
    return Err(AccessError::with_code(
        "netsh advfirewall firewall delete rule",
        exit_code,
        message,
    ));
}

/// What:
///     `mod tests` declares `src/netsh_result_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls check a German and an English success sentence and a failed run that keeps its exit code and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `netsh_result_tests.rs` beside `netsh_result.rs`.
/// ```
#[cfg(test)]
#[path = "netsh_result_tests.rs"]
mod tests;
