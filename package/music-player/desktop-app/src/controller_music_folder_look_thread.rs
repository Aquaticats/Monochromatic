//! Running the one folder look on a thread of its own.

/// Import the look module's names,
/// including the listener,
/// plan and private cache wake.
use super::*;

/// Starting the one look at the folder on its own thread.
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
        // `shared_tracks` lends the shown list to the thread without copying it.
        let listed: Arc<Vec<PathBuf>> = self.queue.shared_tracks();
        let wake: Thread = thread::current();
        #[cfg(test)]
        let gate = self.music_folder_start.look_gate.clone();
        #[cfg(test)]
        let finished = self.music_folder_start.look_finished.clone();
        let look_root: PathBuf = root_path.clone();
        let abandoned: Arc<std::sync::atomic::AtomicBool> =
            Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.music_folder_start.look_abandoned = Arc::clone(&abandoned);
        // A cache that is awake is fed by this walk, so that it needs none of its own.
        let private: Option<wake::PrivateListing> = if self.peaks.is_asleep() {
            None
        } else {
            Some(wake::PrivateListing::new(
                self.peaks.clone(),
                root_path.clone(),
                Arc::clone(&abandoned),
            ))
        };
        let known = self.known_folders.clone();
        let (listed_in, private_done) = mpsc::channel::<()>();
        if private.is_some() {
            self.music_folder_start.wake_feed = Some(private_done);
        }
        let _ = thread::spawn(move || {
            #[cfg(test)]
            if let Some(look_gate) = gate {
                look_gate();
            }
            if let Some(feeding) = &private {
                feeding.begin();
            }
            let mut listener = LookListener {
                abandoned,
                known,
                private,
                root: look_root.clone(),
                observed: Vec::new(),
                unanswered: Vec::new(),
                denied: Vec::new(),
            };
            let tracks: Vec<PathBuf> =
                crate::scan_stream::scan_streaming(&look_root, usize::MAX, &mut listener);
            // `&listed` lends the shared list: the comparison only reads it.
            let plan = plan_of_a_look(&listed, &tracks, &listener.unanswered);
            // The new list and its pages are made on this thread.
            let list = crate::prepared_track_list::PreparedList::edited(&listed, &look_root, &plan);
            // The paths the locks are rebuilt over, copied because the list is handed over next.
            let unit: Vec<PathBuf> = if listener.private.is_some() {
                tracks.clone()
            } else {
                Vec::new()
            };
            let event = LookEvent::Done {
                id,
                root: look_root,
                tracks,
                listed,
                plan,
                list,
                observed: listener.observed,
                gaps: crate::drive_answer::Gaps::of(
                    &listener.root,
                    &listener.unanswered,
                    &listener.denied,
                ),
                unanswered: listener.unanswered,
            };
            if tx.send(event).is_ok() {
                wake.unpark();
            }
            // Only now, with the list handed over, is the cache's thread waited for.
            if let Some(feeding) = &listener.private {
                feeding.end(&unit);
                if listed_in.send(()).is_ok() {
                    wake.unpark();
                }
            }
            #[cfg(test)]
            if let Some(finished) = finished {
                let _ = finished.send(id);
            }
        });
        self.music_folder_start.look = Some(LookRun {
            id,
            generation: self.music_folder_start.rescan_generation,
            events: rx,
        });
    }
}
