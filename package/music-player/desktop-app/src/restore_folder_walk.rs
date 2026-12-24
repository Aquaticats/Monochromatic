//! Folder listing and paced batch state for the restore walk.

/// Import the source of the walk's listings,
/// from this crate's `folders_read_ahead.rs`.
use crate::folders_read_ahead::FoldersReadAhead;
/// Import what waiting for a folder can end with.
/// What:
///     `Waited` is this project's type from `folders_read_ahead.rs`:
///     the folder's answer,
/// word that the folder was closed,
///     or word that held songs are now to be reported.
/// Why:
///     The walk acts on each of the three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Waited } from './folders_read_ahead';
/// ```
use crate::folders_read_ahead::Waited;
/// Import what one reading of a folder says.
/// What:
///     `FolderRead` is this project's type from `folder_listing.rs`:
///     the folder's content,
/// if it could be opened,
///     and the paths that gave no answer or refused.
/// Why:
///     The walk turns a reading into its own `FolderListing`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderRead } from './folder_listing';
/// ```
use crate::folder_listing::FolderRead;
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

/// Imports the cache handle that receives each finished folder's listing and lock report.
use crate::peakcache::CacheHandle;
/// Imports the folder entry type shared with the live scan.
use crate::scan_stream::FolderEntry;
/// Imports the batch threshold and first-batch delay.
use crate::scan_stream::{
    FIRST_BATCH_AFTER,
    STREAM_BATCH,
    held_songs_due_at,
};

/// Imports the event type and timing helpers from the parent module.
use super::{
    RestoreEvent,
    names_for,
    walk_pause,
    walk_started,
};

/// What:
///     One folder waiting in the restore walk's explicit work stack.
/// Why:
///     A folder reports its time locks only after its children finish,
///     so one work item either enters a folder or completes it post-order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWork = { dir: string; complete: boolean };
/// ```
struct FolderWork {
    /// Directory to enter or complete.
    dir: PathBuf,
    /// Whether this item reports the folder's locks instead of reading it.
    complete: bool,
}

/// Entries of one folder sorted into walk order.
pub(super) struct FolderListing {
    /// Audio files in this folder in natural name order.
    pub(super) files: Vec<PathBuf>,
    /// Listing metadata for the files whose size and times could be read.
    pub(super) entries: Vec<FolderEntry>,
    /// Subfolders in natural name order.
    pub(super) subdirs: Vec<PathBuf>,
    /// The paths nothing is known below,
    /// because they gave no answer.
    pub(super) unanswered: Vec<PathBuf>,
    /// Those of them that the system does not let the player read.
    pub(super) denied: Vec<PathBuf>,
}

/// Lists one folder into its audio files,
/// listing metadata and subfolders in natural order.
pub(super) fn read_folder(
    folders: &mut FoldersReadAhead,
    dir: &Path,
) -> FolderListing {
    // No songs are held while this is called, so no time to report them is given.
    // `Closed` comes only for a walk that was told to end,
    // which this one never is;
    // `match` then reads the folder here, as it would for `SongsDue`, which cannot come without a time.
    let read: FolderRead = match folders.get(dir, None) {
        Waited::Answered(read) => read,
        Waited::Closed | Waited::SongsDue => crate::folder_listing::read_folder_listing(dir, dir),
    };
    return listing_of(read);
}

/// What:
///      `fn listing_of(read: FolderRead) -> FolderListing` sorts one reading into the walk's own record.
///  It takes `read` itself,
///      not a loan of it,
///      so the lists in it move over without being copied.
/// Why:
///       Both ways of reading a folder here end in the same record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listingOf(read: FolderRead): FolderListing;
/// ```
fn listing_of(read: FolderRead) -> FolderListing {
    let Some(scanned) = read.folder else {
        return FolderListing {
            files: Vec::new(),
            entries: Vec::new(),
            subdirs: Vec::new(),
            unanswered: read.unanswered,
            denied: read.denied,
        };
    };
    return FolderListing {
        files: scanned.paths,
        entries: scanned.entries,
        subdirs: scanned.subdirs,
        unanswered: read.unanswered,
        denied: read.denied,
    };
}

