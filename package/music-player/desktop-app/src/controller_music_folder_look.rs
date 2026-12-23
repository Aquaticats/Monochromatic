//! The one folder look on its own thread and the controller methods that apply it.

/// What:
/// imports `super::*` so controller music folder look can reach the shared types and helpers it names.
use super::*;

/// Listener of one look that reports folder listings and locks to the private cache.
struct LookListener {
    /// Private cache handle.
    cache: crate::peakcache::CacheHandle,
    /// Opened folder.
    root: PathBuf,
    /// Observed files collected from the same folder listing.
    observed: Vec<ObservedFile>,
    /// Whether any folder with audio was listed.
    first_album_listed: bool,
}

/// What:
/// the methods of `LookListener` used while controller music folder look runs.
impl crate::scan_stream::BatchListener for LookListener {
    /// Ignore printed batches;
    /// the look reports the finished list once.
    fn on_batch(&mut self, _batch: &[PathBuf]) {}

    /// Report the first album listing to the keystore notice timing.
    fn on_first_album_listed(&mut self) {
        self.first_album_listed = true;
    }

    /// Report one finished folder's rows and collect its observed files.
    fn on_folder_complete(
        &mut self,
        folder: &Path,
        entries: &[crate::scan_stream::FolderEntry],
    ) {
        let chunks = crate::peakcache::pages::page_listing_chunks_for_folder(
            &self.root, folder, entries,
        );
        if !chunks.is_empty() {
            self.cache.add_page_listing(chunks);
        }
        for entry in entries {
            if let Some(path) = path_below_root(&self.root, &entry.path) {
                self.observed.push(ObservedFile {
                    path,
                    size: entry.size,
                    time_nanos: entry.mtime_ns,
                });
            }
        }
    }

    /// Try one finished folder's private-cache time locks.
    fn on_folder_subtree_complete(
        &mut self,
        folder: &Path,
        _entries: &[crate::scan_stream::FolderEntry],
    ) {
        let parts = crate::peakcache::pages::relative_folder_parts(&self.root, folder);
        self.cache.try_folder_locks(parts);
    }
}


/// Methods the controller gains for the look and integration.
impl Controller {
    /// Start the one look at the folder on its own thread.
    pub(crate) fn begin_look(
        &mut self,
        root: &Path,
    ) {
        self.music_folder_start.look_id = self.music_folder_start.look_id.wrapping_add(1);
        let id: u64 = self.music_folder_start.look_id;
        let (tx, rx) = mpsc::channel::<LookEvent>();
        let root_path: PathBuf = root.to_path_buf();
        let cache = self.peaks.clone();
        let wake: Thread = thread::current();
        #[cfg(test)]
        let gate = self.music_folder_start.look_gate.clone();
        let look_root: PathBuf = root_path.clone();
        let _ = thread::spawn(move || {
            #[cfg(test)]
            if let Some(gate) = gate {
                gate();
            }
            cache.begin_listing();
            let mut listener = LookListener {
                cache: cache.clone(),
                root: look_root.clone(),
                observed: Vec::new(),
                first_album_listed: false,
            };
            let tracks: Vec<PathBuf> = crate::scan_stream::scan_streaming(
                &look_root,
                usize::MAX,
                &mut listener,
            );
            cache.finish_listing();
            cache.relock_unit(&tracks);
            let event = LookEvent::Done {
                id,
                root: look_root,
                tracks,
                observed: listener.observed,
                first_album_listed: listener.first_album_listed,
            };
            if tx.send(event).is_ok() {
                wake.unpark();
            }
        });
        self.music_folder_start.look = Some(LookRun {
            id,
            events: rx,
        });
    }

