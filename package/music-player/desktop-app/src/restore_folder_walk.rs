//! Folder listing and paced batch state for the restore walk.

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the sender and thread handle used to reach the controller.
use std::sync::mpsc::Sender;
/// Imports the thread handle and sleep function.
use std::thread::{
    Thread,
    sleep,
};
/// Imports the duration and instant types that pace batches.
use std::time::{
    Duration,
    Instant,
};

/// Imports the natural name comparison shared with the folder scan.
use crate::natural_order::natural_cmp;
/// Imports the audio-file predicate shared with the folder scan.
use crate::playback::is_audio_file;
/// Imports the batch threshold and first-batch delay.
use crate::scan_stream::{
    FIRST_BATCH_AFTER,
    STREAM_BATCH,
};

/// Imports the event type and timing helpers from the parent module.
use super::{
    RestoreEvent,
    names_for,
    walk_pause,
    walk_started,
};

/// Entries of one folder sorted into walk order.
pub(super) struct FolderListing {
    /// Audio files in this folder in natural name order.
    pub(super) files: Vec<PathBuf>,
    /// Subfolders in natural name order.
    pub(super) subdirs: Vec<PathBuf>,
}

/// Orders two `(name, path)` keys naturally and then by whole path.
fn by_natural_name(
    left: &(String, PathBuf),
    right: &(String, PathBuf),
) -> std::cmp::Ordering {
    let by_name = natural_cmp(&left.0, &right.0);
    if by_name != std::cmp::Ordering::Equal {
        return by_name;
    }
    return left.1.cmp(&right.1);
}

/// Sorts sibling paths by natural file name and then whole path.
fn sort_paths(paths: &mut Vec<PathBuf>) {
    let mut keyed: Vec<(String, PathBuf)> = Vec::with_capacity(paths.len());
    for path in std::mem::take(paths) {
        let name: String = match path.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => String::new(),
        };
        keyed.push((name, path));
    }
    keyed.sort_by(by_natural_name);
    for (_name, path) in keyed {
        paths.push(path);
    }
}

/// Lists one folder into its audio files and subfolders in natural order.
pub(super) fn read_folder(dir: &Path) -> FolderListing {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(dir = %dir.display(), error = %error, "cannot read dir");
            return FolderListing {
                files: Vec::new(),
                subdirs: Vec::new(),
            };
        }
    };
    let mut files: Vec<PathBuf> = Vec::new();
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        let path: PathBuf = entry.path();
        if file_type.is_dir() {
            subdirs.push(path);
        } else if is_audio_file(&path)
            && (file_type.is_file() || (file_type.is_symlink() && path.is_file()))
        {
            files.push(path);
        }
    }
    sort_paths(&mut files);
    sort_paths(&mut subdirs);
    return FolderListing {
        files,
        subdirs,
    };
}

/// Walks a subtree in walk order and appends every track to `out`.
pub(super) fn collect_tree(
    dir: &Path,
    out: &mut Vec<PathBuf>,
) {
    let mut stack: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let listing: FolderListing = read_folder(&current);
        out.extend(listing.files);
        let mut subdirs: Vec<PathBuf> = listing.subdirs;
        for subdir in subdirs.drain(..).rev() {
            stack.push(subdir);
        }
    }
}

/// Walk state that holds every track in final order and sends paced batches.
pub(super) struct RestWalk {
    /// Restore attempt these events belong to.
    id: u64,
    /// Opened folder that batch names are relative to.
    root: PathBuf,
    /// Channel to the controller.
    events: Sender<RestoreEvent>,
    /// Thread handle to wake after every event.
    wake: Thread,
    /// Pause after each reported batch.
    pause: Duration,
    /// Tracks found so far in final order.
    pub(super) out: Vec<PathBuf>,
    /// Whether the first folder holding audio has been reported.
    first_album_listed: bool,
    /// How many entries of `out` were already reported.
    reported: usize,
    /// When the rest walk started.
    started: Instant,
}

/// Methods of the rest-walk batch state.
impl RestWalk {
    /// Builds batch state for one restore attempt.
    pub(super) fn new(
        id: u64,
        root: PathBuf,
        events: Sender<RestoreEvent>,
        wake: Thread,
    ) -> RestWalk {
        return RestWalk {
            id,
            root,
            events,
            wake,
            pause: walk_pause(),
            out: Vec::new(),
            first_album_listed: false,
            reported: 0,
            started: walk_started(),
        };
    }

    /// Sends one event and wakes the controller thread.
    pub(super) fn send(&self, event: RestoreEvent) -> bool {
        let sent: bool = self.events.send(event).is_ok();
        self.wake.unpark();
        return sent;
    }

    /// Sends the unreported tracks as one batch and takes the test pause.
    fn emit_batch(&mut self) -> bool {
        let names: Vec<String> = names_for(&self.root, &self.out[self.reported..]);
        let first_index: usize = self.reported;
        self.reported = self.out.len();
        let event = RestoreEvent::Batch {
            id: self.id,
            first_index,
            names,
        };
        if !self.send(event) {
            return false;
        }
        if !self.pause.is_zero() {
            sleep(self.pause);
        }
        return true;
    }

    /// Tells whether enough unreported tracks wait to report a batch now.
    fn due(&self) -> bool {
        let waiting: usize = self.out.len() - self.reported;
        return waiting >= STREAM_BATCH
            || (self.reported == 0 && waiting > 0 && self.started.elapsed() >= FIRST_BATCH_AFTER);
    }

    /// Appends one track and reports a batch when due.
    fn push_path(&mut self, path: &Path) -> bool {
        self.out.push(path.to_path_buf());
        if !self.due() {
            return true;
        }
        return self.emit_batch();
    }

    /// Appends a folder's files in order and reports batches as they fill.
    pub(super) fn push_folder(&mut self, files: &[PathBuf]) -> bool {
        if !self.first_album_listed && !files.is_empty() {
            self.first_album_listed = true;
            if !self.send(RestoreEvent::FirstAlbumListed {
                id: self.id,
            }) {
                return false;
            }
        }
        for path in files {
            if !self.push_path(path) {
                return false;
            }
        }
        return true;
    }

    /// Reports the remaining unreported tracks if any.
    pub(super) fn finish(&mut self) -> bool {
        if self.reported < self.out.len() {
            return self.emit_batch();
        }
        return true;
    }
}

/// Walks one subtree in walk order and appends its tracks to `sink`.
pub(super) fn walk_subtree_batched(
    dir: &Path,
    sink: &mut RestWalk,
) -> bool {
    let mut stack: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let listing: FolderListing = read_folder(&current);
        if !sink.push_folder(&listing.files) {
            return false;
        }
        let mut subdirs: Vec<PathBuf> = listing.subdirs;
        for subdir in subdirs.drain(..).rev() {
            stack.push(subdir);
        }
    }
    return true;
}
