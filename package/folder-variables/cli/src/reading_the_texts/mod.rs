//! What:
//! Reads the two JSONC files:
//! the person's allowed file and a project's `.folder-variables.jsonc`.
//! Why:
//! Mistakes are told with their line,
//! and the rest of the program only sees checked entries and names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './placed_jsonc';
//! export * from './reading_a_file_with_its_path';
//! export * from './the_allowed_file';
//! export * from './the_projects_file';
//! ```

/// A JSONC file as a tree whose keys and values know their lines.
pub mod placed_jsonc;

/// Reads a file from disk and adds its path to every mistake.
pub mod reading_a_file_with_its_path;

/// The person's allowed entries,
/// as written and after their patterns are checked.
pub mod the_allowed_file;

/// The names and values a project asks for,
/// as written in its nearest file.
pub mod the_projects_file;