    /// Apply one finished look:
    /// edit the list in place and send the look to the worker.
    pub(crate) fn handle_look_event(
        &mut self,
        event: LookEvent,
    ) {
        let LookEvent::Done {
            id,
            root,
            tracks,
            observed,
            first_album_listed,
        } = event;
        let matches: bool = match self.music_folder_start.look.as_ref() {
            Some(look) => look.id == id,
            None => false,
        };
        if !matches {
            return;
        }
        self.music_folder_start.look = None;
        if first_album_listed {
            self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FirstAlbumListed));
        }
        self.apply_look_tracks(&root, tracks);
        let look = FolderLook {
            opened_folder: Vec::new(),
            files: observed,
            ended_without_error: true,
        };
        if let Some(library) = self.music_folder_start.library.as_ref()
            && let Err(error) = library.look(look, current_day())
        {
            tracing::warn!(?error, "could not send the folder look to the music-folder worker");
        }
    }

    /// Edit the shown list in place without a loading text or losing the selected track.
    pub(crate) fn apply_look_tracks(
        &mut self,
        root: &Path,
        fresh: Vec<PathBuf>,
    ) {
        let old: Vec<PathBuf> = self.queue.tracks().to_vec();
        let old_set: HashSet<&PathBuf> = old.iter().collect();
        let fresh_set: HashSet<&PathBuf> = fresh.iter().collect();
        let mut removed_paths: Vec<PathBuf> = Vec::new();
        for path in &old {
            if !fresh_set.contains(path) {
                removed_paths.push(path.clone());
            }
        }
        let mut added: Vec<PathBuf> = Vec::new();
        for path in &fresh {
            if !old_set.contains(path) {
                added.push(path.clone());
            }
        }
        let mut removed: Vec<std::ops::Range<usize>> = Vec::new();
        let mut run_start: Option<usize> = None;
        for (index, path) in old.iter().enumerate() {
            let gone: bool = !fresh_set.contains(path);
            match (gone, run_start) {
                (true, None) => run_start = Some(index),
                (false, Some(start)) => {
                    removed.push(start..index);
                    run_start = None;
                }
                _ => {}
            }
        }
        if let Some(start) = run_start {
            removed.push(start..old.len());
        }
        let plan = crate::change_plan::Plan {
            removed,
            added,
            touched: Vec::new(),
        };
        if plan.changes_the_list() {
            let selected_path: Option<PathBuf> = self.queue.current_path().cloned();
            let old_tracks = self.queue.tracks_for_edit();
            let edited = crate::change_plan::apply_plan(old_tracks, root, &plan);
            self.queue.install_edited_tracks(edited);
            self.settle_selection(root, selected_path);
        }
        if !removed_paths.is_empty() {
            self.peaks.remove_listings(&removed_paths);
        }
    }

    /// Apply the worker's look,
    /// takeover and flush answer on the controller.
    pub(crate) fn on_look_integrated(
        &mut self,
        integration: LookIntegration,
    ) {
        let Some(root) = self.source_root.clone() else {
            return;
        };
        let mut forget: Vec<PathBuf> = Vec::new();
        for path in integration
            .look
            .changed
            .iter()
            .chain(integration.look.gone.iter())
            .chain(integration.look.dropped.iter())
        {
            forget.push(path_from_below_root(&root, path));
        }
        self.peaks.forget_gains(&forget);
        self.remember_levels(&root, &integration.levels);
        if let Some(flush) = integration.flush.as_ref() {
            self.log_flush_failure(flush);
        }
        self.music_folder_start.integrated_looks = self.music_folder_start.integrated_looks.wrapping_add(1);
    }

    /// Put the cache levels into the gain table before a track can start.
    pub(crate) fn remember_levels(
        &mut self,
        root: &Path,
        levels: &[(Vec<u8>, Level)],
    ) {
        let gains = absolute_gains(root, levels);
        self.peaks.record_gains(&gains);
    }

    /// Log a failed flush with its situation and keep the notice for the next task.
    pub(crate) fn log_flush_failure(
        &mut self,
        result: &crate::music_folder_library_service::FlushResult,
    ) {
        let Some(failure) = result.failure.as_ref() else {
            return;
        };
        tracing::warn!(
            situation = ?failure.situation,
            kept = result.kept.len(),
            "music-folder facts flush failed; the records stay in memory"
        );
        self.music_folder_start.last_flush_failure = Some(failure.clone());
    }
}
