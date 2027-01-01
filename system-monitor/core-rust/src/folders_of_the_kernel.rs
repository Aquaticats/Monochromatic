//! What:
//!     The two folders in which Linux writes about itself,
//!     and small readers of their files.
//! Why:
//!     A test puts files of another computer into a folder of its own
//!     and every reader looks there instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type KernelFolders = { proc: string; sys: string };
//! export function numberIn(file: string): number | undefined;
//! ```

/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one,
///     as `&str` and `String` are for text.
/// Why:
///     The folders are kept for the life of the program,
///     and files are named below them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     Where to look for the kernel's files.
/// Why:
///     Only the two outermost folders differ between a computer and a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KernelFolders = { proc: string; sys: string };
/// ```
#[derive(Clone, Debug)]
pub struct KernelFolders {
    /// `/proc`,
    /// numbers about programs,
    /// memory and counters.
    pub proc: PathBuf,
    /// `/sys`,
    /// one folder for each device.
    pub sys: PathBuf,
}

/// The folders of this computer.
impl Default for KernelFolders {
    /// The real `/proc` and `/sys`.
    fn default() -> Self {
        return KernelFolders {
            proc: PathBuf::from("/proc"),
            sys: PathBuf::from("/sys"),
        };
    }
}

/// What:
///     The text of a small file without the spaces and line breaks around it,
///     or `None` when it cannot be read or is empty.
/// Why:
///     A sensor that is asleep answers with an error,
///     which means there is no reading now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textIn(file: string): string | undefined
/// ```
pub fn text_in(file: &Path) -> Option<String> {
    // `.ok()?` turns an error into `None` and leaves with it.
    let text: String = std::fs::read_to_string(file).ok()?;
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    // `to_string` copies the borrowed piece into text of its own.
    return Some(trimmed.to_string());
}

/// What:
///     The number a small file holds.
/// Why:
///     Files below `/sys` hold one value each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberIn(file: string): number | undefined
/// ```
pub fn number_in(file: &Path) -> Option<f64> {
    return text_in(file)?.parse::<f64>().ok();
}

/// What:
///     The names in a folder,
///     sorted,
///     or none when it does not exist.
/// Why:
///     The kernel lists devices in no fixed order,
///     and graphs should not change places between two starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesIn(folder: string): string[] { return readdirSync(folder).sort(); }
/// ```
pub fn names_in(folder: &Path) -> Vec<String> {
    // `let ... else` takes the value out of `Ok` and leaves the function when it is an error.
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    // `flatten` skips the entries that could not be read.
    for entry in entries.flatten() {
        // `to_string_lossy` replaces bytes that are not text; `into_owned` makes it a `String`.
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort_by(as_a_person_counts);
    return names;
}

/// What:
///     Compares two names so that `cpu10` comes after `cpu9`.
///     `Ordering` says less,
///     equal or greater.
///     `<Name: AsRef<str>>` takes anything that can lend its text,
///     so lists of names and lists of borrowed names both sort with it.
/// Why:
///     Sorting letter by letter puts 10 before 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asAPersonCounts = new Intl.Collator('en', { numeric: true }).compare;
/// ```
pub fn as_a_person_counts<Name: AsRef<str>>(
    left: &Name,
    right: &Name,
) -> std::cmp::Ordering {
    return pieces(left.as_ref()).cmp(&pieces(right.as_ref()));
}

/// What:
///     A name cut into text and numbers,
///     each piece as the text before a number and the number.
///     `(String, u64)` is a pair,
///     like `[string, bigint]`.
/// Why:
///     Pairs compare by their first part and then by their second.
fn pieces(name: &str) -> Vec<(String, u64)> {
    let mut found: Vec<(String, u64)> = Vec::new();
    let mut text = String::new();
    let mut digits = String::new();
    // `chars` hands out whole characters, never half of an `é`.
    for character in name.chars() {
        if character.is_ascii_digit() {
            digits.push(character);
            continue;
        }
        if !digits.is_empty() {
            // `unwrap_or(u64::MAX)` puts a number too long for `u64` last.
            found.push((
                std::mem::take(&mut text),
                digits.parse::<u64>().unwrap_or(u64::MAX),
            ));
            digits.clear();
        }
        text.push(character);
    }
    found.push((text, digits.parse::<u64>().unwrap_or(0)));
    return found;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "folders_of_the_kernel_tests.rs"]
mod tests;
