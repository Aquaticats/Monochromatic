//! Controller methods that open a cached library and install its saved list.

/// What:
/// imports `super::*` so controller music folder start can reach the shared types and helpers it names.
use super::*;

/// Methods the controller gains for the music folder cache.
impl Controller {
    /// The app config folder and home folder for the cache,
    /// or test paths.
    fn cache_paths(&self) -> Option<(PathBuf, PathBuf)> {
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

    /// Build the OpenRequest for one folder.
    fn open_request(
        &self,
        root: &Path,
    ) -> Option<OpenRequest> {
        let (app_folder, home_folder) = self.cache_paths()?;
        return Some(OpenRequest {
            opened_folder: root.to_path_buf(),
            app_folder,
            home_folder,
            identity: crate::peakcache::cache_identity(),
        });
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

    /// Replace any old worker without making the controller wait for it.
    fn replace_worker(
        &mut self,
        library: MusicFolderLibrary,
    ) {
        self.music_folder_start.look = None;
        self.music_folder_start.known_level_paths.clear();
        if let Some(old) = self.music_folder_start.library.take() {
            let _detached = thread::spawn(move || drop(old));
        }
        self.music_folder_start.library = Some(library);
    }

    /// Send every held fact change of the open library before another opens.
    pub(crate) fn flush_before_switch(&mut self) {
        self.music_folder_start.record_measured();
        if let Some(library) = self.music_folder_start.library.as_ref() {
            let _ = library.flush_facts();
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
        self.reset_music_folder_start(&root);
        let library = self.start_worker(request, thread::current());
        self.replace_worker(library);
        self.music_folder_start.pending_open = Some(PendingOpen {
            root,
            kind: PendingOpenKind::Restore {
                selected,
                position,
                volume,
                playback_mode,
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
        self.reset_music_folder_start(root);
        let library = self.start_worker(request, thread::current());
        self.replace_worker(library);
        self.music_folder_start.pending_open = Some(PendingOpen {
            root: root.to_path_buf(),
            kind: PendingOpenKind::OpenRoot {
                select,
                play,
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
        return handled_events || handled_look;
    }

    /// Forget the previous library's look and carry-over state for one opened folder.
    fn reset_music_folder_start(
        &mut self,
        root: &Path,
    ) {
        self.music_folder_start.root = Some(root.to_path_buf());
        self.music_folder_start.last_observed.clear();
        self.music_folder_start.carried_over.clear();
        self.music_folder_start.carry_over_in_flight = false;
        self.music_folder_start.look_retry = None;
        self.music_folder_start.look_retries = 0;
        self.music_folder_start.flush_wanted = false;
        self.music_folder_start.cache_folder = None;
    }

    /// Work the controller does on its own thread between worker messages.
    fn poll_music_folder_work(&mut self) {
        self.music_folder_start.record_measured();
        if self.music_folder_start.flush_wanted {
            self.music_folder_start.flush_wanted = false;
            if let Some(library) = self.music_folder_start.library.as_ref()
                && let Err(error) = library.flush_facts()
            {
                tracing::warn!(?error, "could not ask the music-folder worker to write the facts");
            }
        }
        // What:     Retry a dropped look once no newer change arrived.
        // Why:      changes reported during the look bumped the generation;
        //           a settled generation lets the look's result be taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lookRetry && lookRetry.generation === rescanGeneration && lookRetries < MAX) { beginLook(root); lookRetries++; }
        // ```
        if let Some((root, generation)) = self.music_folder_start.look_retry.clone()
            && self.music_folder_start.look.is_none()
            && generation == self.music_folder_start.rescan_generation
        {
            self.music_folder_start.look_retry = None;
            self.music_folder_start.look_retries = self.music_folder_start.look_retries.wrapping_add(1);
            self.begin_look(&root);
        }
        self.maybe_carry_over();
    }

    /// Ask the worker to take the private cache's levels over for the observed files.
    fn maybe_carry_over(&mut self) {
        let Some(root) = self.music_folder_start.root.clone() else {
            return;
        };
        if self.music_folder_start.carry_over_in_flight
            || self.music_folder_start.carried_over.contains(&root)
            || self.music_folder_start.last_flush_failure.is_some()
            || self.music_folder_start.last_observed.is_empty()
            || !self.peaks.is_unlocked()
        {
            return;
        }
        let Some(library) = self.music_folder_start.library.as_ref() else {
            return;
        };
        let files: Vec<ObservedFile> = self.music_folder_start.last_observed.clone();
        self.music_folder_start.carry_over_in_flight = true;
        if let Err(error) = library.carry_over_from_private(files, self.peaks.clone()) {
            self.music_folder_start.carry_over_in_flight = false;
            tracing::warn!(?error, "could not ask the music-folder worker to carry private levels over");
        }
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
            MusicFolderEvent::ListeningWritten(_) => {}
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
        match pending.kind {
            PendingOpenKind::Restore {
                selected,
                position,
                volume,
                playback_mode,
            } => {
                self.restore_run = None;
                self.install_cached_restore(&pending.root, &answer, selected.clone(), position, volume, playback_mode);
                if selected.is_none() {
                    self.start_cached_restore_wait(&pending.root, None, position);
                }
            }
            PendingOpenKind::OpenRoot {
                select,
                play,
            } => {
                self.install_cached_open(&pending.root, &answer, select, play);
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
            } => self.begin_restore_now(pending.root, selected, position, volume, playback_mode),
            PendingOpenKind::OpenRoot {
                select,
                play,
            } => self.open_root_plain(pending.root, select, play),
        }
    }
}