/// What:
///     `pub(super) fn report_folder_listing(cache, root, folder, entries)` queues one folder's own rows to the
///     cache actor's page catalog.
/// Why:
///     page clusters and the lock catalog need each folder's own files in walk order as soon as the folder is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportFolderListing(cache, root, folder, entries) {
///   const chunks = pageListingChunksForFolder(root, folder, entries);
///   if (chunks.length > 0) cache.addPageListing(chunks);
/// }
/// ```
pub(super) fn report_folder_listing(
    cache: &CacheHandle,
    root: &Path,
    folder: &Path,
    entries: &[FolderEntry],
) {
    // What:     Convert this folder's entries into per-page chunks relative to the opened root.
    // Why:      Loose root files use letter pages while subfolder files join their top folder page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chunks = pageListingChunksForFolder(root, folder, entries);
    // ```
    let chunks = crate::peakcache::pages::page_listing_chunks_for_folder(root, folder, entries);
    // What:     Queue the chunks when the folder held audio rows.
    // Why:      An empty folder has no page rows to add.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (chunks.length > 0) cache.addPageListing(chunks);
    // ```
    if !chunks.is_empty() {
        cache.add_page_listing(chunks);
    }
}

/// What:
///     `pub(super) fn report_folder_subtree(cache, root, folder)` asks the cache service to try one finished
///     folder's time locks.
/// Why:
///     the folder's subtree is complete when this is called,
///     so its locks can open the store during listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportFolderSubtree(cache, root, folder) {
///   cache.tryFolderLocks(relativeFolderParts(root, folder));
/// }
/// ```
pub(super) fn report_folder_subtree(
    cache: &CacheHandle,
    root: &Path,
    folder: &Path,
) {
    // What:     Name the folder by components relative to the opened root.
    // Why:      The lock catalog never stores an absolute path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = relativeFolderParts(root, folder);
    // ```
    let parts: Vec<String> = crate::peakcache::pages::relative_folder_parts(root, folder);
    // What:     Queue the folder for one time-lock attempt in the cache actor.
    // Why:      The actor tries the folder's locks without reading audio bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cache.tryFolderLocks(parts);
    // ```
    cache.try_folder_locks(parts);
}

/// Walks a subtree in walk order and appends every track to `out`.
/// Each folder's page listing is reported when read and its locks after its descendants finish.
pub(super) fn collect_tree(
    dir: &Path,
    out: &mut Vec<PathBuf>,
    cache: &CacheHandle,
    root: &Path,
    sink: &mut RestWalk,
) {
    // What:     Start the work stack by entering the subtree root.
    // Why:      Each enter reads one folder and later pushes one completion below its children.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stack: FolderWork[] = [{ dir, complete: false }];
    // ```
    let mut stack: Vec<FolderWork> = vec![FolderWork {
        dir: dir.to_path_buf(),
        complete: false,
    }];
    while let Some(work) = stack.pop() {
        // What:     Complete a folder after all of its descendants were entered.
        // Why:      Its time locks bind its whole subtree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (work.complete) { reportFolderSubtree(cache, root, work.dir); continue; }
        // ```
        if work.complete {
            report_folder_subtree(cache, root, &work.dir);
            continue;
        }
        let current: PathBuf = work.dir;
        let listing: FolderListing = sink.read_folder(&current);
        sink.record_listing(&current, &listing);
        report_folder_listing(cache, root, &current, &listing.entries);
        out.extend(listing.files);
        // What:     Schedule completion below every child so children report before their parent.
        // Why:      The parent's subtree locks must be tried only once all descendants are listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stack.push({ dir: current, complete: true });
        // for (const subdir of listing.subdirs.slice().reverse()) stack.push({ dir: subdir, complete: false });
        // ```
        stack.push(FolderWork {
            dir: current,
            complete: true,
        });
        let mut subdirs: Vec<PathBuf> = listing.subdirs;
        for subdir in subdirs.drain(..).rev() {
            stack.push(FolderWork {
                dir: subdir,
                complete: false,
            });
        }
    }
}

