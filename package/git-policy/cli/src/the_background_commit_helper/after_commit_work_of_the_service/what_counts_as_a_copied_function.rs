//! What:
//!  The limits and path rule that say which functions a commit's copy check counts:
//!  the smallest body it counts,
//!  the folder whose measuring programs it leaves out,
//!  and the source language of a path that counts.
//! Why:
//!  The service's index of the functions on `main` and the commit path that asks that index
//!  must agree on one body size,
//!  one left-out folder and one set of counted files,
//!  so both read them from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const FEWEST_CODE_LINES = 5;
//! export const LEFT_OUT_FOLDER = 'doc/';
//! ```

/// What:
///  The two source languages the scanner recognizes,
///  either Rust or TypeScript.
/// Why:
///  Only counted `.rs` and `.ts` paths have a language,
///  and the scanner needs it beside the file bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Language } from 'monochromatic-copied-functions';
/// ```
use monochromatic_copied_functions::Language;

/// What:
///  `FEWEST_CODE_LINES: usize` is the smallest number of non-blank,
///  non-comment body lines a function needs to count as a copy.
///  `usize` is the pointer-sized unsigned whole number Rust uses for counts
///  (its siblings `u32` and `u64` have fixed widths),
///  because the scanner's `code_lines` field is a `usize`.
/// Why:
///  Four small lines are often the same helper without being worth a message,
///  while five lines of one body in two places is a copy the owner decided to name
///  (`doc/decision/a-commit-says-which-functions-it-copies.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FEWEST_CODE_LINES = 5;
/// ```
pub(crate) const FEWEST_CODE_LINES: usize = 5;

/// What:
///  `LEFT_OUT_FOLDER: &str` is the folder name whose programs are measuring tools,
///  written with its trailing slash so it reads as a folder path part.
///  Its sibling `String` would own a copy of the text,
///  and this name never changes after compilation.
/// Why:
///  Measuring programs under `doc/` are copied on purpose so an old measurement can be repeated,
///  and the commit check leaves them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LEFT_OUT_FOLDER = 'doc/';
/// ```
pub(crate) const LEFT_OUT_FOLDER: &str = "doc/";

/// What:
///  Whether one byte is the slash that separates path parts.
/// Why:
///  The path-part split takes one named predicate rather than a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlashByte = (byte) => byte === 0x2f;
/// ```
fn is_slash_byte(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///  Whether a path has a path part named `LEFT_OUT_FOLDER` and so lies under a `doc/` folder.
/// Why:
///  Measuring programs under any `doc/` folder are left out of the copy check,
///  both the repository's own `doc/` and a package's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesUnderLeftOutFolder = (path) => path.split('/').includes(LEFT_OUT_FOLDER.slice(0, -1));
/// ```
pub(crate) fn lies_under_left_out_folder(path: &[u8]) -> bool {
    let folder: &str = LEFT_OUT_FOLDER.trim_end_matches('/');
    for part in path.split(is_slash_byte) {
        if part == folder.as_bytes() {
            return true;
        }
    }
    return false;
}

/// What:
///  The scanner language of a `.rs` or `.ts` path,
///  or nothing for any other file.
///  `Option<Language>` is one of the two languages or nothing.
/// Why:
///  A hit file and an incoming file are scanned in the language their extension names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const languageOfSourcePath = (path: Uint8Array): Language | undefined => path.endsWith('.rs') ? 'rust' : path.endsWith('.ts') ? 'typescript' : undefined;
/// ```
pub(crate) fn language_of_source_path(path: &[u8]) -> Option<Language> {
    if path.ends_with(b".rs") {
        return Some(Language::Rust);
    }
    if path.ends_with(b".ts") {
        return Some(Language::TypeScript);
    }
    return None;
}

/// What:
///  The language of a path the copy check counts,
///  or nothing for another file or one under a left-out `doc/` folder.
/// Why:
///  The index and the commit check scan the same `.rs` and `.ts` files outside `doc/`,
///  and no others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countedLanguageOfPath = (path) => liesUnderLeftOutFolder(path) ? undefined : languageOfSourcePath(path);
/// ```
pub(crate) fn counted_language_of_path(path: &[u8]) -> Option<Language> {
    if lies_under_left_out_folder(path) {
        return None;
    }
    return language_of_source_path(path);
}
