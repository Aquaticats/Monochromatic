//! What:
//! The age survey of every host build folder,
//! sorted oldest first.
//! Why:
//! It sits in its own file because `preparation.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function survey(trees: Tree[], deadline: Deadline): Surveyed[] | undefined
//! export function sortByAge(surveyed: Surveyed[]): void
//! ```
/// The folder age reading and its error.
use super::folder_age::{
    AgeUnknown,
    FolderReading,
    read_folder_age,
};
/// The tree type.
use crate::lean_build_trees::Tree;
/// The deadline.
use crate::lean_identity::Deadline;
/// The path type.
use std::path::PathBuf;

/// One surveyed folder and its reading.
pub(super) struct Surveyed {
    /// Its path.
    pub(super) folder: PathBuf,
    /// Its newest fixed timestamp and profile directories,
    /// or why it could not be read.
    pub(super) reading: Result<FolderReading, AgeUnknown>,
}

/// What:
/// `pub(super) fn survey(trees, deadline) -> Option<Vec<Surveyed>>` reads every tree's age in path order,
/// or says the deadline cut the survey.
/// Why:
/// The age sort and the old-first set-aside order rest on reading every tree before judging the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function survey(trees: Tree[], deadline: Deadline): Surveyed[] | undefined { const out = []; for (const t of trees) { if (deadline.passed()) return undefined; const reading = readFolderAge(t.path, deadline); if (isDeadlinePassed(reading)) return undefined; out.push({ folder: t.path, reading }); } return out; }
/// ```
pub(super) fn survey(
    trees: &[Tree],
    deadline: &Deadline,
) -> Option<Vec<Surveyed>> {
    let mut surveyed: Vec<Surveyed> = Vec::with_capacity(trees.len());
    for tree in trees {
        if deadline.passed() {
            return None;
        }
        let reading = read_folder_age(&tree.path, deadline);
        if matches!(reading, Err(AgeUnknown::DeadlinePassed)) {
            return None;
        }
        surveyed.push(Surveyed {
            folder: tree.path.clone(),
            reading,
        });
    }
    return Some(surveyed);
}

/// What:
/// `pub(super) fn sort_by_age(surveyed)` sorts oldest first,
/// with unreadable folders last and paths breaking ties.
/// Why:
/// One sort decides both which old folder is set aside first and which young folder is taken first for room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sortByAge(surveyed: Surveyed[]): void { surveyed.sort((a, b) => ...) }
/// ```
pub(super) fn sort_by_age(surveyed: &mut [Surveyed]) {
    surveyed.sort_by(|left, right| {
        let left_key: i64 = match &left.reading {
            Ok(found) => found.newest_seconds,
            Err(_) => i64::MAX,
        };
        let right_key: i64 = match &right.reading {
            Ok(found) => found.newest_seconds,
            Err(_) => i64::MAX,
        };
        return left_key
            .cmp(&right_key)
            .then_with(|| return left.folder.cmp(&right.folder));
    });
}
