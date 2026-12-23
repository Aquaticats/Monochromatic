//! What:
//!     Reading the program path out of one App Paths registry value.
//! Why:
//!     Windows' App Paths store some values quoted and some bare,
//!     and wfwc needs the exact program file path either way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function appPathProgram(value: string): string
//! ```

/// What:
///     `app_path_program` trims spaces and removes one pair of surrounding quotes from an App Paths default value.
///     It returns owned `String` because trimming and quote removal make a new value.
/// Why:
///     App Paths holds `"C:\...\Acrobat.exe"` for some programs and an unquoted path for others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appPathProgram(value: string): string
/// ```
pub fn app_path_program(value: &str) -> String {
    let trimmed: &str = value.trim();
    if let Some(after_open) = trimmed.strip_prefix('"') {
        if let Some(end) = after_open.find('"') {
            // `get(..end)` returns nothing only if `end` falls inside a Unicode character.
            if let Some(inside) = after_open.get(..end) {
                return inside.trim().to_string();
            }
        }
        return after_open.trim().to_string();
    }
    return trimmed.to_string();
}

/// What:
///     `mod tests` declares `src/app_path_value_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls check that quoting and outer spaces are stripped from a value and that text after the closing quote is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `app_path_value_tests.rs` beside `app_path_value.rs`.
/// ```
#[cfg(test)]
#[path = "app_path_value_tests.rs"]
mod tests;
