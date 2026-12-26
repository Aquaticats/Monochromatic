//! What:
//!     Reads `duplicate-prose.ignore.txt` at the repository root and checks every dismissal line.
//! Why:
//!     A person dismisses a group by writing its identifier and a reason,
//!     and a bare identifier tells the next reader nothing and must stop the report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportIgnore.ts
//! // readDismissals(root: string): string[]
//! ```

/// Import the file reader for the dismissal file.
/// What:
///     `std::fs::read_to_string` reads one whole UTF-8 file and reports why opening or reading failed;
///     its sibling `read` returns raw bytes for binary files.
/// Why:
///     The dismissal file is a small UTF-8 text file and a missing file means no dismissals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the error kind that tells an absent dismissal file from an unreadable one.
/// What:
///     `std::io::ErrorKind::NotFound` names the operating system's "no such file" answer;
///     its siblings such as `PermissionDenied` describe other failures.
/// Why:
///     An absent file is the normal state before anyone dismisses a group,
///     while any other error must stop the report and name the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io;
/// Import the borrowed path type for the repository root.
/// What:
///     `std::path::Path` borrows a file system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The reader receives the checkout root from the scan instead of assuming the current folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// Import the file name and identifier width from the report settings.
/// What:
///     `IGNORE_FILE_NAME` is the dismissal file at the repository root,
///     and `GROUP_ID_HEX_DIGITS` is the length of each identifier;
///     their siblings are the report threshold and text length.
/// Why:
///     Every message names the same file and checks the same identifier width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GROUP_ID_HEX_DIGITS, IGNORE_FILE_NAME } from './report_settings.ts';
/// ```
use crate::report_settings::{
    GROUP_ID_HEX_DIGITS,
    IGNORE_FILE_NAME,
};

/// What:
///     Reads the dismissal file at the repository root and returns its identifiers in file order.
/// Why:
///     The report excludes matching groups and names identifiers that match no group,
///     while a malformed line must stop the run with its line number and what to write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDismissals(root: string): string[] {
///   try { return parseDismissals(readFileSync(root + '/' + IGNORE_FILE_NAME, 'utf8')); }
///   catch (error) { if (error.code === 'ENOENT') return []; throw error; }
/// }
/// ```
pub(crate) fn read_dismissals(root: &Path) -> Result<Vec<String>, String> {
    // `root.join` builds the dismissal file path at the checkout root instead of the current folder.
    let ignore_path = root.join(IGNORE_FILE_NAME);
    // `read_to_string` reads the whole file and returns the operating system's error on failure.
    match fs::read_to_string(ignore_path.as_path()) {
        // A present file is parsed line by line with the file's relative name in errors.
        Ok(text) => {
            return parse_dismissals(text.as_str());
        }
        // A missing file is normal and means nobody dismissed any group yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Vec::new());
        }
        // Any other read failure must stop the report and name the file and its fix.
        Err(error) => {
            return Err(format!(
                "{IGNORE_FILE_NAME}: cannot read the dismissal file: {error}; check that the file is readable UTF-8 text or remove it, then run duplicate-prose report again"
            ));
        }
    }
}

/// What:
///     Parses dismissal lines and checks that every dismissal carries a reasoned `#` comment.
/// Why:
///     One identifier per line keeps the file easy to clean,
///     and a missing or empty reason must be an error rather than silently dismissing a group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDismissals(text: string): string[] {
///   return text.split('\n').flatMap((raw, index) => {
///     const line = raw.trim();
///     if (line === '' || line.startsWith('#')) return [];
///     const hash = line.indexOf('#');
///     if (hash < 0 || line.slice(hash + 1).trim() === '') throw new Error(...);
///     // check identifier and return it
///   });
/// }
/// ```
pub(crate) fn parse_dismissals(text: &str) -> Result<Vec<String>, String> {
    // `Vec::new()` collects identifiers in the order the file lists them.
    let mut identifiers: Vec<String> = Vec::new();
    // `enumerate` gives each line its 1-based number for the diagnostic.
    for (index, raw_line) in text.lines().enumerate() {
        // The 1-based line number a person reads in their editor.
        let line_number: usize = index + 1;
        // `trim` removes surrounding whitespace so indentation and trailing spaces do not matter.
        let line: &str = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        // A line starting with `#` is a whole-line comment with no dismissal.
        if line.starts_with('#') {
            continue;
        }
        // `split_once('#')` separates the identifier from the reason at the first hash.
        let Some((identifier_part, reason_part)) = line.split_once('#') else {
            return Err(format!(
                "{IGNORE_FILE_NAME}: line {line_number}: dismissal {:?} has no reason; write \"{identifier} # <reason>\" or remove the line, then run duplicate-prose report again",
                line,
                identifier = line
            ));
        };
        // `trim` removes the spacing around the two parts before checking them.
        let identifier_text: &str = identifier_part.trim();
        let reason: &str = reason_part.trim();
        if reason.is_empty() {
            return Err(format!(
                "{IGNORE_FILE_NAME}: line {line_number}: dismissal {identifier_text:?} has no reason after `#`; write \"{identifier_text} # <reason>\" or remove the line, then run duplicate-prose report again"
            ));
        }
        if identifier_text.contains(char::is_whitespace) {
            return Err(format!(
                "{IGNORE_FILE_NAME}: line {line_number}: write one identifier per line; split {identifier_text:?} so each line has one identifier and one `#` reason, then run duplicate-prose report again"
            ));
        }
        // `to_ascii_lowercase` accepts uppercase digits in a hand-written file and compares the same way.
        let identifier: String = identifier_text.to_ascii_lowercase();
        let valid_hex: bool = identifier.len() == GROUP_ID_HEX_DIGITS
            && identifier
                .chars()
                .all(|character| return character.is_ascii_hexdigit());
        if !valid_hex {
            return Err(format!(
                "{IGNORE_FILE_NAME}: line {line_number}: {identifier_text:?} is not a {GROUP_ID_HEX_DIGITS}-digit hexadecimal group identifier; copy the identifier from a report line and keep its `#` reason, then run duplicate-prose report again"
            ));
        }
        identifiers.push(identifier);
    }
    return Ok(identifiers);
}
