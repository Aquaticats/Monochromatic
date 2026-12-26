//! Controller methods that open a cached library and install its saved list.

/// What:
/// imports `super::*` so controller music folder start can reach the shared types and helpers it names.
use super::*;

/// Methods the controller gains for the music folder cache.
impl Controller {
    /// What:
    /// `pub(crate) fn leave_the_folder(&mut self)` gives the open folder what is its own,
    /// its last place and the levels measured last,
    /// and lets go of it:
    /// nothing stores a place for it afterwards.
    /// Why:
    /// every way to another folder calls it before anything names that folder.
    /// A place stored later would be written over the session of the next folder.
    /// A second call finds no folder and stores nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function leaveTheFolder() { flushListeningStateNow(); flushBeforeSwitch(); resetListening(); sourceRoot = null; }
    /// ```
    pub(crate) fn leave_the_folder(&mut self) {
        self.flush_listening_state_now();
        self.flush_before_switch();
        self.reset_listening_for_library();
        // `None` here means: no folder is open until the next one is named.
        self.source_root = None;
    }

    /// Start the restore worker;
    /// its empty answer without a list leads to the plain opening.
    pub(crate) fn start_restore_with_cache(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
        playback_mode: PlaybackMode,
    ) -> bool {
        let Some(mut request) = self.open_request(&root) else {
            return false;
        };
        self.leave_the_folder();
        let place: SessionPlace = SessionPlace::load();
        request.saved_folder = place.source_root.clone();
        self.restore_run = None;
        self.restore_notice_wait = None;
        self.restore_generation = self.restore_generation.wrapping_add(1);
        let id: u64 = self.restore_generation;
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FolderOpened));
        self.source_root = Some(root.clone());
        self.forget_a_left_drive_if_elsewhere();
        {
            let mut reported = crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.reported_unplayable,
            );
            reported.clear();
        }
        self.queue.set_display_root(Some(root.clone()));
        self.queue.set_playback_mode(playback_mode);
        self.rewatch_source_root();
        let _ = id;
        let previous = self.release_worker();
        self.reset_music_folder_start(Some(root.as_path()));
        // A folder that refused its last write keeps everything in the private cache, which starts awake.
        self.wake_or_sleep_for(&root);
        let library = self.start_worker(request, thread::current(), previous);
        self.music_folder_start.library = Some(library);
        self.music_folder_start.pending_open = Some(PendingOpen {
            root,
            kind: PendingOpenKind::Restore {
                selected,
                position,
                playback_mode,
                place,
            },
        });
        return true;
    }

    /// Start the folder-open worker;
    /// its empty answer without a list leads to the plain opening.
    pub(crate) fn start_open_root_with_cache(
        &mut self,
        root: &Path,
        select: Option<PathBuf>,
        play: bool,
    ) -> bool {
        let Some(mut request) = self.open_request(root) else {
            return false;
        };
        self.leave_the_folder();
        let place: SessionPlace = SessionPlace::load();
        request.saved_folder = place.source_root.clone();
        self.restore_run = None;
        self.restore_notice_wait = None;
        self.restore_generation = self.restore_generation.wrapping_add(1);
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FolderOpened));
        self.source_root = Some(root.to_path_buf());
        self.forget_a_left_drive_if_elsewhere();
        {
            let mut reported = crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.reported_unplayable,
            );
            reported.clear();
        }
        self.queue.set_display_root(Some(root.to_path_buf()));
        self.rewatch_source_root();
        let previous = self.release_worker();
        self.reset_music_folder_start(Some(root));
        self.wake_or_sleep_for(root);
        let library = self.start_worker(request, thread::current(), previous);
        self.music_folder_start.library = Some(library);
        self.music_folder_start.pending_open = Some(PendingOpen {
            root: root.to_path_buf(),
            kind: PendingOpenKind::OpenRoot {
                select,
                play,
                place,
                load_at_once: false,
            },
        });
        return true;
    }

    /// Apply every message waiting from the worker and the look thread.
    pub(crate) fn poll_music_folder_events(&mut self) -> bool {
        let mut events: Vec<MusicFolderEvent> = Vec::new();
        if let Some(library) = self.music_folder_start.library.as_ref() {
            events.extend(library.take_events());
        }
        let handled_events: bool = !events.is_empty();
        for event in events {
            self.handle_music_folder_event(event);
        }
        let listening_due: bool = self.poll_listening_state_write();
        let mut look_events: Vec<LookEvent> = Vec::new();
        if let Some(look) = self.music_folder_start.look.as_ref() {
            loop {
                match look.events.try_recv() {
                    Ok(event) => look_events.push(event),
                    Err(_) => break,
                }
            }
        }
        let handled_look: bool = !look_events.is_empty();
        for event in look_events {
            self.handle_look_event(event);
        }
        self.poll_music_folder_work();
        let handled_listing: bool = self.poll_private_listing();
        let handled_answers: bool = self.poll_folder_answers();
        let handled_names: bool = self.poll_sealed_names();
        let handled_opened: bool = self.poll_opened_songs_refresh();
        return handled_events
            || handled_look
            || listening_due
            || handled_listing
            || handled_answers
            || handled_names
            || handled_opened;
    }

    /// Route one worker message.
    pub(crate) fn handle_music_folder_event(
        &mut self,
        event: MusicFolderEvent,
    ) {
        match event {
            // What:     Both answers go one way. A folder without a cache answers twice: first with an empty
            //           list, which starts the walk, then again when the cache is ready, when nothing is pending.
            // Why:      The walk does not wait for the mark to be written and the cache looked through.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "noCacheFolder": case "opened": this.onMusicFolderOpened(answer);
            // ```
            MusicFolderEvent::NoCacheFolder(answer) | MusicFolderEvent::Opened(Ok(answer)) => {
                self.on_music_folder_opened(answer);
            }
            MusicFolderEvent::Opened(Err(error)) => {
                tracing::warn!(
                    ?error,
                    "the music-folder cache could not open; opening as today"
                );
                // What:     Let go of the worker that ended with this error.
                // Why:      Measuring waits for the first answer about a write while a worker is there.
                //           This one never gives it, so the tracks would stay without a level for ever.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.musicFolderStart.library = undefined;
                // ```
                self.music_folder_start.library = None;
                // What:     `is_some()` says whether the opening still waits for this answer.
                // Why:      A folder whose walk already began on `NoCacheFolder` is not opened a second time.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.pendingOpen) this.finishPendingOpenFallback(); else this.goOnWithoutTheCache();
                // ```
                if self.music_folder_start.pending_open.is_some() {
                    self.finish_pending_open_fallback();
                } else {
                    self.go_on_without_the_cache();
                }
            }
            MusicFolderEvent::Looked(Ok(integration)) => self.on_look_integrated(integration),
            MusicFolderEvent::LookApplied(_report, changes) => self.apply_fact_changes(changes),
            MusicFolderEvent::Looked(Err(error)) => {
                tracing::warn!(?error, "the music-folder look could not be integrated");
            }
            MusicFolderEvent::Measured(_) => {}
            MusicFolderEvent::TookOver {
                error,
                ..
            } => {
                if let Some(takeover_error) = error {
                    tracing::warn!(?takeover_error, "taking over another device's facts failed");
                }
            }
            MusicFolderEvent::Flushed {
                result,
                changes,
            } => {
                // The rows go in first, so that a sweep the outcome starts already sees them.
                self.apply_fact_changes(changes);
                self.note_flush_outcome(&result);
            }
            MusicFolderEvent::ListeningWritten(result) => self.on_listening_written(result),
            MusicFolderEvent::LaunchList(_) => {}
            MusicFolderEvent::Levels(_) => {}
            MusicFolderEvent::LastListening(_) => {}
            MusicFolderEvent::WriterNumber(_) => {}
        }
    }

    /// Install the saved list or fall back to the old open path.
    fn on_music_folder_opened(
        &mut self,
        mut answer: OpenAnswer,
    ) {
        self.music_folder_start.cache_folder = Some(answer.cache_folder.clone());
        let Some(pending) = self.music_folder_start.pending_open.take() else {
            return;
        };
        if answer.library.list.tracks.is_empty() {
            // A track the session knows by its hash alone is found only by hashing the walked names,
            // which the first opening does, whether the cache sleeps or not.
            if self.peaks.is_asleep() || pending.kind.knows_its_track_by_hash_alone() {
                self.begin_first_opening(pending, &answer);
            } else {
                // A folder known to refuse writes opens as before: the saved track shows from the keystore
                // while the folder is walked.
                self.music_folder_start.pending_open = Some(pending);
                self.finish_pending_open_fallback();
            }
            return;
        }
        // `std::mem::take` moves the prepared library out and leaves an empty one in the answer.
        let list = self.install_library(std::mem::take(&mut answer.library));
        let music_state = answer.last_listening_state.clone();
        if let Some(state) = music_state.as_ref() {
            self.listening_last_sent =
                Some((state.path.clone(), state.position_secs.floor().to_bits()));
            self.listening_last_sent_at_nanos = u64::try_from(state.written_at_nanos).ok();
        }
        match pending.kind {
            PendingOpenKind::Restore {
                selected,
                position,
                playback_mode,
                place,
            } => {
                self.restore_run = None;
                // While the private cache sleeps the folder holds its own levels,
                // so an old sealed name asks the keychain for nothing and the folder's place wins.
                let mut place_for_restore = place;
                if self.peaks.is_asleep() {
                    place_for_restore.holds_sealed_track = false;
                }
                // A place the session knows only by hash, newer than the folder's, is chosen from the list.
                if let Some(last_position) =
                    self.await_the_last_place(&pending.root, &answer, &place_for_restore, false)
                {
                    self.install_cached_restore(
                        &pending.root,
                        list,
                        None,
                        last_position,
                        playback_mode,
                    );
                    self.choose_the_place_that_awaited_the_walk(&pending.root, false);
                } else {
                    let (chosen_selected, chosen_position): (Option<PathBuf>, f64) = self
                        .choose_restored_place(
                            &pending.root,
                            &answer,
                            selected,
                            position,
                            &place_for_restore,
                        );
                    self.install_cached_restore(
                        &pending.root,
                        list,
                        chosen_selected.clone(),
                        chosen_position,
                        playback_mode,
                    );
                    // A sealed name that counts was written while the folder could not be.
                    if chosen_selected.is_none() && place_for_restore.holds_sealed_track {
                        self.restore_a_sealed_place(&pending.root, chosen_position);
                    }
                }
            }
            PendingOpenKind::OpenRoot {
                select,
                play,
                place,
                load_at_once,
            } => {
                self.install_cached_open(
                    &pending.root,
                    &answer,
                    list,
                    select,
                    play,
                    &place,
                    load_at_once,
                );
            }
        }
        self.begin_look(&pending.root);
    }

    /// Fall back to the old restore or open path.
    fn finish_pending_open_fallback(&mut self) {
        let Some(pending) = self.music_folder_start.pending_open.take() else {
            return;
        };
        match pending.kind {
            PendingOpenKind::Restore {
                selected,
                position,
                playback_mode,
                ..
            } => self.begin_restore_now(pending.root, selected, position, playback_mode),
            PendingOpenKind::OpenRoot {
                select,
                play,
                load_at_once,
                ..
            } => {
                if load_at_once {
                    self.open_root_plain_with_the_named_song_at_once(pending.root, select, play);
                } else {
                    self.open_root_plain(pending.root, select, play);
                }
            }
        }
    }

    /// What:
    ///     `fn go_on_without_the_cache(&mut self)` is for a cache that failed to open after the walk began.
    ///     `&mut self` is a loan of the controller that may change it.
    /// Why:
    ///     Without the folder's cache the levels go to this computer's private one,
    ///     as when the cache fails
    ///     before the walk,
    ///     and a place sent to the worker that gave up is kept in the session instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function goOnWithoutTheCache() { this.wakePrivateCache(); this.listeningLastSent = undefined; this.flushListeningStateNow(); }
    /// ```
    fn go_on_without_the_cache(&mut self) {
        self.wake_private_cache();
        // `None` forgets what was sent, so the same place is sent again and is not taken for a repeat.
        self.listening_last_sent = None;
        self.flush_listening_state_now();
    }
}

/// Worker start and path helpers moved to a sibling to keep this file under the limit.
#[path = "controller_music_folder_start_worker.rs"]
mod worker;

/// The tests of a folder with no cache yet,
/// and of the steps a kept list takes.
#[cfg(test)]
#[path = "controller_new_folder_tests.rs"]
mod new_folder_tests;