/// Walk state that holds every track in final order and sends paced batches.
pub(super) struct RestWalk {
    /// Where the listings come from,
    /// several folders ahead of the walk.
    pub(super) folders: FoldersReadAhead,
    /// Restore attempt these events belong to.
    id: u64,
    /// Opened folder that batch names are relative to.
    pub(super) root: PathBuf,
    /// Cache handle that receives folder listing and lock reports.
    pub(super) cache: CacheHandle,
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
    /// How many songs the window's list is sure to get from what was sent;
    /// see `held_songs_due_at`.
    listed: usize,
    /// When the last batch that counts in `listed` was sent;
    /// not looked at before there is one.
    listed_at: Instant,
    /// Files observed during this walk for the music-folder look.
    pub(super) observed: Vec<truepeak_core::facts_of_a_library::ObservedFile>,
    /// The paths that gave no answer during this walk.
    pub(super) unanswered: Vec<PathBuf>,
    /// Those of them that the system does not let the player read.
    pub(super) denied: Vec<PathBuf>,
}

/// Methods of the rest-walk batch state.
impl RestWalk {
    /// Builds batch state for one restore attempt.
    pub(super) fn new(
        id: u64,
        root: PathBuf,
        cache: CacheHandle,
        events: Sender<RestoreEvent>,
        wake: Thread,
        folders: FoldersReadAhead,
    ) -> RestWalk {
        return RestWalk {
            folders,
            id,
            root,
            cache,
            events,
            wake,
            pause: walk_pause(),
            out: Vec::new(),
            first_album_listed: false,
            reported: 0,
            started: walk_started(),
            listed: 0,
            listed_at: walk_started(),
            observed: Vec::new(),
            unanswered: Vec::new(),
            denied: Vec::new(),
        };
    }

    /// Sends one event and wakes the controller thread.
    pub(super) fn send(&self, event: RestoreEvent) -> bool {
        let sent: bool = self.events.send(event).is_ok();
        self.wake.unpark();
        return sent;
    }

    /// Records one folder listing for the look.
    pub(super) fn record_listing(
        &mut self,
        folder: &Path,
        listing: &FolderListing,
    ) {
        let _ = folder;
        // `.extend_from_slice` appends copies of the silent paths to the walk's list.
        self.unanswered.extend_from_slice(&listing.unanswered);
        self.denied.extend_from_slice(&listing.denied);
        for entry in &listing.entries {
            if let Some(path) = crate::music_folder_library_service::path_below_root(&self.root, &entry.path) {
                self.observed.push(truepeak_core::facts_of_a_library::ObservedFile {
                    path,
                    size: entry.size,
                    time_nanos: entry.mtime_ns,
                });
            }
        }
    }

    /// Sends the unreported tracks as one batch and takes the test pause.
    fn emit_batch(&mut self, walk_waits: bool) -> bool {
        let names: Vec<String> = names_for(&self.root, &self.out[self.reported..]);
        let first_index: usize = self.reported;
        // The window lists a batch that doubles its songs, and any sent for waiting.
        if walk_waits || self.out.len() - self.reported >= self.reported {
            self.listed = self.out.len();
            self.listed_at = Instant::now();
        }
        self.reported = self.out.len();
        let event = RestoreEvent::Batch {
            id: self.id,
            first_index,
            names,
            paths: self.out[first_index..].to_vec(),
            walk_waits,
        };
        if !self.send(event) {
            return false;
        }
        if !self.pause.is_zero() {
            sleep(self.pause);
        }
        return true;
    }

    /// What:
    ///      `fn read_folder(&mut self, dir: &Path) -> FolderListing` waits for one folder,
    ///  reporting the songs the walk holds if they become due meanwhile.
    ///  `&mut self` is a changeable loan of the walk,
    ///      `&Path` a read-only loan of a path.
    /// Why:
    ///       Songs found before a folder that does not answer must show.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readFolder(dir: string): FolderListing;
    /// ```
    pub(super) fn read_folder(&mut self, dir: &Path) -> FolderListing {
        // What:     `loop { ... }` repeats until a `return`.
        //           `match` picks the branch for the case `get` answered with.
        // Why:      After reporting the walk waits for the same folder again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (;;) { const waited = this.folders.get(dir, dueAt()); ... }
        // ```
        loop {
            let due_at: Option<Instant> = held_songs_due_at(self.started, self.listed_at, self.listed, self.out.len());
            match self.folders.get(dir, due_at) {
                Waited::Answered(read) => return listing_of(read),
                Waited::Closed => return listing_of(crate::folder_listing::read_folder_listing(dir, dir)),
                Waited::SongsDue => {
                    // Nobody taking the rows is found again by the next batch or by the end of the walk,
                    // which stop it; here the walk goes on waiting, with nothing held.
                    if !self.emit_batch(true) {
                        tracing::debug!("nobody takes the rows of this folder walk any more");
                    }
                }
            }
        }
    }

