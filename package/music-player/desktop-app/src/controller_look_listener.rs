//! What one look collects from its walk

/// What:
/// imports `super::*` so the listener can name the types the look names.
use super::*;

/// Listener of one look:
/// it collects what the music folder is told,
/// and feeds a private cache that is awake.
pub(super) struct LookListener {
    /// Set when the folder is left behind:
    /// nothing more is asked and the private cache gets nothing more.
    pub(super) abandoned: Arc<std::sync::atomic::AtomicBool>,
    /// What the walk tells the watcher of the folder.
    pub(super) known: Option<monochromatic_debounced_folder_watch::KnownFolders>,
    /// Opened folder.
    pub(super) root: PathBuf,
    /// The private cache's side of the walk,
    /// when the cache is awake at its start.
    pub(super) private: Option<wake::PrivateListing>,
    /// Observed files collected from the same folder listing.
    pub(super) observed: Vec<ObservedFile>,
    /// The paths that gave no answer.
    pub(super) unanswered: Vec<PathBuf>,
    /// Those of them that the system does not let the player read.
    pub(super) denied: Vec<PathBuf>,
}

/// What:
/// the methods of `LookListener` used while controller music folder look runs.
impl crate::scan_stream::BatchListener for LookListener {
    /// Ask the real drive,
    /// telling the watcher of each folder.
    fn how_folders_are_asked(&self) -> crate::folders_read_ahead::HowFoldersAreAsked {
        return crate::folders_read_ahead::HowFoldersAreAsked {
            abandoned: Arc::clone(&self.abandoned),
            ..crate::folders_read_ahead::HowFoldersAreAsked::telling(self.known.clone())
        };
    }

    /// Ignore printed batches;
    /// the look reports the finished list once.
    fn on_batch(
        &mut self,
        _batch: &[PathBuf],
    ) {
    }

    /// Collect one finished folder's observed files.
    fn on_folder_complete(
        &mut self,
        folder: &Path,
        entries: &[crate::scan_stream::FolderEntry],
    ) {
        // `if let Some(x) = &mut ...` runs the block only when there is a value, lending it for change.
        if let Some(private) = &mut self.private {
            crate::scan_stream::BatchListener::on_folder_complete(private, folder, entries);
        }
        for entry in entries {
            if let Some(path) = path_below_root(&self.root, &entry.path) {
                self.observed.push(ObservedFile {
                    path,
                    size: entry.size,
                    time_nanos: entry.mtime_ns,
                });
            }
        }
    }

    /// Try one finished folder's time locks in an awake private cache.
    fn on_folder_subtree_complete(
        &mut self,
        folder: &Path,
        entries: &[crate::scan_stream::FolderEntry],
    ) {
        if let Some(private) = &mut self.private {
            crate::scan_stream::BatchListener::on_folder_subtree_complete(private, folder, entries);
        }
    }

    /// Remember a path that gave no answer,
    /// so nothing below it leaves the list or counts as gone.
    fn on_unanswered(
        &mut self,
        path: &Path,
    ) {
        // `.to_path_buf()` copies the lent path, because the listener keeps it.
        self.unanswered.push(path.to_path_buf());
    }

    /// Remember a path the system denies,
    /// so the kept facts below it do not count as gone.
    fn on_denied(
        &mut self,
        path: &Path,
    ) {
        self.denied.push(path.to_path_buf());
    }
}
