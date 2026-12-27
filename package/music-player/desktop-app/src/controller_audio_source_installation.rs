//! Installing a Source Root and walking it into the queue.
//!
//! What:
//! `rewatch_source_root` registers the watcher,
//! `begin_opening_without_the_cache` adopts a folder whose walk then runs on a thread of its own,
//! `load_current` opens the selected track,
//! and `install_source` and `install_source_silently` hand a decoder to the output.
//! Why:
//! those are the path from a folder on disk to a decoder the audio thread reads,
//! so they are read together,
//! split from `src/controller_audio.rs` to stay within the line budget.

/// What:
///      `use std::path::{Path, PathBuf}` brings the borrowed and owned filesystem path types.
/// Why:
///      A decoder is opened from a borrowed `&Path`,
///  and the walk hands each found file on as an owned `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is just a string in TS
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///      `use crate::command::Update` brings the engine-to-window message enum.
/// Why:
///      Installing a source announces the new queue and the current track with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Update } from "./command";
/// ```
use crate::command::Update;
/// What:
///      `use crate::controller::Controller` brings the state struct these methods are added to.
/// Why:
///      This file is one `impl Controller` block,
///  so the type must be in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from "./controller";
/// ```
use crate::controller::Controller;
/// What:
///      `use crate::decode::Source` brings the decoder trait a source implements.
/// Why:
///      Both install methods take a `Box<dyn Source>`,
///  and its `spec`,
///  `next_chunk` and `seek` methods must be in scope to drive it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Source } from "./decode";
/// ```
use crate::decode::Source;
/// Import the shared keystore notice event type the folder open reports.
use truepeak_core::KeystoreNoticeEvent;
/// What:
///      `impl Controller` with the five methods that install a Source Root,
///  walk it into the queue and hand a decoder to the output.
/// Why:
///       The type is declared in `controller.rs`,
///  and Rust lets one type's methods live in several `impl` blocks,
///  which is what keeps each file within the line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Controller.prototype.installSource = function (...) { ... }
/// ```
impl Controller {
    /// Opens the decoder of the track that is about to be heard,
    /// over its file held in memory.
    /// Called on the player's thread;
    /// it waits for the pieces the start needs and no others,
    /// and a newer command can end that wait without marking the song broken.
    pub(crate) fn open_heard(
        &mut self,
        path: &Path,
    ) -> Result<Box<dyn Source>, crate::error::PlayerError> {
        self.open_given_up = false;
        let ticket = self.drive_wait.begin_opening(path);
        if !self.drive_wait.still_wanted(ticket) {
            let _ = self.drive_wait.finish(ticket);
            self.open_given_up = true;
            return Err(crate::drive_wait::wait_ended_error());
        }
        let Some(held) = self
            .read_ahead
            .play_checked(path, Some((&self.drive_wait, ticket)))
        else {
            let _ = self.drive_wait.finish(ticket);
            self.open_given_up = true;
            return Err(crate::drive_wait::wait_ended_error());
        };
        // `std::thread::current()` is this thread; a piece that arrives wakes it.
        held.wake_on_news(std::thread::current());
        if !self.drive_wait.attach_opening(ticket, &held) {
            let _ = self.drive_wait.finish(ticket);
            self.read_ahead.forget_if_spent(path);
            self.open_given_up = true;
            return Err(crate::drive_wait::wait_ended_error());
        }
        let opened = crate::decode::open_heard_interruptible(path, held);
        let cancelled: bool = self.drive_wait.finish(ticket);
        if cancelled {
            self.read_ahead.forget_if_spent(path);
            self.open_given_up = true;
            return Err(crate::drive_wait::wait_ended_error());
        }
        return opened;
    }

    /// What:
    ///      `pub(crate) fn rewatch_source_root(&mut self)`.
    ///  Point the file watcher at the current Source Root (if both a root and a watcher exist).
    ///  `pub(crate)` so the open/restore handlers in `controller.rs` can call it.
    /// Why:
    ///       Called after every open/restore so on-disk changes to the newly-loaded root drive a `Rescan`;
    ///  a no-op in tests (no watcher) and when no root is set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rewatchSourceRoot(): void { if (this.sourceRoot && this.watcher) this.watcher.watch(this.sourceRoot); }
    /// ```
    pub(crate) fn rewatch_source_root(&mut self) {
        // Another folder than the one whose drive leaves is read as usual.
        self.forget_a_left_drive_if_elsewhere();
        // A folder is being opened: whatever was asked about the one before is dropped.
        self.forget_folder_questions();
        // What:     `if let Some(root) = self.source_root.clone() { ... }`. Clone the root so
        //           the immutable borrow ends before the mutable watcher borrow.
        // Why:      Nothing to watch without a root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.sourceRoot) { ... }
        // ```
        if let Some(root) = self.source_root.clone() {
            // The watcher tells what changed inside; this watch tells when the folder itself goes.
            self.watch_presence(&root);
            // What:     `if let Some(watcher) = self.watcher.as_mut() { watcher.watch(&root); }`.
            //           Mutably borrow the watcher and re-point it.
            // Why:      Only the running app has a watcher; tests skip this.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.watcher?.watch(root);
            // ```
            if let Some(watcher) = self.watcher.as_mut() {
                // The walks that follow tell it each folder, so it reads none itself.
                self.known_folders = Some(watcher.watch_as_read(&root));
            }
        } else {
            // No folder is open: stop watching the one before, its presence included.
            if let Some(watcher) = self.watcher.as_mut() {
                watcher.unwatch();
                self.known_folders = None;
            }
            self.folder_presence = None;
        }
    }

