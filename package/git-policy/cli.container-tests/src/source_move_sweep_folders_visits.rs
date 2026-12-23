//! What:
//!  The folders one sweep moves and the folders its order never visits.
//! Why:
//!  A folder the data names as a target is where a move puts files,
//!  so a sweep does not visit it as a source folder,
//!  while a standing folder nothing names is printed so a sweep cannot end
//!  "nothing left" with folders it never looked at.
//!  Captured from `native-move-every-source-folder-the-folders-a-sweep-visits.ts`.

/// Import sorted sets for deduplicated folder lists.
use std::collections::BTreeSet;

/// The folders one sweep visits:
/// the data's table and the source root's placed Rust folders,
/// leaving out targets that are not also named sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersPlaced({ folders, sourceFolders, targetFolders = [] }): readonly string[]
/// ```
pub fn folders_placed(
    folders: &[String],
    source_folders: &[String],
    target_folders: &[String],
) -> Vec<String> {
    // The folders the data names as targets.
    let targets: BTreeSet<String> = target_folders.iter().cloned().collect();
    // The folders the data's own table names as sources.
    let sources: BTreeSet<String> = folders.iter().cloned().collect();
    // Every folder of both lists, kept when it is a source or not a target.
    let mut kept: BTreeSet<String> = BTreeSet::new();
    for folder in folders.iter().chain(source_folders.iter()) {
        if sources.contains(folder) || !targets.contains(folder) {
            kept.insert(folder.clone());
        }
    }
    return kept.into_iter().collect();
}

/// Every folder a move may put a file in,
/// each once and sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersNamed({ queued, targets, rows }): readonly string[]
/// ```
pub fn folders_named(
    queued: &[String],
    targets: &[String],
    rows: &[String],
) -> Vec<String> {
    // Each named folder once.
    let mut named: BTreeSet<String> = BTreeSet::new();
    for folder in queued.iter().chain(targets.iter()).chain(rows.iter()) {
        named.insert(folder.clone());
    }
    return named.into_iter().collect();
}

/// Every standing folder the order does not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unnamedFolders({ standing, named }): readonly string[]
/// ```
pub fn unnamed_folders(
    standing: &[String],
    named: &[String],
) -> Vec<String> {
    // The folders the order names.
    let visited: BTreeSet<String> = named.iter().cloned().collect();
    // Every standing folder no list names.
    let mut unnamed: BTreeSet<String> = BTreeSet::new();
    for folder in standing {
        if !visited.contains(folder) {
            unnamed.insert(folder.clone());
        }
    }
    return unnamed.into_iter().collect();
}
