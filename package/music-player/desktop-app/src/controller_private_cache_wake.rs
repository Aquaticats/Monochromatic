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
pub(super) struct PrivateListing {
    /// The cache being woken.
    cache: crate::peakcache::CacheHandle,
    /// The open folder,
    /// which every folder is named below.
    root: PathBuf,
    /// Set when the folder is left behind:
    /// nothing more is asked and the cache gets nothing more.
    abandoned: Arc<std::sync::atomic::AtomicBool>,
}

/// Around the walk.
impl PrivateListing {
    /// One walk's listing for `cache`,
    /// of the folder `root`.
    pub(super) fn new(
        cache: crate::peakcache::CacheHandle,
        root: PathBuf,
        abandoned: Arc<std::sync::atomic::AtomicBool>,
    ) -> PrivateListing {
        return PrivateListing {
            cache,
            root,
            abandoned,
        };
    }

    /// Say that a listing begins.
    pub(super) fn begin(&self) {
        if self.abandoned.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        self.cache.begin_listing();
    }

    /// Say that the listing ended,
    /// which waits for the cache's thread,
    /// and have the locks of `tracks` rebuilt.
    /// A quit cuts the walk short:
    /// `tracks` is then no whole list,
    /// and nothing is said.
    pub(super) fn end(
        &self,
        tracks: &[PathBuf],
    ) {
        if self.abandoned.load(std::sync::atomic::Ordering::Acquire)
            || crate::sweep_gate::SweepGate::shared().is_quitting()
        {
            return;
        }
        self.cache.finish_listing();
        self.cache.relock_unit(tracks);
    }
}

/// The walk's callbacks.
impl crate::scan_stream::BatchListener for PrivateListing {
    /// Ask the real drive,
    /// and nothing more once the folder is left behind.
    fn how_folders_are_asked(&self) -> crate::folders_read_ahead::HowFoldersAreAsked {
        return crate::folders_read_ahead::HowFoldersAreAsked {
            abandoned: Arc::clone(&self.abandoned),
            ..crate::folders_read_ahead::HowFoldersAreAsked::telling(None)
        };
    }

    /// Batches of paths go nowhere:
    /// the list is already shown.
    fn on_batch(
        &mut self,
        _batch: &[PathBuf],
    ) {
    }

    /// Send one folder's page rows.
    fn on_folder_complete(
        &mut self,
        folder: &Path,
        entries: &[crate::scan_stream::FolderEntry],
    ) {
        if self.abandoned.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        // `&self.root` lends the path: the callee reads it and keeps nothing.
        let chunks =
            crate::peakcache::pages::page_listing_chunks_for_folder(&self.root, folder, entries);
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
        if self.abandoned.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let parts = crate::peakcache::pages::relative_folder_parts(&self.root, folder);
        self.cache.try_folder_locks(parts);
    }
}

/// The controller's side of the waking.
impl Controller {
    /// What:
    ///     `wake_or_sleep_for` puts the cache to sleep for a folder being opened,
    ///     or leaves it awake for one that refused its last write.
    /// Why:
    ///     Such a folder's launch shows the list and the place at once only through the private cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wakeOrSleepFor(root: string): void
    /// ```
    pub(crate) fn wake_or_sleep_for(
        &mut self,
        root: &Path,
    ) {
        if crate::refusing_folders::refused(root) {
            self.peaks.wake_up();
        } else {
            self.peaks.sleep();
        }
        self.tell_whether_levels_need_the_keyring();
    }

    /// What:
    ///     `tell_whether_levels_need_the_keyring` tells the window whether the open folder's levels
    ///     go through the private cache.
    ///     `Ordering::Acquire` reads the flag the measuring threads read.
    /// Why:
    ///     a sleeping cache holds nothing of this folder,
    ///     and a folder that takes new levels itself waits for no keyring either.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tellWhetherLevelsNeedTheKeyring(): void
    /// ```
    pub(crate) fn tell_whether_levels_need_the_keyring(&self) {
        let needed: bool = !self.peaks.is_asleep()
            && self
                .music_folder_start
                .private_levels
                .load(std::sync::atomic::Ordering::Acquire);
        self.emit(Update::LevelsNeedKeyring(needed));
    }

    /// What:
    ///     `remember_refusal` records what a write said about the opened folder.
    ///     A folder that takes writes is only looked up while the cache is awake,
    ///     since a refusal is what wakes it.
    /// Why:
    ///     The next launch decides by it whether the cache starts awake.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rememberRefusal(hasRefused: boolean): void
    /// ```
    pub(crate) fn remember_refusal(
        &self,
        has_refused: bool,
    ) {
        if !has_refused && self.peaks.is_asleep() {
            return;
        }
        if let Some(root) = self.music_folder_start.root.as_ref() {
            crate::refusing_folders::remember(root, has_refused);
        }
    }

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
        // The sweep that shows what the cache holds is due once the listing is in.
        self.music_folder_start.measurement_wanted = true;
        // `Ordering::Release` shows this to the sweep's threads that read the flag afterwards.
        self.music_folder_start
            .private_levels
            .store(true, std::sync::atomic::Ordering::Release);
        self.tell_whether_levels_need_the_keyring();
        // `let ... else` leaves early when the `Option` is empty.
        let Some(root) = self.source_root.clone() else {
            return;
        };
        // The keystore may be asked from here on, so its notices may show.
        let (done_in, done) = mpsc::channel::<()>();
        // `clone` copies the handle, not the cache; `current` names this thread so the walk can wake it.
        let cache = self.peaks.clone();
        let wake: Thread = thread::current();
        let abandoned: Arc<std::sync::atomic::AtomicBool> =
            Arc::clone(&self.music_folder_start.wake_abandoned);
        // `move || { ... }` is an arrow function that takes ownership of what it uses, run on a new thread.
        let _detached = thread::spawn(move || {
            let mut listing = PrivateListing::new(cache, root.clone(), abandoned);
            listing.begin();
            let tracks: Vec<PathBuf> =
                crate::scan_stream::scan_streaming(&root, usize::MAX, &mut listing);
            listing.end(&tracks);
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
        // Two things can hold a sweep back: a waking cache's listing, and a walk answered before the cache had it.
        // A sender that is gone without sending has nothing left to give either.
        let woke: bool = matches!(&self.music_folder_start.wake_feed, Some(done) if !matches!(done.try_recv(), Err(mpsc::TryRecvError::Empty)));
        let settled: bool = matches!(&self.music_folder_start.listing_settling, Some(done) if !matches!(done.try_recv(), Err(mpsc::TryRecvError::Empty)));
        if woke {
            self.music_folder_start.wake_feed = None;
        }
        if settled {
            self.music_folder_start.listing_settling = None;
        }
        if !woke && !settled {
            return false;
        }
        if self.music_folder_start.measurement_wanted {
            self.start_queue_measurement();
        }
        // A saved track known only by its sealed name can be asked for now, unless a row was chosen since.
        if let Some((position, unanswered)) = self.folder_questions.sealed_ask.take()
            && self.queue.current_path().is_none()
        {
            self.ask_for_sealed_selection(position, unanswered);
        }
        // Only a woken cache has to be told again; a settled walk's install already told it what it needs.
        if woke {
            self.tell_startable_tracks();
        }
        return true;
    }
}
