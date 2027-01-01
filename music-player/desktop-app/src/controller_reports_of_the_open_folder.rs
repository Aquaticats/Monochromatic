//! Which of a sweep's reports are about the folder that is open.

/// Borrowed paths.
use std::path::Path;

/// The controller this method extends.
use crate::controller::Controller;

/// Telling the folders apart.
impl Controller {
    /// Whether a sweep's report of `path` is about the open folder.
    /// Why:
    /// a file that an earlier folder's sweep still had in hand is reported under the newest generation,
    /// so the generation alone does not tell the folders apart.
    /// While a newly chosen folder is being read,
    /// the list is still the earlier one,
    /// and its files count.
    pub(super) fn is_of_the_open_folder(
        &self,
        path: &Path,
    ) -> bool {
        let below_the_folder: bool = match self.source_root.as_deref() {
            Some(root) => path.starts_with(root),
            None => true,
        };
        return below_the_folder || self.queue.position_of_path(path).is_some();
    }
}
