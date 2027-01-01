//! What:
//!     Finding the place a path leads to when links are followed.
//! Why:
//!     Windows Firewall only knows real paths,
//!     and a person may name a folder through a link.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function realPathText(path: string): string
//! ```

/// What:
///     `crate::path_text::plain_path_text` takes the `\\?\` off the front of a path.
/// Why:
///     Rust asks Windows for real paths in that long form,
///     which a rule must not hold and nobody wants to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainPathText } from './path_text.ts';
/// ```
use crate::path_text::plain_path_text;

/// What:
///     `real_path_text` follows every link in a path and gives the real one,
///     or the error of Windows when nothing is there.
///     `std::io::Result<String>` is either the text or a reading error.
/// Why:
///     The service makes its rules from it,
///     and the command says where a linked folder leads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realPathText(path: string): string { return plainPathText(fs.realpathSync.native(path)); }
/// ```
pub fn real_path_text(path: &str) -> std::io::Result<String> {
    // `?` hands the error of Windows to the caller.
    let real: std::path::PathBuf = std::fs::canonicalize(path)?;
    return Ok(plain_path_text(&real.to_string_lossy()));
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     A link on Linux is followed by the same function,
///     so the test needs no Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `real_path.test.ts` beside this file.
/// ```
#[cfg(all(test, unix))]
#[path = "real_path_tests.rs"]
mod tests;
