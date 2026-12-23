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
        if let Some(paths) = self.music_folder_test_paths.as_ref() {
            return Some(paths.clone());
        }
        let app: PathBuf = crate::identity::config_dir()?;
        #[cfg(test)]
        let home: PathBuf = crate::test_scratch::scratch_root();
        #[cfg(not(test))]
        let home: PathBuf = directories::BaseDirs::new()?.home_dir().to_path_buf();
        return Some((app, home));
    }

    /// Say whether an open folder lies at or below a hidden cache folder.
    pub(crate) fn cache_folder_exists(
        &self,
        root: &Path,
    ) -> bool {
        let Some((_, home)) = self.cache_paths() else {
            return false;
        };
        return match crate::music_folder_cache::cache_folder_for(root, &home) {
            Ok(cache) => cache.is_dir(),
            Err(_) => false,
        };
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
        if let Some(old) = self.music_folder_start.library.take() {
            let _detached = thread::spawn(move || drop(old));
        }
        self.music_folder_start.library = Some(library);
    }

    /// Start a cached restore if the folder has a hidden cache folder;
    /// otherwise answer false so the old restore path runs.
    pub(crate) fn start_restore_with_cache(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
        volume: f32,
        playback_mode: PlaybackMode,
    ) -> bool {
        if !self.cache_folder_exists(&root) {
            return false;
        }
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
        let (_tx, events) = mpsc::channel();
        self.restore_run = Some(crate::controller::controller_restore::RestoreRun {
            id,
            events,
            selected_plain: selected.clone(),
            position,
            early: false,
            loaded: false,
            selected_for_restore: None,
            keystore_answered: false,
            pending_first_album_listed: false,
        });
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

    /// Start a cached folder open if the folder has a hidden cache folder;
    /// otherwise answer false so the old open path runs.
    pub(crate) fn start_open_root_with_cache(
        &mut self,
        root: &Path,
        select: Option<PathBuf>,
        play: bool,
    ) -> bool {
        if !self.cache_folder_exists(root) {
            return false;
        }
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
        return handled_events || handled_look;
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
            MusicFolderEvent::LookApplied(_report, _levels) => {}
            MusicFolderEvent::Looked(Err(error)) => {
                tracing::warn!(?error, "the music-folder look could not be integrated");
            }
            MusicFolderEvent::Measured(_) => {}
            MusicFolderEvent::TookOver {
                error,
                ..
            } => {
                if let Some(error) = error {
                    tracing::warn!(?error, "taking over another device's facts failed");
                }
            }
            MusicFolderEvent::Flushed {
                result,
                levels,
            } => {
                self.log_flush_failure(&result);
                let root: Option<PathBuf> = self.source_root.clone();
                if let Some(root) = root {
                    self.remember_levels(&root, &levels);
                }
            }
            MusicFolderEvent::ListeningWritten(_) => {}
            MusicFolderEvent::CarriedOver {
                ..
            } => {}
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
                self.install_cached_restore(&pending.root, &answer, selected, position, volume, playback_mode);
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