    /// Tells whether enough unreported tracks wait to report a batch now.
    fn due(&self) -> bool {
        let waiting: usize = self.out.len() - self.reported;
        return waiting >= STREAM_BATCH
            || (self.reported == 0 && waiting > 0 && self.started.elapsed() >= FIRST_BATCH_AFTER);
    }

    /// Whether the walk has run a while and doubled what it reported,
    /// which is asked once a folder's files are all taken.
    fn doubled(&self) -> bool {
        let waiting: usize = self.out.len() - self.reported;
        return waiting > 0 && waiting >= self.reported && self.started.elapsed() >= FIRST_BATCH_AFTER;
    }

    /// Appends one track and reports a batch when due.
    fn push_path(&mut self, path: &Path) -> bool {
        self.out.push(path.to_path_buf());
        if !self.due() {
            return true;
        }
        return self.emit_batch(false);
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
        // So that a slow drive's list grows while it is read, and the first folder is whole.
        if self.doubled() {
            return self.emit_batch(false);
        }
        return true;
    }

    /// Reports the remaining unreported tracks if any.
    pub(super) fn finish(&mut self) -> bool {
        if self.reported < self.out.len() {
            return self.emit_batch(false);
        }
        return true;
    }
}

/// Walks one subtree in walk order and appends its tracks to `sink`.
/// Each folder reports its own page listing when read and its time locks after its subtree finishes.
pub(super) fn walk_subtree_batched(
    dir: &Path,
    sink: &mut RestWalk,
) -> bool {
    // What:     Start the work stack by entering the subtree root.
    // Why:      Each enter reads one folder and later pushes one completion below its children.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stack: FolderWork[] = [{ dir, complete: false }];
    // ```
    let mut stack: Vec<FolderWork> = vec![FolderWork {
        dir: dir.to_path_buf(),
        complete: false,
    }];
    while let Some(work) = stack.pop() {
        // What:     Complete a folder after all of its descendants were entered.
        // Why:      Its time locks bind its whole subtree, and the walk can open the cache before it ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (work.complete) { reportFolderSubtree(sink.cache, sink.root, work.dir); continue; }
        // ```
        if work.complete {
            report_folder_subtree(&sink.cache, &sink.root, &work.dir);
            continue;
        }
        let current: PathBuf = work.dir;
        let listing: FolderListing = sink.read_folder(&current);
        sink.record_listing(&current, &listing);
        report_folder_listing(&sink.cache, &sink.root, &current, &listing.entries);
        // What:     Report a leaf folder's subtree before pushing its tracks into the paced batch.
        // Why:      The test pause after a batch must not delay the leaf's time-lock attempt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (listing.subdirs.length === 0) reportFolderSubtree(sink.cache, sink.root, current);
        // ```
        if listing.subdirs.is_empty() {
            report_folder_subtree(&sink.cache, &sink.root, &current);
        }
        if !sink.push_folder(&listing.files) {
            return false;
        }
        // What:     Schedule completion below every child so children report before their parent.
        // Why:      The parent's subtree locks must be tried only once all descendants are listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (listing.subdirs.length > 0) {
        //   stack.push({ dir: current, complete: true });
        //   for (const subdir of listing.subdirs.slice().reverse()) stack.push({ dir: subdir, complete: false });
        // }
        // ```
        if !listing.subdirs.is_empty() {
            stack.push(FolderWork {
                dir: current,
                complete: true,
            });
            let mut subdirs: Vec<PathBuf> = listing.subdirs;
            for subdir in subdirs.drain(..).rev() {
                stack.push(FolderWork {
                    dir: subdir,
                    complete: false,
                });
            }
        }
    }
    return true;
}
