//! The one folder look on its own thread and the controller methods that apply it.

/// What:
/// imports `super::*` so controller music folder look can reach the shared types and helpers it names.
use super::*;

/// What one look collects from its walk.
#[path = "controller_look_listener.rs"]
mod listener;
/// The listener of a look's walk.
use listener::LookListener;

/// The comparison of a walk with the shown list.
#[path = "controller_look_plan.rs"]
mod plan;
/// Import that comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planOfALook } from './controller_look_plan';
/// ```
pub(crate) use plan::plan_of_a_look;

/// Methods the controller gains for the look and integration.
impl Controller {
    /// Hand the walk a plain opening made to the worker as the lookup for the music folder.
    pub(crate) fn submit_plain_look(
        &mut self,
        root: &Path,
        observed: Vec<ObservedFile>,
        gaps: crate::drive_answer::Gaps,
    ) {
        let _ = root;
        let crate::drive_answer::Gaps { ended_without_error, unread, .. } = gaps;
        let look = FolderLook {
            opened_folder: Vec::new(),
            files: observed,
            ended_without_error,
        };
        if let Some(library) = self.music_folder_start.library.as_ref()
            && let Err(error) = library.look_leaving(look, unread, current_day())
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
        // `shared_tracks` lends the shown list to the thread without copying it.
        let listed: Arc<Vec<PathBuf>> = self.queue.shared_tracks();
        let wake: Thread = thread::current();
        #[cfg(test)]
        let gate = self.music_folder_start.look_gate.clone();
        let look_root: PathBuf = root_path.clone();
        // A cache that is awake is fed by this walk, so that it needs none of its own.
        let private: Option<wake::PrivateListing> = if self.peaks.is_asleep() {
            None
        } else {
            Some(wake::PrivateListing::new(self.peaks.clone(), root_path.clone()))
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
                known,
                private,
                root: look_root.clone(),
                observed: Vec::new(),
                unanswered: Vec::new(),
                denied: Vec::new(),
            };
            let tracks: Vec<PathBuf> = crate::scan_stream::scan_streaming(
                &look_root,
                usize::MAX,
                &mut listener,
            );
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
                gaps: crate::drive_answer::Gaps::of(&listener.root, &listener.unanswered, &listener.denied),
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
            listed,
            plan,
            list,
            observed,
            unanswered,
            gaps,
        } = event;
        // The facts mark a file as gone only after a look that was answered everywhere.
        // A walk that found nothing, or could not ask about something, may have met a folder that left.
        if tracks.is_empty() || !unanswered.is_empty() {
            self.look_at_the_folder();
        }
        let matched: bool = match self.music_folder_start.look.as_ref() {
            Some(look) => look.id == id,
            None => false,
        };
        if !matched {
            // What the walk brought is as long as the library: it is freed on another thread.
            crate::prepared_track_list::free_elsewhere((tracks, listed, list, observed));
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
                crate::prepared_track_list::free_elsewhere((tracks, listed, list, observed));
                return;
            }
            tracing::warn!(
                retries = self.music_folder_start.look_retries,
                "taking the last look's result after bounded retries"
            );
        } else {
            self.music_folder_start.look_retries = 0;
        }
        // Only a test reads this copy of every walked file, so only a test build makes it.
        #[cfg(test)]
        if !self.folder_questions.answers_are_polled_in_a_test {
            self.music_folder_start.last_observed = observed.clone();
        }
        // `Arc::ptr_eq` asks whether both names still point at one and the same list, as `===` does in TypeScript.
        // The queue makes a new list for every edit, so the same one means the plan's positions still fit.
        let same_list: bool = Arc::ptr_eq(&listed, &self.queue.shared_tracks());
        let the_list_changed: bool;
        if same_list {
            // Given up before the list is edited, so that the edit need not copy it; the queue still owns the list.
            drop(listed);
            self.music_folder_start.look_planned_off_thread = false;
            the_list_changed = list.is_some();
            self.apply_look_plan(&root, &plan, list);
            // A million paths take a while to free, which a thread of its own does.
            let _detached = thread::spawn(move || drop(tracks));
        } else if self.music_folder_start.look_retries < MAX_LOOK_RETRIES {
            // The list changed while the folder was walked: the look is made again.
            self.music_folder_start.look_retry = Some((root, self.music_folder_start.rescan_generation));
            crate::prepared_track_list::free_elsewhere((tracks, listed, list, observed));
            return;
        } else if !self.music_folder_start.look_planned_off_thread && false {
            // The list kept changing under the look: the last result is planned against the list
            // as it stands on a thread of its own, so no turn of the controller walks the library.
            // What the look thread made for the older list, and the older list itself, are freed elsewhere too.
            // One round only: a song somebody clicked waits for this look's list (`a_press_waits_for_its_list`),
            // as do the saved place that awaited the walk (`place_awaiting_the_walk`) and the worker's look of the
            // facts (`integrated_looks`), so the second change under the plan takes the old path below.
            self.music_folder_start.look_planned_off_thread = true;
            crate::prepared_track_list::free_elsewhere((listed, plan, list));
            self.music_folder_start.look_id = self.music_folder_start.look_id.wrapping_add(1);
            let plan_id: u64 = self.music_folder_start.look_id;
            let (tx, rx) = mpsc::channel::<LookEvent>();
            let current: Arc<Vec<PathBuf>> = self.queue.shared_tracks();
            let wake: Thread = thread::current();
            let generation: u64 = self.music_folder_start.rescan_generation;
            let planned_root: PathBuf = root.clone();
            let _ = thread::spawn(move || {
                let again = plan_of_a_look(current.as_slice(), tracks.as_slice(), &unanswered);
                let rebuilt = crate::prepared_track_list::PreparedList::edited_unnamed(current.as_slice(), &planned_root, &again);
                let event = LookEvent::Done {
                    id: plan_id,
                    root: planned_root,
                    tracks,
                    listed: current,
                    plan: again,
                    list: rebuilt,
                    observed,
                    unanswered,
                    gaps,
                };
                if tx.send(event).is_ok() {
                    wake.unpark();
                }
            });
            self.music_folder_start.look = Some(LookRun {
                id: plan_id,
                generation,
                events: rx,
            });
            return;
        } else {
            // The second change under the plan: the last result is planned here as before, so the
            // pressed song's list and the saved place are answered without waiting for the changes to stop.
            crate::prepared_track_list::free_elsewhere((listed, plan, list));
            let again = plan_of_a_look(self.queue.tracks(), &tracks, &unanswered);
            let rebuilt = crate::prepared_track_list::PreparedList::edited_unnamed(self.queue.tracks(), &root, &again);
            the_list_changed = rebuilt.is_some();
            self.apply_look_plan(&root, &again, rebuilt);
            // A million paths take a while to free, which a thread of its own does.
            let _detached = thread::spawn(move || drop(tracks));
        }
        // A visit's song held while the look ran keeps its place, its sound and its position.
        if self.folder_questions.pressed.take().is_some() {
            self.folder_questions.pressed_in_walked_rows = false;
            self.music_folder_start.place_awaiting_the_walk = None;
            if let Some(index) = self.queue.current_index() {
                let _selected = self.queue.play_index(index);
            }
            if !the_list_changed {
                self.emit_reconciled();
            }
            let held = self.take_what_was_held();
            self.answer_what_was_held(held);
        }
        self.choose_the_place_that_awaited_the_walk(&root, true);
        let crate::drive_answer::Gaps { ended_without_error, unread, .. } = gaps;
        let look = FolderLook {
            opened_folder: Vec::new(),
            files: observed,
            ended_without_error,
        };
        if let Some(library) = self.music_folder_start.library.as_ref()
            && let Err(error) = library.look_leaving(look, unread, current_day())
        {
            tracing::warn!(?error, "could not send the folder look to the music-folder worker");
        }
    }

    /// Edit the shown list in place without a loading text or losing the selected track.
    pub(crate) fn apply_look_plan(
        &mut self,
        root: &Path,
        plan: &crate::change_plan::Plan,
        list: Option<crate::prepared_track_list::PreparedList>,
    ) {
        // `let Some(list) = list else` leaves when the plan changes nothing.
        let Some(new_list) = list else {
            return;
        };
        // The cache is told which rows left, which only it needs, so a sleeping one costs no copy.
        let mut removed_paths: Vec<PathBuf> = Vec::new();
        if !self.peaks.is_asleep() {
            for range in &plan.removed {
                // `range.clone()` copies the two ends, because slicing uses the range up.
                removed_paths.extend_from_slice(&self.queue.tracks()[range.clone()]);
            }
        }
        let selected_path: Option<PathBuf> = self.queue.current_path().cloned();
        self.queue.install(new_list);
        self.settle_selection(root, selected_path);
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
        // What:     Ask whether the look or the take-over changed anything.
        // Why:      A sweep over the whole library is started again only then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changed = forget.length + report.newFiles.length + changes.facts.length + changes.ended.length > 0;
        // ```
        let changed: bool = !forget.is_empty()
            || !integration.look.new_files.is_empty()
            || !integration.changes.facts.is_empty()
            || !integration.changes.ended.is_empty();
        self.peaks.forget_gains(forget);
        self.apply_fact_changes(integration.changes);
        if let Some(flush) = integration.flush.as_ref() {
            self.note_flush_outcome(flush);
        }
        // What:     Start the sweep once the look and its take-over are known.
        // Why:      a level measured on another device or saved in the folder keeps its track from being measured again.
        // A look that changed nothing leaves the sweep that already runs or ran as it is.
        if changed || !self.music_folder_start.sweep_started {
            self.start_queue_measurement();
        }
        self.music_folder_start.integrated_looks = self.music_folder_start.integrated_looks.wrapping_add(1);
        // The answer lists every record of a first look, which takes a while to free.
        let _detached = thread::spawn(move || drop((integration.look, integration.flush, integration.takeover)));
    }


}
