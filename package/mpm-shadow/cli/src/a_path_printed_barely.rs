//! What:
//! A line this round wrote to break the guard beside it,
//! and which the next commit removes.
//! Why:
//! The guard `tests/no_shipped_line_spells_a_path_without_the_rule.rs` proves nothing until it is shown
//! to fail on a line that breaks the rule this crate keeps,
//! so this file is that line:
//! a sentence that spells a path with `Path::display` and shows it with neither
//! `shown_in_a_sentence` nor `quoted_for_a_shell`.
//! It is declared in `src/lib.rs` so the crate compiles it as real shipped code,
//! and the guard reads the folder rather than the module list,
//! so it is read as a shipped source either way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function aLineThatShowsAPathBarely(path: string): string { return `the shadow sits beside ${path}` }
//! ```

/// Imports the borrowed path type,
/// whose owning sibling is `PathBuf`.
use std::path::Path;

/// What:
/// `pub fn a_line_that_shows_a_path_barely(path: &Path) -> String` builds the words a notice would carry,
/// with the path spelled by `Path::display` instead of by the crate's showing rule.
/// Why:
/// This is the shape the guard exists for,
/// written once on purpose:
/// a folder whose name holds a line end would print that line end here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function aLineThatShowsAPathBarely(path: string): string { return `the shadow sits beside ${path}` }
/// ```
pub fn a_line_that_shows_a_path_barely(path: &Path) -> String {
    return format!("the shadow sits beside {}", path.display());
}
