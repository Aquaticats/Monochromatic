//! What:
//! The held record whose root names a recorded entry's scope,
//! matching by text before resolving either path.
//! Why:
//! A record copied from another checkout names that checkout's root once per entry,
//! and comparing text first avoids resolving the same path for every entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-held-root-naming-scope.ts
//! export function theHeldRootNamingScope(scopeText, roots, rootTexts): number | undefined
//! ```

/// Imports the owned path type.
use std::path::PathBuf;

/// Imports the held record type.
use super::super::the_record::HeldRecord;
/// Imports the physical path helper of the record module.
use super::super::the_record::physical_path;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The physical root and its text for every held record,
/// in the same order.
/// Why:
/// One resolution of each root answers every entry's scope question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHeldRoots(held: HeldRecord[]): [string[], string[]]
/// ```
pub(super) fn the_held_roots(held: &[HeldRecord]) -> (Vec<PathBuf>, Vec<String>) {
    let roots: Vec<PathBuf> = held
        .iter()
        .map(|one| return physical_path(&one.root))
        .collect();
    let texts: Vec<String> = held
        .iter()
        .map(|one| return shown_in_a_sentence(&one.root))
        .collect();
    return (roots, texts);
}

/// What:
/// The held record whose root names `scope_text`,
/// or `None` when no held record's root does.
/// Why:
/// A record copied from another checkout names that checkout's root once per entry,
/// and comparing text first avoids resolving the same path for every entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHeldRootNamingScope(scopeText: string, roots: string[], rootTexts: string[]): number | undefined
/// ```
pub(super) fn the_held_root_naming_scope(
    scope_text: &str,
    roots: &[PathBuf],
    root_texts: &[String],
) -> Option<usize> {
    if let Some(index) = root_texts.iter().position(|text| return text == scope_text) {
        return Some(index);
    }
    let physical: PathBuf = physical_path(std::path::Path::new(scope_text));
    return roots.iter().position(|root| return *root == physical);
}
