//! Controller methods that open a cached library and install its saved list.

/// What:
/// imports `super::*` so controller music folder start can reach the shared types and helpers it names.
use super::*;

/// Methods the controller gains for the music folder cache.
impl Controller {
    /// The app config folder and home folder for the cache,
    /// or test paths.
    pub(crate) fn cache_paths(&self) -> Option<(PathBuf, PathBuf)> {
        #[cfg(test)]
        {
            return self.music_folder_test_paths.clone();
        }
        #[cfg(not(test))]
        {
            let app: PathBuf = crate::identity::config_dir()?;
            let home: PathBuf = directories::BaseDirs::new()?.home_dir().to_path_buf();
            return Some((app, home));
        }
    }

    /// Start the worker for one folder and return its handle,
    /// never waiting.
    fn start_worker(
        &self,
        request: OpenRequest,
        wake: Thread,
    ) -> MusicFolderLibrary {
        #[cfg(test)]
        if let Some(hooks) = self.music_folder_test_hooks.as_ref() {
            return MusicFolderLibrary::open_with_hooks(request, wake, Arc::clone(hooks));
        }
        return MusicFolderLibrary::open(request, wake);
    }

    /// Stop the old worker bounded before the next one opens so its writer lock is free.
    /// Why:
    /// opening another library must use the same installation number and its own facts file.
    fn release_worker(
        &mut self,
    ) {
        self.music_folder_start.look = None;
        self.music_folder_start.known_level_paths.clear();
        if let Some(old) = self.music_folder_start.library.take() {
            drop(old);
        }
    }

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
        let Some(request) = self.open_request(&root) else {
            return false;
        };
        self.flush_listening_state_now();
        self.reset_listening_for_library();
        let place: SessionPlace = SessionPlace::load();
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
        self.release_worker();
        self.reset_music_folder_start(&root);
        let library = self.start_worker(request, thread::current());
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
        let Some(request) = self.open_request(root) else {
            return false;
        };
        self.flush_listening_state_now();
        self.reset_listening_for_library();
        let place: SessionPlace = SessionPlace::load();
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
        self.release_worker();
        self.reset_music_folder_start(root);
        let library = self.start_worker(request, thread::current());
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
        self.music_folder_start.known_level_paths.clear();
        self.scan_root_into_queue(root);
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
        return handled_events || handled_look || listening_due;
    }

    /// Route one worker message.
    fn handle_music_folder_event(
        &mut self,
        event: MusicFolderEvent,
    ) {
        match event {
            MusicFolderEvent::Opened(Ok(answer)) => self.on_music_folder_opened(answer),
            MusicFolderEvent::Opened(Err(error)) => {
                tracing::warn!(?error, "the music-folder cache could not open; opening as today");
                self.finish_pending_open_fallback();
            }
            MusicFolderEvent::Looked(Ok(integration)) => self.on_look_integrated(integration),
            MusicFolderEvent::LookApplied(report, levels) => {
                let _ = report;
                let root: Option<PathBuf> = self.music_folder_start.root.clone();
                if let Some(applied_root) = root {
                    self.remember_levels(&applied_root, &levels);
                }
            }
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
                levels,
            } => {
                self.note_flush_outcome(&result);
                let root: Option<PathBuf> = self.source_root.clone();
                if let Some(flush_root) = root {
                    self.remember_levels(&flush_root, &levels);
                }
            }
            MusicFolderEvent::ListeningWritten(result) => self.on_listening_written(result),
            MusicFolderEvent::CarriedOver {
                result,
                levels,
            } => {
                self.music_folder_start.carry_over_in_flight = false;
                let root: Option<PathBuf> = self.music_folder_start.root.clone();
                let mut worked: bool = true;
                if let Some(flush_result) = result.as_ref() {
                    self.note_flush_outcome(flush_result);
                    worked = flush_result.failure.is_none();
                }
                if let Some(carry_root) = root {
                    self.remember_levels(&carry_root, &levels);
                    if worked {
                        self.music_folder_start.carried_over.insert(carry_root);
                    }
                }
            }
            MusicFolderEvent::LaunchList(_) => {}
            MusicFolderEvent::Levels(_) => {}
            MusicFolderEvent::LastListening(_) => {}
            MusicFolderEvent::WriterNumber(_) => {}
        }
    }

    /// Install the saved list or fall back to the old open path.
    fn on_music_folder_opened(
        &mut self,
        answer: OpenAnswer,
    ) {
        self.music_folder_start.cache_folder = Some(answer.cache_folder.clone());
        let Some(pending) = self.music_folder_start.pending_open.take() else {
            return;
        };
        if answer.launch_list.is_empty() {
            self.music_folder_start.pending_open = Some(pending);
            self.finish_pending_open_fallback();
            return;
        }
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
                self.install_cached_restore(&pending.root, &answer, chosen_selected.clone(), chosen_position, volume, playback_mode);
                if chosen_selected.is_none() {
                    self.start_cached_restore_wait(&pending.root, None, chosen_position);
                }
            }
            PendingOpenKind::OpenRoot {
                select,
                play,
                place,
            } => {
                self.install_cached_open(&pending.root, &answer, select, play, &place);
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
