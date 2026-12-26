//! The listener of a folder walk and the walk that sends its batches,
//! observed files and page rows.

/// Import the parent module's types,
/// reply and walk-again comparison.
use super::*;
/// Import what a walk reports to and the folder entry it carries.
use crate::scan_stream::{
    BatchListener,
    FolderEntry,
};

/// Listener of a walk:
/// size and time of every file,
/// and either the page rows kept (walk again) or passed on (plain open).
pub(super) struct Listener<'a> {
    /// Root the rows and observed paths are relative to.
    root: &'a Path,
    /// Where batches go.
    reply: &'a Reply,
    /// The cache a plain open reports to as it walks;
    /// `None` (Rust's `undefined`) keeps the rows for the answer.
    cache: Option<&'a CacheHandle>,
    /// Kept page rows.
    chunks: Vec<PageListingChunk>,
    /// Every audio file seen.
    pub(super) observed: Vec<ObservedFile>,
    /// Whether every folder was listed.
    pub(super) unanswered: Vec<PathBuf>,
    /// The paths of those that the system denies.
    pub(super) denied: Vec<PathBuf>,
    /// How many tracks the batches sent so far hold.
    sent: usize,
    /// The test and measurement pause between batches.
    pause: std::time::Duration,
}

/// Sending what a walk on the asking thread has found.
impl Listener<'_> {
    /// Send one batch of a plain open;
    /// `walk_waits` says it goes because the walk waits for a folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report(batch: string[], walkWaits: boolean): void
    /// ```
    fn report(
        &mut self,
        batch: &[PathBuf],
        walk_waits: bool,
    ) {
        if self.cache.is_none() {
            return;
        }
        self.reply.send(Answer::Batch {
            first_index: self.sent,
            names: crate::scan_stream::batch_names(self.root, batch),
            paths: batch.to_vec(),
            walk_waits,
        });
        self.sent += batch.len();
        if !self.pause.is_zero() {
            std::thread::sleep(self.pause);
        }
    }
}

/// What a walk on the asking thread does with each folder.
impl BatchListener for Listener<'_> {
    /// Ask the real drive,
    /// and nothing more once the folder is closed.
    fn how_folders_are_asked(&self) -> crate::folders_read_ahead::HowFoldersAreAsked {
        return crate::folders_read_ahead::HowFoldersAreAsked {
            // `Arc::clone` hands out another share of the flag.
            abandoned: Arc::clone(&self.reply.abandoned),
            // `.clone()` copies the handle for this walk.
            ..crate::folders_read_ahead::HowFoldersAreAsked::telling(self.reply.known.clone())
        };
    }

    /// Show one batch of a plain open.
    fn on_batch(
        &mut self,
        batch: &[PathBuf],
    ) {
        self.report(batch, false);
    }

    /// Show what a plain open holds while it waits for a folder.
    fn on_walk_waits(
        &mut self,
        batch: &[PathBuf],
    ) {
        self.report(batch, true);
    }

    /// Keep or pass on one folder's rows and record its files.
    fn on_folder_complete(
        &mut self,
        folder: &Path,
        entries: &[FolderEntry],
    ) {
        let chunks =
            crate::peakcache::pages::page_listing_chunks_for_folder(self.root, folder, entries);
        // `match` takes the `Option` apart,
        // like `if (cache !== undefined)`.
        match self.cache {
            Some(cache) => {
                // A sleeping cache would drop the rows: the flag only spares sending them.
                if !chunks.is_empty() && !cache.is_asleep() && !self.reply.is_abandoned() {
                    cache.add_page_listing(chunks);
                }
            }
            None => self.chunks.extend(chunks),
        }
        for entry in entries {
            if let Some(path) =
                crate::music_folder_library_service::path_below_root(self.root, &entry.path)
            {
                self.observed.push(ObservedFile {
                    path,
                    size: entry.size,
                    time_nanos: entry.mtime_ns,
                });
            }
        }
    }

    /// Try a plain open's time locks for one finished folder.
    fn on_folder_subtree_complete(
        &mut self,
        folder: &Path,
        _entries: &[FolderEntry],
    ) {
        if let Some(cache) = self.cache
            && !self.reply.is_abandoned()
        {
            cache.try_folder_locks(crate::peakcache::pages::relative_folder_parts(
                self.root, folder,
            ));
        }
    }

    /// Remember a path that gave no answer.
    fn on_unanswered(
        &mut self,
        path: &Path,
    ) {
        // `.to_path_buf()` copies the lent path, because the listener keeps it.
        self.unanswered.push(path.to_path_buf());
    }

    /// Remember a path the system denies.
    fn on_denied(
        &mut self,
        path: &Path,
    ) {
        self.denied.push(path.to_path_buf());
    }
}

/// A listener that has seen nothing yet.
pub(super) fn listener<'a>(
    root: &'a Path,
    reply: &'a Reply,
    cache: Option<&'a CacheHandle>,
) -> Listener<'a> {
    return Listener {
        root,
        reply,
        cache,
        chunks: Vec::new(),
        observed: Vec::new(),
        unanswered: Vec::new(),
        denied: Vec::new(),
        sent: 0,
        pause: crate::scan_stream::pause_from_environment(),
    };
}

/// The loaded file's version now.
pub(super) fn drive_now(loaded: Option<PathBuf>) -> DriveNow {
    let mut now: DriveNow = DriveNow::default();
    if let Some(path) = loaded
        && let Some(version) = crate::peakcache::fingerprint(&path)
    {
        now.loaded = Some((path, version));
    }
    return now;
}

/// Walk the whole folder again.
pub(super) fn walk_again(
    root: &Path,
    base: Arc<Vec<PathBuf>>,
    loaded: Option<PathBuf>,
    device: Option<u64>,
    reply: &Reply,
) {
    tracing::info!(root = %root.display(), "the folder is walked again and every track is refreshed");
    let mut listening: Listener<'_> = listener(root, reply, None);
    // `usize::MAX` as the batch size means no batch is ever reported.
    let fresh: Vec<PathBuf> = scan_streaming(root, usize::MAX, &mut listening);
    let drive: DriveNow = drive_now(loaded);
    let relisted: Relisted = relist(base, root, fresh, &listening.unanswered);
    // Looked at after the walk: a drive that left during it must not have its tracks dropped.
    if crate::folder_presence::is_gone(root, device) {
        reply.send(Answer::Gone);
        return;
    }
    reply.send(Answer::Walked {
        relisted,
        observed: listening.observed,
        chunks: listening.chunks,
        drive,
    });
}
