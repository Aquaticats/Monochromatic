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
    /// Whether every folder below the opened one was listed without an error.
    ended_without_error: bool,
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

    /// Record that a folder below the opened one could not be listed.
    fn on_folder_unreadable(
        &mut self,
        _folder: &Path,
    ) {
        self.ended_without_error = false;
    }
}


/// Methods the controller gains for the look and integration.
impl Controller {
    /// Hand the walk a plain opening made to the worker as the lookup for the music folder.
    pub(crate) fn submit_plain_look(
        &mut self,
        root: &Path,
        observed: Vec<ObservedFile>,
        ended_without_error: bool,
    ) {
        let _ = root;
        let look = FolderLook {
            opened_folder: Vec::new(),
            files: observed,
            ended_without_error,
        };
        if let Some(library) = self.music_folder_start.library.as_ref()
            && let Err(error) = library.look(look, current_day())
        {
            tracing::warn!(?error, "could not send the plain walk's look to the music-folder worker");
        }
    }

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
            if let Some(look_gate) = gate {
                look_gate();
            }
            cache.begin_listing();
            let mut listener = LookListener {
                cache: cache.clone(),
                root: look_root.clone(),
                observed: Vec::new(),
                first_album_listed: false,
                ended_without_error: true,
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
                ended_without_error: listener.ended_without_error,
            };
            if tx.send(event).is_ok() {
                wake.unpark();
            }
        });
        self.music_folder_start.look = Some(LookRun {
            id,
            generation: self.music_folder_start.rescan_generation,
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
            ended_without_error,
        } = event;
        let matched: bool = match self.music_folder_start.look.as_ref() {
            Some(look) => look.id == id,
            None => false,
        };
        if !matched {
            return;
        }
        let stale_generation: bool = match self.music_folder_start.look.as_ref() {
            Some(look) => look.generation != self.music_folder_start.rescan_generation,
            None => true,
        };
        self.music_folder_start.look = None;
        if stale_generation {
            // What:     Start the look again once the generation settles, a bounded number of times.
            // Why:      a watcher change during the look made its files stale,
            //           and dropping the look without another leaves them wrong until the next start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (retries < MAX) { lookRetry = [root, rescanGeneration]; return; }
            // ```
            if self.music_folder_start.look_retries < MAX_LOOK_RETRIES {
                self.music_folder_start.look_retry = Some((root.clone(), self.music_folder_start.rescan_generation));
                return;
            }
            tracing::warn!(
                retries = self.music_folder_start.look_retries,
                "taking the last look's result after bounded retries"
            );
        } else {
            self.music_folder_start.look_retries = 0;
        }
        self.music_folder_start.last_observed = observed.clone();
        if first_album_listed {
            let waits_for_keystore: bool = match self.restore_run.as_ref() {
                Some(run) => run.cached_start && !run.keystore_answered,
                None => false,
            };
            if waits_for_keystore {
                if let Some(run) = self.restore_run.as_mut() {
                    run.pending_first_album_listed = true;
                }
            } else {
                self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FirstAlbumListed));
            }
        }
        self.apply_look_tracks(&root, tracks, ended_without_error);
        let look = FolderLook {
            opened_folder: Vec::new(),
            files: observed,
            ended_without_error,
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
        complete: bool,
    ) {
        let old: Vec<PathBuf> = self.queue.tracks().to_vec();
        let old_set: HashSet<&PathBuf> = old.iter().collect();
        let fresh_set: HashSet<&PathBuf> = fresh.iter().collect();
        let mut removed_paths: Vec<PathBuf> = Vec::new();
        if complete {
            for path in &old {
                if !fresh_set.contains(path) {
                    removed_paths.push(path.clone());
                }
            }
        }
        let mut added: Vec<PathBuf> = Vec::new();
        for path in &fresh {
            if !old_set.contains(path) {
                added.push(path.clone());
            }
        }
        let mut removed: Vec<std::ops::Range<usize>> = Vec::new();
        if complete {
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
            self.note_flush_outcome(flush);
        }
        // What:     Start the sweep once the look and its take-over are known.
        // Why:      a level measured on another device or saved in the folder keeps its track from being measured again.
        self.start_queue_measurement();
        self.music_folder_start.integrated_looks = self.music_folder_start.integrated_looks.wrapping_add(1);
    }

    /// Ask the worker to write held facts at the next poll.
    pub(crate) fn request_facts_flush(&mut self) {
        self.music_folder_start.flush_wanted = true;
    }

    /// Apply the files a full rescan walk saw to the library facts.
    pub(crate) fn submit_rescan_facts(
        &mut self,
        root: &Path,
        observed: Vec<ObservedFile>,
        removed: Vec<Vec<u8>>,
        ended_without_error: bool,
    ) {
        let _ = root;
        if observed.is_empty() && removed.is_empty() {
            return;
        }
        let Some(library) = self.music_folder_start.library.as_ref() else {
            return;
        };
        if let Err(error) = library.apply_changes(observed.clone(), removed, current_day()) {
            tracing::warn!(?error, "could not send the rescan's files to the music-folder worker");
            return;
        }
        let _ = ended_without_error;
        self.music_folder_start.last_observed = observed;
    }

    /// Apply the watcher's named paths to the library facts without a walk.
    pub(crate) fn submit_watcher_changes(
        &mut self,
        root: &Path,
        dirty: &crate::change_set::DirtyPaths,
    ) {
        if self.music_folder_start.library.is_none() {
            return;
        }
        let mut changed: Vec<ObservedFile> = Vec::new();
        let mut removed: Vec<Vec<u8>> = Vec::new();
        for path in dirty.sorted().into_iter().map(|(path, _structural)| return path) {
            let path = &path;
            let Ok(meta) = std::fs::symlink_metadata(path) else {
                if let Some(relative) = path_below_root(root, path) {
                    removed.push(relative);
                }
                continue;
            };
            if meta.is_dir() {
                continue;
            }
            let Ok(modified) = meta.modified() else {
                continue;
            };
            let Some(relative) = path_below_root(root, path) else {
                continue;
            };
            changed.push(ObservedFile {
                path: relative,
                size: meta.len(),
                time_nanos: crate::peakcache::system_time_ns(modified),
            });
        }
        if changed.is_empty() && removed.is_empty() {
            return;
        }
        let Some(library) = self.music_folder_start.library.as_ref() else {
            return;
        };
        if let Err(error) = library.apply_changes(changed, removed, current_day()) {
            tracing::warn!(?error, "could not send the watcher's changes to the music-folder worker");
        }
    }

    /// Put the cache levels into the gain table before a track can start.
    pub(crate) fn remember_levels(
        &mut self,
        root: &Path,
        levels: &[(Vec<u8>, Level)],
    ) {
        let gains = absolute_gains(root, levels);
        self.peaks.record_gains(&gains);
        let mut known: HashSet<PathBuf> = HashSet::new();
        for (path, _level) in levels {
            known.insert(path_from_below_root(root, path));
        }
        self.music_folder_start.known_level_paths = known;
    }

    /// Handle one facts write result:
    /// tell the notifier and Settings,
    /// keep the levels,
    /// or clear them.
    pub(crate) fn note_flush_outcome(
        &mut self,
        result: &crate::music_folder_library_service::FlushResult,
    ) {
        let Some(failure) = result.failure.as_ref() else {
            if !result.written.is_empty() {
                self.note_write_worked();
            }
            return;
        };
        tracing::warn!(
            situation = ?failure.situation,
            kept = result.kept.len(),
            "music-folder facts flush failed; the records stay in the private cache"
        );
        self.music_folder_start.last_flush_failure = Some(failure.clone());
        let folder: PathBuf = self
            .music_folder_start
            .cache_folder
            .clone()
            .or_else(|| self.music_folder_start.root.clone())
            .unwrap_or_default();
        // What:     Start the notifier on the first failure when the app did not give one in.
        // Why:      the failure reaches the desktop as the design's system notification (D147).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.notifier ??= FolderWriteNotifier.spawn(sessionConfig);
        // ```
        #[cfg(not(test))]
        if self.music_folder_start.notifier.is_none() {
            let identity = crate::analysis_notification::Identity {
                desktop_entry: crate::identity::APP_ID.to_string(),
                app_name: "Music Player".to_string(),
                app_icon: env!("CARGO_PKG_NAME").to_string(),
            };
            self.music_folder_start.notifier = Some(FolderWriteNotifier::spawn(
                crate::folder_write_notification::FolderWriteNotificationConfig::session(identity),
            ));
        }
        if let Some(notifier) = self.music_folder_start.notifier.as_ref() {
            notifier.notify(&folder, failure);
        }
        self.emit(Update::FolderWriteNotice(Some(crate::folder_write_notice::notice_view(failure))));
        let Some(root) = self.music_folder_start.root.clone() else {
            return;
        };
        // What:     Keep every fact that could not be written in the private cache.
        // Why:      the actor holds writes while it is closed and counts them once open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fact of result.kept) peaks.upsertPath(abs(root, fact.path), decisionOf(fact));
        // ```
        for fact in &result.kept {
            let (Some(gain), Some(peak), Some(kind)) =
                (fact.gain, fact.measured_peak, fact.decision_kind)
            else {
                continue;
            };
            let abs: PathBuf = path_from_below_root(&root, &fact.path);
            let decision = truepeak_core::Decision {
                gain,
                kind,
                measured_peak: peak,
                duration_secs: fact.duration_secs.unwrap_or(0.0),
            };
            self.peaks.upsert_path(&abs, decision);
        }
    }

    /// Tell the notifier and Settings that a write worked.
    pub(crate) fn note_write_worked(&mut self) {
        self.music_folder_start.last_flush_failure = None;
        let folder: PathBuf = self
            .music_folder_start
            .cache_folder
            .clone()
            .or_else(|| self.music_folder_start.root.clone())
            .unwrap_or_default();
        if let Some(notifier) = self.music_folder_start.notifier.as_ref() {
            notifier.write_worked(&folder);
        }
        self.emit(Update::FolderWriteNotice(None));
    }
}
