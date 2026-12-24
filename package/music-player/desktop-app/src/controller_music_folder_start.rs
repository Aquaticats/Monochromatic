//! Controller methods that open a cached library and install its saved list.

/// What:
/// imports `super::*` so controller music folder start can reach the shared types and helpers it names.
use super::*;

/// Methods the controller gains for the music folder cache.
impl Controller {
    /// Start the restore worker;
    /// its empty answer without a list leads to the plain opening.
    pub(crate) fn start_restore_with_cache(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
        volume: f32,
        playback_mode: PlaybackMode,
    ) -> bool {
        let Some(mut request) = self.open_request(&root) else {
            return false;
        };
        self.flush_listening_state_now();
        self.reset_listening_for_library();
        let place: SessionPlace = SessionPlace::load();
        request.saved_folder = place.source_root.clone();
        self.volume = volume;
        self.restore_run = None;
        self.restore_notice_wait = None;
        self.restore_generation = self.restore_generation.wrapping_add(1);
        let id: u64 = self.restore_generation;
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FolderOpened));
        self.source_root = Some(root.clone());
        {
            let mut reported =
                crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable);
            reported.clear();
        }
        self.queue.set_display_root(Some(root.clone()));
        self.queue.set_playback_mode(playback_mode);
        self.rewatch_source_root();
        let _ = id;
        let previous = self.release_worker();
        self.reset_music_folder_start(&root);
        // Until the folder turns out not to hold its levels, the private cache has nothing to do.
        self.peaks.sleep();
        let library = self.start_worker(request, thread::current(), previous);
        self.music_folder_start.library = Some(library);
        self.music_folder_start.pending_open = Some(PendingOpen {
            root,
            kind: PendingOpenKind::Restore {
                selected,
                position,
                volume,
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
        self.flush_listening_state_now();
        self.reset_listening_for_library();
        let place: SessionPlace = SessionPlace::load();
        request.saved_folder = place.source_root.clone();
        self.restore_run = None;
        self.restore_generation = self.restore_generation.wrapping_add(1);
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FolderOpened));
        self.source_root = Some(root.to_path_buf());
        {
            let mut reported =
                crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable);
            reported.clear();
        }
        self.queue.set_display_root(Some(root.to_path_buf()));
        self.rewatch_source_root();
        self.flush_before_switch();
        let previous = self.release_worker();
        self.reset_music_folder_start(root);
        // Until the folder turns out not to hold its levels, the private cache has nothing to do.
        self.peaks.sleep();
        let library = self.start_worker(request, thread::current(), previous);
        self.music_folder_start.library = Some(library);
        self.music_folder_start.pending_open = Some(PendingOpen {
            root: root.to_path_buf(),
            kind: PendingOpenKind::OpenRoot {
                select,
                play,
                place,
            },
        });
        return true;
    }

    /// The plain folder open path,
    /// unchanged for a library without a device cache file.
    pub(crate) fn open_root_plain(
        &mut self,
        root: PathBuf,
        select: Option<PathBuf>,
        play: bool,
    ) {
        // No library in the folder can hold the levels, so the private cache does.
        self.peaks.wake_up();
        self.replace_known_facts(std::collections::HashMap::new());
        self.begin_opening_without_the_cache(&root);
        // The walk runs on a thread of its own; `install_plain_open` takes its answer.
        self.ask_plain_open(root, Some((select, play)));
    }

    /// Install the list a plain open's walk found.
    /// `look` is what the walk saw of a folder,
    /// for the library facts;
    /// `then` is the track to select and whether to play,
    /// or `None` when only the list is wanted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installPlainOpen(tracks: string[], look?: [ObservedFile[], boolean], then?: [string | undefined, boolean]): void
    /// ```
    pub(crate) fn install_plain_open(
        &mut self,
        tracks: Vec<PathBuf>,
        look: Option<(Vec<ObservedFile>, bool)>,
        then: Option<(Option<PathBuf>, bool)>,
    ) {
        let Some(root) = self.source_root.clone() else {
            return;
        };
        if let Some((observed, ended_without_error)) = look {
            self.submit_plain_look(&root, observed, ended_without_error);
        }
        // Names and pages are relative to the new folder from the moment its list is installed.
        self.queue.set_display_root(Some(root.clone()));
        // `take` empties the `Option` and hands out what was in it.
        if let Some(restore) = self.music_folder_start.first_restore.take() {
            self.install_cached_restore(
                &root,
                tracks,
                restore.selected,
                restore.position,
                restore.volume,
                restore.playback_mode,
            );
            if restore.sealed {
                self.restore_a_sealed_place(&root, restore.position);
            }
            self.start_queue_measurement();
            return;
        }
        self.queue.set_tracks(tracks);
        let Some((select, play)) = then else {
            return;
        };
        self.emit(Update::Library(self.queue.tracks().to_vec()));
        self.emit(Update::Queue(self.queue.display_paths()));
        self.emit_source_root();
        match select {
            Some(sel) => match self.queue.position_of_path(&sel) {
                Some(idx) => {
                    self.queue.play_index(idx);
                    let ok = self.load_current();
                    self.set_playing(play && ok);
                }
                None => {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            },
            None => {
                if play && self.queue.current_path().is_some() {
                    let ok = self.load_current();
                    self.set_playing(ok);
                } else {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            }
        }
        self.start_queue_measurement();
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
        return handled_events || handled_look || listening_due || handled_listing || handled_answers || handled_names;
    }

    /// Route one worker message.
    pub(crate) fn handle_music_folder_event(
        &mut self,
        event: MusicFolderEvent,
    ) {
        match event {
            MusicFolderEvent::Opened(Ok(answer)) => self.on_music_folder_opened(answer),
            MusicFolderEvent::Opened(Err(error)) => {
                tracing::warn!(?error, "the music-folder cache could not open; opening as today");
                // What:     Let go of the worker that ended with this error.
                // Why:      Measuring waits for the first answer about a write while a worker is there.
                //           This one never gives it, so the tracks would stay without a level for ever.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.musicFolderStart.library = undefined;
                // ```
                self.music_folder_start.library = None;
                self.finish_pending_open_fallback();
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
        if answer.library.paths.is_empty() {
            self.begin_first_opening(pending, &answer);
            return;
        }
        // `std::mem::take` moves the prepared library out and leaves an empty one in the answer.
        let paths: Vec<PathBuf> = self.install_library(std::mem::take(&mut answer.library));
        let music_state = answer.last_listening_state.clone();
        if let Some(state) = music_state.as_ref() {
            self.listening_last_sent = Some((state.path.clone(), state.position_secs.floor().to_bits()));
            self.listening_last_sent_at_nanos = u64::try_from(state.written_at_nanos).ok();
        }
        match pending.kind {
            PendingOpenKind::Restore {
                selected,
                position,
                volume,
                playback_mode,
                place,
            } => {
                self.restore_run = None;
                let (chosen_selected, chosen_position): (Option<PathBuf>, f64) =
                    self.choose_restored_place(&pending.root, &answer, selected, position, &place);
                self.install_cached_restore(&pending.root, paths, chosen_selected.clone(), chosen_position, volume, playback_mode);
                // A sealed name that counts was written while the folder could not be.
                if chosen_selected.is_none() && place.holds_sealed_track {
                    self.restore_a_sealed_place(&pending.root, chosen_position);
                }
            }
            PendingOpenKind::OpenRoot {
                select,
                play,
                place,
            } => {
                self.install_cached_open(&pending.root, &answer, paths, select, play, &place);
            }
        }
        self.begin_look(&pending.root);
    }

    /// What:
    ///     `begin_first_opening` walks a folder whose list is not known yet and shows its rows while they are found.
    ///     `match` picks the arm of the shape `pending.kind` has,
    ///     as a `switch` on a tagged union does.
    /// Why:
    ///     The walk of a large library takes a long time,
    ///     and nothing of the private cache is needed for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginFirstOpening(pending: PendingOpen, answer: OpenAnswer): void
    /// ```
    fn begin_first_opening(
        &mut self,
        pending: PendingOpen,
        answer: &OpenAnswer,
    ) {
        let root: PathBuf = pending.root;
        self.replace_known_facts(std::collections::HashMap::new());
        self.begin_opening_without_the_cache(&root);
        let then: (Option<PathBuf>, bool) = match pending.kind {
            PendingOpenKind::Restore {
                selected,
                position,
                volume,
                playback_mode,
                place,
            } => {
                let (chosen, chosen_position) =
                    self.choose_restored_place(&root, answer, selected, position, &place);
                self.queue.set_display_root(Some(root.clone()));
                self.queue.set_playback_mode(playback_mode);
                let sealed: bool = chosen.is_none() && place.holds_sealed_track;
                // `Some(...)` is the present form of `Option`: a restore is waiting.
                self.music_folder_start.first_restore = Some(FirstRestore {
                    selected: chosen,
                    position: chosen_position,
                    volume,
                    playback_mode,
                    sealed,
                });
                (None, false)
            }
            PendingOpenKind::OpenRoot {
                select,
                play,
                ..
            } => (select, play),
        };
        self.ask_plain_open(root, Some(then));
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
                volume,
                playback_mode,
                ..
            } => self.begin_restore_now(pending.root, selected, position, volume, playback_mode),
            PendingOpenKind::OpenRoot {
                select,
                play,
                ..
            } => self.open_root_plain(pending.root, select, play),
        }
    }
}

/// Worker start and path helpers moved to a sibling to keep this file under the limit.
#[path = "controller_music_folder_start_worker.rs"]
mod worker;
