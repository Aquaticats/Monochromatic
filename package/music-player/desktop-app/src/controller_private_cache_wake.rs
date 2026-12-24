//! Waking the private cache once the open folder turns out not to hold its own levels.
//!
//! What:
//! `wake_private_cache` wakes the sleeping cache and hands it,
//! from a thread of its own,
//! the listing of the open folder.
//! `restore_a_sealed_place` wakes it for a session file that keeps the selected track's name sealed.
//! Why:
//! while the music folder can be written the private cache is fed no listing,
//! tries no lock,
//! opens no store and asks no keystore.

/// Import everything the parent module imports,
/// the `Controller` among it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from './controller_music_folder';
/// ```
use super::*;

/// What:
///     `PrivateListing` hands the cache each folder of a walk:
///     its page rows as soon as the folder is read,
///     and its time locks once the folders below it are done.
///     `struct` with the `impl` below is a class implementing an interface.
/// Why:
///     The cache unlocks its rows from exactly these two calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PrivateListing implements BatchListener { constructor(cache: CacheHandle, root: string) {} }
/// ```
struct PrivateListing {
    /// The cache being woken.
    cache: crate::peakcache::CacheHandle,
    /// The open folder,
    /// which every folder is named below.
    root: PathBuf,
}

/// The walk's callbacks.
impl crate::scan_stream::BatchListener for PrivateListing {
    /// Batches of paths go nowhere:
    /// the list is already shown.
    fn on_batch(&mut self, _batch: &[PathBuf]) {}

    /// Send one folder's page rows.
    fn on_folder_complete(
        &mut self,
        folder: &Path,
        entries: &[crate::scan_stream::FolderEntry],
    ) {
        // `&self.root` lends the path: the callee reads it and keeps nothing.
        let chunks = crate::peakcache::pages::page_listing_chunks_for_folder(&self.root, folder, entries);
        if !chunks.is_empty() {
            self.cache.add_page_listing(chunks);
        }
    }

    /// Try the time locks of one finished folder.
    fn on_folder_subtree_complete(
        &mut self,
        folder: &Path,
        _entries: &[crate::scan_stream::FolderEntry],
    ) {
        let parts = crate::peakcache::pages::relative_folder_parts(&self.root, folder);
        self.cache.try_folder_locks(parts);
    }
}

/// The controller's side of the waking.
impl Controller {
    /// What:
    ///     `wake_private_cache` wakes the cache,
    ///     if it sleeps,
    ///     and starts the thread that walks the open folder for it.
    ///     `mpsc::channel` is a queue with a sending and a receiving end,
    ///     here carrying the one "done" message back.
    /// Why:
    ///     The folder cannot hold its levels,
    ///     so the cache needs what it was not told while it slept.
    ///     The walk is made again because nobody keeps the sizes and times of the first one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wakePrivateCache(): void
    /// ```
    pub(crate) fn wake_private_cache(&mut self) {
        if !self.peaks.is_asleep() {
            return;
        }
        self.peaks.wake_up();
        // `Ordering::Release` shows this to the sweep's threads that read the flag afterwards.
        self.music_folder_start
            .private_levels
            .store(true, std::sync::atomic::Ordering::Release);
        // `let ... else` leaves early when the `Option` is empty.
        let Some(root) = self.source_root.clone() else {
            return;
        };
        // The keystore may be asked from here on, so its notices may show.
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FirstAlbumListed));
        let (done_in, done) = mpsc::channel::<()>();
        // `clone` copies the handle, not the cache; `current` names this thread so the walk can wake it.
        let cache = self.peaks.clone();
        let wake: Thread = thread::current();
        // `move || { ... }` is an arrow function that takes ownership of what it uses, run on a new thread.
        let _detached = thread::spawn(move || {
            cache.begin_listing();
            let mut listing = PrivateListing {
                cache: cache.clone(),
                root: root.clone(),
            };
            let tracks: Vec<PathBuf> = crate::scan_stream::scan_streaming(&root, usize::MAX, &mut listing);
            cache.finish_listing();
            cache.relock_unit(&tracks);
            if done_in.send(()).is_ok() {
                wake.unpark();
            }
        });
        // `Some(...)` is the present form of `Option`.
        self.music_folder_start.wake_feed = Some(done);
        self.tell_startable_tracks();
    }

    /// What:
    ///     `restore_a_sealed_place` wakes the cache and asks it for the track the session file keeps sealed.
    /// Why:
    ///     That name is newer than anything the folder holds,
    ///     so it was written while the folder could not be,
    ///     and only the keystore opens it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restoreASealedPlace(root: string, position: number): void
    /// ```
    pub(crate) fn restore_a_sealed_place(
        &mut self,
        root: &Path,
        position: f64,
    ) {
        self.wake_private_cache();
        self.start_cached_restore_wait(&root.to_path_buf(), None, position);
    }

    /// What:
    ///     `poll_private_listing` looks whether the waking walk has ended.
    ///     `try_recv` never waits.
    /// Why:
    ///     Once the listing is in,
    ///     the sweep and the startable tracks are asked again so the cache's levels arrive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollPrivateListing(): boolean
    /// ```
    pub(crate) fn poll_private_listing(&mut self) -> bool {
        let Some(done) = self.music_folder_start.wake_feed.as_ref() else {
            return false;
        };
        if done.try_recv().is_err() {
            return false;
        }
        self.music_folder_start.wake_feed = None;
        self.start_queue_measurement();
        self.tell_startable_tracks();
        return true;
    }
}
