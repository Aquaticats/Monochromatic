//! What:
//!  The two limits that say which functions a commit's copy check counts:
//!  the smallest body it counts and the folder whose measuring programs it leaves out.
//! Why:
//!  The service's index of the functions on `main` and the commit path that asks that index
//!  must agree on one body size and one left-out folder,
//!  so both read these two constants from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const FEWEST_CODE_LINES = 5;
//! export const LEFT_OUT_FOLDER = 'doc/';
//! ```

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