    /// What:
    /// `fn begin_opening_without_the_cache(&mut self, root: &Path)` adopts `root` as the Source Root
    /// before anything on the drive is asked:
    /// the window is told that the folder is being read,
    /// and the watcher is pointed at it.
    /// The queue keeps the old list until the walk answers,
    /// so what plays goes on playing.
    /// Why:
    /// "The Queue is the scan of the Source Root" (see CONTEXT.md),
    /// and the scan runs on a thread of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginOpeningWithoutTheCache(root: string): void
    /// ```
    pub(crate) fn begin_opening_without_the_cache(
        &mut self,
        root: &Path,
    ) {
        // A normal open replaces any restore still walking the old root.
        self.restore_run = None;
        self.restore_notice_wait = None;
        self.restore_generation = self.restore_generation.wrapping_add(1);
        // What:     `self.source_root = Some(root.to_path_buf());`. Remember the directory the queue
        //           is scanned from. `.clone()` because `root` is moved into `expand_paths`.
        // Why:      The session, the watcher, and any rescan need the root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.sourceRoot = root;
        // ```
        // What:     `self.emit(Update::Reading { name });`. Tell the window the walk has started.
        // Why:      Until the queue arrives the window used to say "No folder is open" (EM1); now it can say that the
        //           folder is being read.
        self.emit(Update::Reading {
            name: crate::controller_measures::display_name_of(root),
        });
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FolderOpened));
        self.source_root = Some(root.to_path_buf());
        self.the_source_is_a_folder_now();
        // A newly opened folder starts with no file reported as unplayable, so its rows are marked again.
        {
            let mut reported = crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.reported_unplayable,
            );
            reported.clear();
        }
        // What:     `self.rewatch_source_root();`. Point the file watcher at the new root so
        //           its changes drive live `Rescan`s.
        // Why:      Live updating follows whatever is currently open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.rewatchSourceRoot();
        // ```
        self.rewatch_source_root();
    }

    /// Scan `root` into the queue and nothing more,
    /// for tests of the walk itself:
    /// the same asking thread a plain open uses,
    /// waited for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async scanRootIntoQueue(root: string): Promise<void>
    /// ```
    #[cfg(test)]
    pub(crate) fn scan_root_into_queue(
        &mut self,
        root: PathBuf,
    ) {
        self.begin_opening_without_the_cache(&root);
        self.ask_plain_open(root, None);
        self.await_folder_answers_in_a_test();
    }

    /// What:
    ///      `pub(crate) fn load_current(&mut self) -> bool`.
    ///  Open the queue's current track into a decoder + reconfigure output.
    ///  Returns whether a track was loaded.
    ///  Skips past files that fail to open.
    ///  `pub(crate)` so the command-handling half can call it.
    /// Why:
    ///       One place that turns "current path" into live playback state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// loadCurrent(): boolean { ... }
    /// ```
    pub(crate) fn load_current(&mut self) -> bool {
        self.open_given_up = false;
        // What:     `let max_attempts = self.queue.len();`. How many opens to try before
        //           giving up.
        // Why:      `advance` now ALWAYS loops its scope (no end-of-queue `None`), so a queue
        //           of all-unreadable files would otherwise spin forever; cap the retries at
        //           the track count. Confinement is intentional: when a whole page is
        //           unreadable, stop rather than jump to another page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxAttempts = this.queue.len();
        // ```
        // What is to be heard goes first: background readers wait from here until the sound ring is full.
        self.heard_until_sound = Some(self.shared_by_sweeps.turns.heard.raise());
        // A load asks for a missing output at once.
        self.ask_for_sound_output(std::time::Instant::now());
        let max_attempts = self.queue.len();
        // What:     `let mut failed: Vec<PathBuf> = Vec::new();`. The files this call could not open.
        // Why:      They are announced once when the call ends, so the window can name them (PB1).
        let mut failed: Vec<PathBuf> = Vec::new();
        let mut failed_no_sound: Vec<PathBuf> = Vec::new();
        // What:     `let mut attempts = 0;`. Count of failed opens so far.
        // Why:      Compare against `max_attempts` to bound the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let attempts = 0;
        // ```
        let mut attempts = 0;
        // What:     `loop { ... }`. Iterate the queue, advancing past any unreadable file.
        //           Iterative (not recursive) so a long run of bad files cannot overflow the
        //           stack.
        // Why:      Robustly find the next playable track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        // With the folder away only a file held in memory can be read, and a missing one is not marked.
        loop {
            // What:     `let path = match self.queue.current_path() { ... };`. Copy the
            //           current path out (`.clone()` -> owned `PathBuf`), or return `false`
            //           if the queue is empty.
            // Why:      Need an owned path to open and to release the queue borrow.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = this.queue.currentPath(); if (!path) return false;
            // ```
            let path = match self.queue.current_path() {
                // What:     `Some(p) => p.clone()`. `.clone()` makes an owned `PathBuf`.
                // Why:      Outlive the borrow into the queue.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // path = currentPath;
                // ```
                Some(p) => p.clone(),
                // What:     `None => return false`. Empty queue.
                // Why:      Nothing to load.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return false;
                // ```
                None => return false,
            };

            // What:     `match self.open_heard(&path) { ... }`. Try to open a decoder.
            //           `&path` lends it. Returns `Result<Box<dyn Source>, PlayerError>`.
            // Why:      Build the source.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { const source = this.openHeard(path); ... } catch (e) { ... }
            // ```
            if !self.can_be_read(&path) {
                self.report_after_a_look(failed, failed_no_sound);
                return false;
            }
            match self.open_heard(&path) {
                // What:     `Ok(source) => { self.install_source(source, &path); return true; }`.
                //           Loaded: install it and report success.
                // Why:      Begin playing this track.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.installSource(source, path); return true;
                // ```
                Ok(source) => {
                    self.install_source(source, &path);
                    self.report_after_a_look(failed, failed_no_sound);
                    return true;
                }
                // What:     `Err(e) => { ... }`. Could not open this file; bind the error.
                // Why:      Skip to the next track.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // catch (e) { ... }
                // ```
                Err(e) if crate::drive_wait::is_wait_ended(&e) => {
                    // A newer command won; its own command does the next work.
                    self.open_given_up = true;
                    return false;
                }
                Err(e) => {
                    // What:     `tracing::warn!(path = %path.display(), error = %e, "cannot open
                    //           file");`. Log the failure as a structured event; `%` formats the
                    //           path and error via Display. The module path is the tag.
                    // Why:      Surface the bad file.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // logger.warn(`cannot open ${path}: ${e}`);
                    // ```
                    tracing::warn!(path = %path.display(), error = %e, "cannot open file");
                    // Before the file is called unplayable, or another is tried, the folder is looked at.
                    if self.waiting_failures.walk_waits
                        && !crate::drive_answer::is_denial(&e)
                        && self.look_at_the_folder()
                    {
                        self.waiting_failures.walked = Some(path);
                        return false;
                    }
                    // What:     `attempts += 1;`. Count this failed open.
                    // Why:      Track progress toward the retry cap.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // attempts += 1;
                    // ```
                    attempts += 1;
                    // Nobody is told by a notification about a file the system denies: that is the person's own
                    // setting. The failure says so itself, so the drive is not asked again.
                    if !crate::drive_answer::is_denial(&e) {
                        if e.cause() == crate::error::PlayerErrorCause::NoSound {
                            failed_no_sound.push(path.clone());
                        } else {
                            failed.push(path.clone());
                        }
                    }
                    // What:     `if attempts >= max_attempts { return false; }`. Give up after
                    //           trying every track once (advance loops, so it never returns
                    //           `None` on its own for a non-empty queue).
                    // Why:      Avoid an endless loop when all files are bad.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (attempts >= maxAttempts) return false;
                    // ```
                    if attempts >= max_attempts {
                        self.report_after_a_look(failed, failed_no_sound);
                        return false;
                    }
                    // What:     `self.queue.advance(false);`. Step forward within the scope;
                    //           the returned index is ignored (we only need the cursor
                    //           moved). `advance` returns an `Option` that is not
                    //           `#[must_use]`, so discarding it is fine.
                    // Why:      Retry the loop with the next current track.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // this.queue.advance(false);
                    // ```
                    self.queue.advance(false);
                    // Otherwise the loop retries with the new current track.
                }
            }
        }
    }

    /// What:
    ///      `fn install_source(&mut self, source: Box<dyn Source>, path: &Path)`.
    ///  Store the source,
    ///  reconfigure the output,
    ///  resolve the track's normalization gain,
    ///           reset position,
    ///  and tell the UI what is playing.
    /// Why:
    ///       The common setup after a successful `open`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installSource(source: Source, path: string): void { ... }
    /// ```
    pub(crate) fn install_source(
        &mut self,
        source: Box<dyn Source>,
        path: &Path,
    ) {
        let duration_secs: f64 = self.install_source_silently(source, path);
        self.note_loaded_track(path);
        // What:     `self.emit_now_playing(path, duration_secs);`. Tell the UI which track plays and put the seek bar at zero.
        // Why:      The same announcement is made when a track that was queued behind the audible one
        //           becomes audible (`cross_track_boundary`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emitNowPlaying(path, durationSecs);
        // ```
        self.emit_now_playing(path, duration_secs);
    }

    /// What:
    ///      `pub(crate) fn install_source_silently(&mut self, source: Box<dyn Source>, path: &Path) -> f64`.
    ///  Everything `install_source` does except telling the window which track plays;
    /// returns the new file's duration.
    /// Why:
    ///       D113:
    /// a playing file that was replaced is loaded again where it was.
    /// The window already shows that track,
    /// so announcing it would move the person's page and flash the seek bar to zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installSourceSilently(source: Source, path: string): number { ...; return spec.durationSecs; }
    /// ```
    pub(crate) fn install_source_silently(
        &mut self,
        source: Box<dyn Source>,
        path: &Path,
    ) -> f64 {
        // What:     `let spec = source.spec();`. Copy the stream's rate/channels/duration
        //           (`AudioSpec` is `Copy`).
        // Why:      Needed to configure the output and the position math.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spec = source.spec();
        // ```
        let spec = source.spec();

        // What:     `self.staged = None;`. Forget a next track that was opened early.
        // Why:      Loading a track rebuilds the output, so whatever was queued behind the old track is gone,
        //           and the track now being loaded replaces it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.staged = null;
        // ```
        self.audio.clear_staged();
        self.staged_path = None;
        self.waiting_for_next = false;
        // The song is open and stands at its start; who wants another place in it asks for that after this.
        self.place_to_reach = None;

        // What:     `self.loaded_file = Some((path, fingerprint))`. Remember which file the decoder was opened on.
        // Why:      A rescan compares it with the file on disk, so a paused track whose file was replaced is loaded again (D113).
        let version: Option<u64> = self.fingerprint_of_held_or_file(path);
        match version {
            Some(key) => self.loaded_file = Some((path.to_path_buf(), key)),
            None => self.loaded_file = None,
        }

        // What:     `self.prepare_peak_for_path(path);`. Start the current-track
        //           peak swap path: cache hit applies immediately; cache miss sets
        //           fallback gain and stores a pending measurement receiver.
        // Why:      Loading no longer blocks on a full-track true-peak decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.preparePeakForPath(path);
        // ```
        self.prepare_peak_for_path(path, spec);

        // What:     `self.configure_output(spec);`. Point the output at this track's format
        //           when an output exists.
        // Why:      One helper serves a normal load and an output attached after a load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.configureOutput(spec);
        // ```
        self.configure_output(spec);

        // What:     `self.source = Some(source);`. Store the decoder (moves it in, wrapped
        //           in `Some`).
        // Why:      Pump decodes from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.source = source;
        // ```
        self.source = Some(source);
        // What:     `self.spec = Some(spec);`. Cache the format.
        // Why:      Position math + future reconfigure (seek).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.spec = spec;
        // ```
        self.audio.set_spec(spec);
        // What:     `self.clock.restart(0);`. Count from an empty ring that starts at track
        //           frame 0; this also clears the throttle baseline and any end-of-track drain.
        // Why:      New track starts at 0, and its ring is new (`reconfigure` above dropped the old one).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.clock.restart(0);
        // ```
        self.clock.restart(0);
        // What:     `self.pending.clear(); self.pending_pos = 0;`. Drop leftover samples.
        // Why:      Avoid mixing tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending = []; this.pendingPos = 0;
        // ```
        self.audio.clear_pending();

        // What:     No wait here. Decoding starts at once with the fallback gain that
        //           `prepare_peak_for_path` set; the engine loop swaps in the exact gain
        //           when the measurement lands.
        // Why:      On a cache miss the new stream's ring buffer is empty, so waiting here
        //           for the measurement was an audible gap at every track change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // nothing to wait for: the fallback gain is already in place
        // ```
        return spec.duration_secs;
    }
}
