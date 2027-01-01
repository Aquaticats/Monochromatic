//! The guard of a question that is out:
//! an asker that dies leaves its folder to the walk (`folders_read_ahead.rs`).

/// Import the states of a folder and the states the askers share,
/// from `folders_read_ahead.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Folder, Shared } from './folders_read_ahead';
/// ```
use super::{
    Folder,
    Shared,
};
/// Import the owned path.
/// What:
///     `PathBuf` is a path that owns its text;
///     `&Path` is its borrowed sibling.
/// Why:
///     the guard keeps the folder after the caller's borrow has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::PathBuf;

/// Held by an asker while its question is out.
/// `'a` says it lives no longer than the states it borrows.
pub(super) struct LeftUnanswered<'a> {
    /// The shared states.
    pub(super) shared: &'a Shared,
    /// The folder,
    /// until the answer is kept.
    pub(super) folder: Option<PathBuf>,
}

/// `Drop` runs when the value goes out of scope,
/// also while a thread dies.
impl Drop for LeftUnanswered<'_> {
    /// Leave the folder to the walk when its asker dies.
    fn drop(&mut self) {
        if let Some(folder) = self.folder.take() {
            let mut questions = self.shared.lock();
            questions.in_flight.remove(&folder);
            questions.folders.insert(folder, Folder::Left);
            self.shared.news.notify_all();
        }
    }
}
