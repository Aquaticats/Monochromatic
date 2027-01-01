//! Refreshes the library when the watcher reports changes:
//! the queue edits,
//! the selection and the measurement.
//!
//! What:
//! `impl Controller` methods that turn a `Change` into queue edits (`handle_source_changed`),
//! walk the whole root
//! when events were lost (`rescan_everything`),
//! and start or queue the refresh sweeps through the coalescer.
//! Why:
//! D113 makes the library follow the disk with no action by the person.
//! The cost of a refresh must follow what changed,
//! so a replaced file in a library of a million tracks costs lookups for that one path,
//! not a walk and a stat of every file.

/// What:
/// `use std::collections::HashMap;` imports the key-to-value table (TypeScript's `Map`).
/// Why:
/// the asking thread hands over the size and time it read for each file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map is global in TypeScript; nothing to import.
/// ```
use std::collections::HashMap;
/// What:
/// `use std::collections::HashSet;` imports the hash set type from the standard library (`std`).
/// Siblings:
/// `Vec` keeps duplicates and order,
/// and `BTreeSet` keeps its members sorted.
/// Why:
/// the refresh asks "is this path in the set" for many paths and must not hold a path twice,
/// which a hash set does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set is global in TypeScript; nothing to import.
/// ```
use std::collections::HashSet;
/// What:
/// `use std::path::{Path, PathBuf};` imports a borrowed path view and an owned path.
/// Why:
/// the methods look at a root they are lent and keep paths they own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are plain strings in TypeScript.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use std::sync::Arc;` imports the atomically counted shared pointer.
/// Siblings:
/// `Rc<T>` is the single-thread version,
/// `Box<T>` has exactly one owner,
/// and a plain `T` is owned by one variable.
/// Why:
/// a sweep runs on other threads and shares the report sink and the claim set with the controller,
/// so both need an owner count that is safe across threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Every object is shared by reference and garbage collected; there is nothing to import.
/// ```
use std::sync::Arc;

/// What:
/// `use crate::folder_question::DriveNow;` imports what the asking thread found about single files.
/// Why:
/// both ways of applying an answer take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type DriveNow } from "./folder_question";
/// ```
use crate::folder_question::DriveNow;

/// What:
/// `use crate::change_plan::{Plan, apply_plan};` imports one type and one function from `src/change_plan.rs`.
/// `crate::` means "from the root of this crate",
/// and the braces import several names in one line.
/// Why:
/// the refresh applies the queue edits planned from named paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Plan, applyPlan } from "./change_plan";
/// ```
use crate::change_plan::Plan;
/// What:
/// `use crate::command::Update;` imports the engine-to-window message enum.
/// Why:
/// the selection handling sends messages to the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Update } from "./command";
/// ```
use crate::command::Update;
/// What:
/// `use crate::controller::Controller;` imports the playback state machine type that the methods attach to.
/// Why:
/// Rust allows an `impl` block only on a type named in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from "./controller";
/// ```
use crate::controller::Controller;
/// What:
///     `Relisted` is what a walk found,
///     already compared with the list it was asked about.
/// Why:
///     the list is prepared on the thread that read it,
///     not by the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Relisted } from './folder_question';
/// ```
use crate::folder_question::Relisted;
/// What:
/// `use crate::measure::spawn_queue_measurement;` imports the function that starts a background measurement sweep.
/// Why:
/// a refresh ends by measuring the files that changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnQueueMeasurement } from "./measure";
/// ```
use crate::measure::spawn_queue_measurement;
/// What:
///     `PreparedList` is a list with its pages,
///     made on the thread that planned the change.
/// Why:
///     the list is prepared on the thread that read it,
///     not by the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from './prepared_track_list';
/// ```
use crate::prepared_track_list::PreparedList;
/// What:
/// `use crate::refresh_coalescer::{Files, Launch, Work};` imports three types from `src/refresh_coalescer.rs`:
/// the files a sweep looks at,
/// a sweep to start,
/// and the work a request asks for.
/// Why:
/// requests and launches are exchanged with the coalescer as these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Files, type Launch, type Work } from "./refresh_coalescer";
/// ```
use crate::refresh_coalescer::{
    Files,
    Launch,
    Work,
};
/// What:
/// `use crate::sweep_gate::SweepGate;` imports the pause gate type of the background sweep.
/// Why:
/// a sweep job carries the shared gate so Pause stops its workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SweepGate } from "./sweep_gate";
/// ```
use crate::sweep_gate::SweepGate;
/// What:
/// `use crate::sweep_report::SweepJob;` imports the record that holds everything one sweep needs to start.
/// Why:
/// `spawn_queue_measurement` takes exactly this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SweepJob } from "./sweep_report";
/// ```
use crate::sweep_report::SweepJob;
/// What:
/// `use crate::walk_order::locate;` imports the binary search over the walk order.
/// Why:
/// the selected track is found in the new queue without scanning it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locate } from "./walk_order";
/// ```
use crate::walk_order::locate;
/// What:
/// `use monochromatic_debounced_folder_watch::Change;` imports from the folder watcher's crate (`package/debounced-folder-watch/core-rust`).
/// Why:
/// the first method takes a "paths or everything" change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Change } from "monochromatic-debounced-folder-watch";
/// ```
use monochromatic_debounced_folder_watch::Change;

/// What:
/// `impl Controller { ... }` opens a block of methods for the `Controller` struct.
/// A struct holds data,
/// and one type may have several `impl` blocks,
/// even in different files.
/// Why:
/// the controller is large,
/// so its methods are split over several files;
/// this block holds the refresh ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Like adding methods to a class in a second file (declaration merging):
/// interface Controller { handleSourceChanged(change: Change): void; /* ... */ }
/// ```
impl Controller {
    /// What:
    /// `pub(crate) fn handle_source_changed(&mut self, change: Change)` applies one debounced change of the Source Root:
    /// the named paths,
    /// or everything.
    /// `pub(crate)` makes it visible inside this crate only (siblings:
    /// plain `pub` reaches other crates;
    /// no keyword is private to the file).
    /// `&mut self` is an exclusive borrow of the controller:
    /// the method may change it,
    /// and no one else may touch it meanwhile.
    /// `change` is taken by value,
    /// so the caller gives it up.
    /// Why:
    /// named paths are planned against the sorted queue and the disk;
    /// only an added or removed track changes the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handleSourceChanged(change: Change): void { if (change.kind === "everything") return this.rescanEverything(); /* plan, apply, refresh */ }
    /// ```
    pub(crate) fn handle_source_changed(
        &mut self,
        change: Change,
    ) {
        self.music_folder_start.rescan_generation =
            self.music_folder_start.rescan_generation.wrapping_add(1);
        // A list of opened songs has no watcher and no folder walk: a change asks each remembered song again.
        if self.source_is_opened_songs {
            self.refresh_opened_songs();
            return;
        }
        // What:     `self.ask_what_changed(change);` hands the change to the question asked on a thread of its own
        //           (`src/controller_folder_questions.rs`).
        // Why:      finding out what the named paths hold now asks the drive, which can take minutes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.askWhatChanged(change);
        // ```
        self.ask_what_changed(change);
    }

    /// Edit the queue by a plan made against the list as it stands now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyPlannedChanges(plan: Plan, observed: Map<string, Stamp>, drive: DriveNow): void
    /// ```
    pub(crate) fn apply_planned_changes(
        &mut self,
        plan: Plan,
        list: Option<PreparedList>,
        observed: &HashMap<PathBuf, (u64, i128)>,
        drive: DriveNow,
    ) {
        let Some(root) = self.source_root.clone() else {
            return;
        };
        // The time the edit and the selection take, for the log line.
        let started: std::time::Instant = std::time::Instant::now();
        // `&plan` and `observed` are lent: the facts read them and keep nothing.
        self.submit_plan_facts(&root, &plan, observed);
        // What:     `let selected_path: Option<PathBuf> = self.queue.current_path().cloned();` reads the selected track's path as
        //           an owned copy. `current_path()` answers `Option<&PathBuf>` (an optional borrow), and `.cloned()` turns it
        //           into `Option<PathBuf>` by copying the path when there is one.
        // Why:      The selection is looked up again after the list changes, so the path is kept apart from the queue.
        // Gotcha:   `.cloned()` on an `Option` copies the inside; it does not clone the `Option` wrapper itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const selectedPath: string | null = this.queue.currentPath();
        // ```
        let selected_path: Option<PathBuf> = self.queue.current_path().cloned();
        // What:     `if plan.changes_the_list() { ... }` runs the block only when the plan adds or removes a track.
        // Why:      A replaced file leaves the list alone, so only a real list change needs the queue edited.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (plan.changesTheList()) {
        // ```
        // What:     `if let Some(list) = list` runs when the thread that made the plan also made a new list.
        // Why:      taking the prepared list costs the same for any library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (list) { this.queue.install(list); this.settleSelection(root, selectedPath); }
        // ```
        if let Some(new_list) = list {
            self.queue.install(new_list);
            let edited: std::time::Duration = started.elapsed();
            // `clone()` copies the path, which is used again below.
            self.settle_selection(&root, selected_path.clone());
            tracing::debug!(
                edited_us = edited.as_micros(),
                settled_us = started.elapsed().as_micros(),
                "the list was edited"
            );
        }
        if matches!(selected_path.as_ref(), Some(selected) if plan.touched.contains(selected)) {
            // What:     `self.reload_if_replaced(drive.loaded);` calls the method of `controller_reload.rs` with the version
            //           the asking thread read.
            // Why:      It swaps in the new file at the same position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.reloadIfReplaced(drive.loaded);
            // ```
            self.reload_if_replaced(drive.loaded);
        }
        // What:     `let announce: HashSet<PathBuf> = plan.added.into_iter().collect();` turns the plan's added list into a set.
        //           `.into_iter()` walks the list by value (consuming `plan.added`, so the paths are moved, not copied), and
        //           `.collect()` gathers them into the annotated type `HashSet<PathBuf>` (sibling: `Vec<PathBuf>` would keep
        //           the list as it was).
        // Why:      The added tracks are the ones whose rows are new and whose headers must be announced; a set answers
        //           membership quickly and drops repeats.
        // Gotcha:   `plan.added` is moved out of `plan`; later code may still use `plan.touched`, because only that field was
        //           taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const announce: Set<string> = new Set(plan.added);
        // ```
        let announce: HashSet<PathBuf> = plan.added.into_iter().collect();
        // What:     `let mut check: HashSet<PathBuf> = drive.failed_before;` takes over the set of files that failed to decode
        //           in an earlier pass, which the asking thread made; `mut` makes it changeable.
        // Why:      D113: a failed decode is retried at the next library change, whichever file changed. Taking the set
        //           costs the same however many failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const check: Set<string> = drive.failedBefore;
        // ```
        let mut check: HashSet<PathBuf> = drive.failed_before;
        // What:     `.extend(list)` takes any sequence by value and inserts each item; `.iter().cloned()` walks the
        //           announced set by borrow and copies each path.
        // Why:      A file that was added must also have its fingerprint checked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const p of [...plan.touched, ...announce]) check.add(p);
        // ```
        check.extend(plan.touched);
        check.extend(announce.iter().cloned());
        // What:     `self.request_refresh(Work::Files(Files { check, announce }));` asks for a refresh sweep of these files.
        //           `Files { check, announce }` builds a record, and a field written as a bare name (`check`, `announce`) is
        //           shorthand for `check: check`. `Work::Files(...)` wraps it in the `Files` case of the `Work` enum, a tagged
        //           union whose cases may carry data. Both sets are moved into the value.
        // Why:      The coalescer decides whether to start the sweep now or join it to the pending follow-up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.requestRefresh({ kind: "files", files: { check, announce } });
        // ```
        self.request_refresh(Work::Files(Files {
            check,
            announce,
        }));
    }

    /// What:
    /// `pub(crate) fn rescan_everything(&mut self)` asks for a walk of the Source Root on a thread of its own;
    /// `apply_walk` then replaces the queue when the list differs,
    /// and refreshes every track.
    /// Why:
    /// the fallback when the watcher lost events or a registration just ended:
    /// nothing names what changed.
    /// An unchanged list starts a quiet refresh sweep,
    /// which measures a file whose fingerprint changed (D113) and nothing else;
    /// the watcher ignores the reads it makes,
    /// so it cannot loop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rescanEverything(): void { this.askWhatChanged({ kind: "everything" }); }  // applyWalk() takes the answer
    /// ```
    pub(crate) fn rescan_everything(&mut self) {
        self.music_folder_start.rescan_generation =
            self.music_folder_start.rescan_generation.wrapping_add(1);
        // A rescan of the opened songs asks each remembered song whether it is there instead of walking a folder.
        if self.source_is_opened_songs {
            self.refresh_opened_songs();
            return;
        }
        // What:     `.is_none()` asks whether the optional root is empty, like `=== undefined`.
        // Why:      Without an opened folder there is nothing to walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.sourceRoot == null) return;
        // ```
        if self.source_root.is_none() {
            tracing::debug!("a rescan was requested with no folder open; ignored");
            return;
        }
        // What:     `Change::Everything` is the change that names no path; asking it walks the whole folder on a thread.
        // Why:      A walk of a network drive can take minutes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.askWhatChanged({ kind: "everything" });
        // ```
        self.ask_what_changed(Change::Everything);
    }

    /// Take a finished walk of the whole folder into the queue as it stands now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyWalk(fresh: string[], observed: ObservedFile[], chunks: PageListingChunk[], drive: DriveNow): void
    /// ```
    pub(crate) fn apply_walk(
        &mut self,
        relisted: Relisted,
        observed_files: Vec<truepeak_core::facts_of_a_library::ObservedFile>,
        chunks: Vec<crate::peakcache::pages::PageListingChunk>,
        drive: DriveNow,
    ) {
        // What:     `let Some(root) = .. else` leaves when no folder is open.
        // Why:      there is nothing to apply a walk to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.sourceRoot) return;
        // ```
        let Some(root) = self.source_root.clone() else {
            return;
        };
        // `let Relisted { .. } = relisted` takes the three parts out.
        let Relisted {
            base,
            list,
            removed,
        } = relisted;
        // What:     `Arc::ptr_eq` asks whether the two shared pointers point at the same list.
        // Why:      the walk was compared with that list; after another change it is compared with the newer one,
        //           on a thread of its own. The folder is not walked again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (base !== this.queue.tracks) { this.compareWithNewerList(...); return; }
        // ```
        if !Arc::ptr_eq(&base, &self.queue.shared_tracks()) {
            tracing::debug!(
                "the list changed while the folder was walked; the walk is compared with the newer list"
            );
            let current: Arc<Vec<PathBuf>> = self.queue.shared_tracks();
            // The parts are put together again and given to the thread, which also frees what it does not send back.
            let older: Relisted = Relisted {
                base,
                list,
                removed,
            };
            // The drive the folder was first seen on, which tells an empty folder from a mount point its drive has left.
            let device: Option<u64> = self
                .folder_presence
                .as_ref()
                .and_then(crate::folder_presence::FolderPresence::device);
            self.answer_from_a_thread(None, move |reply| {
                let newer: Relisted =
                    crate::folder_question::over_a_newer_list(older, current, &root);
                // Comparing takes a while: a folder that went away meanwhile has its walk left unapplied, as after a walk.
                if crate::folder_presence::is_gone(&root, device) {
                    reply.send(crate::folder_question::Answer::Gone);
                    return;
                }
                reply.send(crate::folder_question::Answer::Walked {
                    relisted: newer,
                    observed: observed_files,
                    chunks,
                    drive,
                });
            });
            return;
        }
        // `drop(base)` lets go of the old list here, while the queue still holds it, so nothing is freed now.
        drop(base);
        if !chunks.is_empty() {
            self.peaks.add_rescan_listing(chunks);
        }
        // Forgotten whether or not the list changes: a walk may name a file that left the list since it began.
        self.peaks.remove_listings(&removed);
        // What:     `let Some(list) = list else` handles a walk that found the list as it was.
        // Why:      only the files' facts are looked at then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!list) { ...; return; }
        // ```
        let Some(new_list) = list else {
            self.reload_if_replaced(drive.loaded);
            self.submit_rescan_facts(&root, observed_files, Vec::new());
            self.request_facts_flush();
            self.request_refresh(Work::Walked(Files::default()));
            return;
        };
        // `.cloned()` copies the borrowed path.
        let selected_path: Option<PathBuf> = self.queue.current_path().cloned();
        self.queue.install(new_list);
        self.submit_rescan_facts(&root, observed_files, Vec::new());
        self.request_facts_flush();
        self.settle_selection(&root, selected_path);
        // The chosen file may have been replaced by the same changes that changed the list.
        self.reload_if_replaced(drive.loaded);
        self.start_queue_measurement();
    }
    /// What:
    /// `fn settle_selection(&mut self, root: &Path, selected_path: Option<PathBuf>)` runs after the list changed:
    /// it keeps the selected track by its path,
    /// or clears the selection when its file left.
    /// `root: &Path` is a borrowed read-only path;
    /// `selected_path: Option<PathBuf>` is an owned optional path taken by value.
    /// Why:
    /// audio is owned by the decoder,
    /// so a live change to other files must not interrupt playback or move the person's page;
    /// a selected file that left stops playback and says so (PB2,
    /// D9,
    /// D83).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private settleSelection(root: string, selectedPath: string | null): void { /* find it again, or clear and say it left */ }
    /// ```
    pub(crate) fn settle_selection(
        &mut self,
        root: &Path,
        selected_path: Option<PathBuf>,
    ) {
        // What:     `let found: Option<usize> = match selected_path.as_ref() { ... };` looks for the selected track in the new queue.
        //           When there is a selected path, `locate` tries the binary search first: `Ok(index)` when found, `Err(_)` when not
        //           (the insertion point is ignored), and the failure arm falls back to a scan by path.
        // Why:      The selected track is found again by its path, never by its old position, which an edit may have moved.
        //           The binary search is cheap, but it relies on the queue being in walk order; the scan covers a queue that is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found: number | null = selectedPath == null ? null : (findIndex(selectedPath) ?? tracks.indexOf(selectedPath));
        // ```
        let found: Option<usize> = match selected_path.as_ref() {
            Some(path) => match locate(self.queue.tracks(), root, path) {
                Ok(index) => Some(index),
                Err(_) => self.queue.position_of_path(path),
            },
            None => None,
        };
        // What:     `match found { Some(index) => { ... } None => { ... } }` takes the optional index apart. `Some(index)` binds
        //           the index when the track was found, and `None` handles the case where it was not.
        // Why:      The two cases are the two things that can happen to the selected track: it stays, or it left.
        // Gotcha:   `match` must cover every case; leaving out `None` would not compile.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found != null) { ... } else { ... }
        // ```
        match found {
            Some(index) => {
                // What:     `self.queue.restore_index_preserving_page(index);` points the queue's cursor at the found track while keeping
                //           the page. The method answers an `Option<usize>` that this call discards by ending with `;`.
                // Why:      The cursor was stale after the edit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.queue.restoreIndexPreservingPage(index);
                // ```
                self.queue.restore_index_preserving_page(index);
                // What:     `self.emit_reconciled();` tells the window that the queue and the playing index now agree.
                // Why:      The window must repaint with the cursor's new place.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.emitReconciled();
                // ```
                self.emit_reconciled();
            }
            None => {
                // What:     `let was_playing: bool = self.playing;` copies the playing flag into a local. A `bool` is a `Copy` type,
                //           so later changes to `self.playing` do not change the local.
                // Why:      Playback is stopped below, and the message must say whether audio was playing when the file left.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const wasPlaying: boolean = this.playing;
                // ```
                let was_playing: bool = self.audio.is_playing();
                // The second where the chosen song stopped, for Undo to choose it again there (D209).
                let stopped_at: f64 = self.place_to_save();
                if let Some(path) = selected_path.as_ref() {
                    self.note_the_chosen_song_that_left(path, stopped_at);
                }
                // What:     `self.queue.clear_selection();` removes the selection from the queue.
                // Why:      The selected file is gone, so no track is selected.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.queue.clearSelection();
                // ```
                self.queue.clear_selection();
                // What:     `self.unload_track();` drops the removed track's decoder, clock and ring producer.
                // Why:      Nothing remains loaded for the cleared selection, so no late tick can report the old position.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.unloadTrack();
                // ```
                self.unload_track();
                // What:     `self.emit_reconciled();` sends the reconciled message, as in the other arm.
                // Why:      The window drops the highlight and the row.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.emitReconciled();
                // ```
                self.emit_reconciled();
                // What:     `self.emit(Update::Position(0.0));` sends a message to the window. `Update::Position(0.0)` builds the
                //           `Position` case of the `Update` enum around the float `0.0`; `::` joins the enum's name and its case.
                // Why:      The elapsed time resets, because the rate-limited position message could otherwise be dropped (PB2).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.emit({ kind: "position", secs: 0 });
                // ```
                self.emit(Update::Position(0.0));
                // What:     `if self.playing { self.set_playing(false); }` stops audio when it was playing.
                // Why:      A selected file that left the folder cannot keep playing from the queue's point of view.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.playing) this.setPlaying(false);
                // ```
                if self.audio.is_playing() {
                    self.set_playing(false);
                }
                // What:     `if let Some(path) = selected_path { ... }` is a one-arm match: it runs the block only when the `Option` is
                //           `Some`, naming the path inside. `selected_path` is moved into the pattern.
                // Why:      With no selected path before the edit there is no file to report as gone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (selectedPath != null) {
                // ```
                if let Some(path) = selected_path {
                    // What:     `tracing::info!(path = %path.display(), was_playing, "...");` writes an info line. `%path.display()` is the
                    //           readable text of the path, and a bare `was_playing` is shorthand for `was_playing = was_playing`.
                    // Why:      The loss of the selected file is a notable event.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // logger.info({ path, wasPlaying }, "the selected track's file left the folder");
                    // ```
                    tracing::info!(path = %path.display(), was_playing, "the selected track's file left the folder");
                    // What:     `self.emit(Update::FileGone { path, was_playing });` sends the `FileGone` case, which carries named fields.
                    //           A bare `path` and `was_playing` are shorthand for `path: path` and `was_playing: was_playing`; `path` is moved
                    //           into the message.
                    // Why:      The window names the missing file in a message, so the person knows why playback stopped.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // this.emit({ kind: "fileGone", path, wasPlaying });
                    // ```
                    self.emit(Update::FileGone {
                        path,
                        was_playing,
                    });
                }
            }
        }
        self.choose_the_songs_brought_back();
    }

    /// What:
    /// `pub(crate) fn request_refresh(&mut self, work: Work)` asks for a refresh sweep:
    /// it starts now when none runs,
    /// else it joins the pending follow-up.
    /// Why:
    /// overlapping sweeps would stat the same files twice;
    /// the coalescer merges what arrives meanwhile.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestRefresh(work: Work): void { const launch = this.refresh.submit(work); if (launch) this.launchRefresh(launch); }
    /// ```
    pub(crate) fn request_refresh(
        &mut self,
        work: Work,
    ) {
        // What:     `if let Some(launch) = self.refresh.submit(work) { self.launch_refresh(launch); }` is a one-arm match. `submit` answers
        //           `Option<Launch>`: `Some(launch)` when a sweep must start now, and `None` when the work joined the pending
        //           follow-up. The block runs only for `Some`, and `launch` is moved into `launch_refresh`.
        // Why:      The coalescer decides; the controller starts only what it is told to start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const launch = this.refresh.submit(work); if (launch != null) this.launchRefresh(launch);
        // ```
        if let Some(launch) = self.refresh.submit(work) {
            self.launch_refresh(launch);
        }
    }

    /// What:
    /// `pub(crate) fn finish_refresh(&mut self, id: u64)` is called when a refresh sweep ended:
    /// it starts the follow-up if work arrived meanwhile.
    /// `u64` is an unsigned 64-bit integer (siblings:
    /// `u32` is smaller,
    /// `i64` can be negative).
    /// Why:
    /// the end is reported through the command channel,
    /// so the follow-up starts on the engine thread.
    /// The sweep's number is a `u64` because the coalescer counts with one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishRefresh(id: number): void { const next = this.refresh.finished(id); if (next) this.launchRefresh(next); }
    /// ```
    pub(crate) fn finish_refresh(
        &mut self,
        id: u64,
    ) {
        // What:     `tracing::debug!(id, "a refresh sweep ended");` writes a debug line; the bare `id` is shorthand for `id = id`.
        // Why:      The end of each sweep is worth a line when a race between sweeps is read in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // logger.debug({ id }, "a refresh sweep ended");
        // ```
        tracing::debug!(id, "a refresh sweep ended");
        // What:     `if let Some(next) = self.refresh.finished(id) { self.launch_refresh(next); }` runs the follow-up when the coalescer
        //           hands one back. `finished` answers `Option<Launch>`; `None` means idle, and the block is skipped.
        // Why:      Work that arrived while the sweep ran starts the moment the sweep ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = this.refresh.finished(id); if (next != null) this.launchRefresh(next);
        // ```
        if let Some(next) = self.refresh.finished(id) {
            self.launch_refresh(next);
        }
    }

    /// What:
    /// `fn launch_refresh(&mut self, launch: Launch)` starts the sweep the coalescer asked for.
    /// `launch` is taken by value.
    /// Why:
    /// a listed sweep carries only the changed files;
    /// "everything" carries the queue.
    /// A sweep with nothing to look at ends at once so the follow-up is not held back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private launchRefresh(launch: Launch): void { /* loop: build the job, spawn the sweep, or end an empty one at once */ }
    /// ```
    fn launch_refresh(
        &mut self,
        launch: Launch,
    ) {
        // What:     `let mut next: Option<Launch> = Some(launch);` starts a loop variable. `Some(launch)` wraps the launch in the
        //           present case of `Option`, and `mut` makes the variable changeable.
        // Why:      An empty sweep ends at once and the coalescer may hand back another, so the method loops until it has none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let next: Launch | null = launch;
        // ```
        let mut next: Option<Launch> = Some(launch);
        // What:     `while let Some(current) = next.take() { ... }` repeats while the variable holds a launch. `.take()` empties
        //           `next` (leaving `None`) and answers the old content, so each pass owns its launch and the next pass starts
        //           with nothing unless the body stores one.
        // Why:      The loop is the only place that starts sweeps, so an empty one cannot leave the follow-up waiting.
        // Gotcha:   `while let` stops as soon as the pattern fails to match, here when `take()` answers `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (next != null) { const current = next; next = null; ...
        // ```
        while let Some(current) = next.take() {
            // What:     `let selected: Option<PathBuf> = self.queue.current_path().cloned();` copies the selected path.
            // Why:      The sweep leaves the selected track to the current-track worker.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const selected: string | null = this.queue.currentPath();
            // ```
            let selected: Option<PathBuf> = self.queue.current_path().cloned();
            // What:     `let (tracks, listed, announce): (Vec<PathBuf>, bool, Vec<PathBuf>) = match current.work { ... };` splits the
            //           work into three values at once. The left side is a tuple pattern that names three variables, and the
            //           annotation spells their types: a list of paths, a flag, and a list of paths. The `match` answers the
            //           matching triple, one arm per case of `Work`. `current.work` is moved into the `match`.
            // Why:      The sweep job needs the tracks to look at, whether they are a listed subset, and which to announce.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [tracks, listed, announce]: [string[], boolean, string[]] = current.work.kind === "everything" ? [...] : [...];
            // ```
            let (tracks, listed, announce, refresh_extra): (
                Arc<Vec<PathBuf>>,
                bool,
                Vec<PathBuf>,
                Option<Vec<PathBuf>>,
            ) = match current.work {
                // What:     `Work::Everything => (self.queue.tracks().to_vec(), false, Vec::new()),` is the arm for "every track".
                //           `.to_vec()` copies the borrowed slice into an owned `Vec`, `false` says that the list is not a subset,
                //           and `Vec::new()` is an empty list of paths to announce.
                // Why:      The whole queue is the list, and a sweep over everything announces nothing by peek.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [[...this.queue.tracks()], false, []];
                // ```
                Work::Everything => (self.queue.shared_tracks(), false, Vec::new(), None),
                // What:     `Work::Walked(files)` sweeps every queue track whose listing the walk just sent,
                //           refreshing only the extra files later watcher events named.
                // Why:      The actor already holds every track's fresh listing from the walk, so refreshing all tracks
                //           would stat the whole library again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // { kind: "walked", files } => {
                //   const refresh = [...files.check].sort();
                //   const announced = [...files.announce].filter((p) => p !== selected).sort();
                //   return [[...this.queue.tracks()], false, announced, refresh];
                // }
                // ```
                Work::Walked(files) => {
                    let mut refresh: Vec<PathBuf> = files.check.into_iter().collect();
                    refresh.sort();
                    let mut announced: Vec<PathBuf> = Vec::new();
                    for path in files.announce {
                        if Some(&path) != selected.as_ref() {
                            announced.push(path);
                        }
                    }
                    announced.sort();
                    (self.queue.shared_tracks(), false, announced, Some(refresh))
                }
                // What:     `Work::Files(files) => { ... }` is the arm for a listed set; it names the `Files` record `files`.
                // Why:      Only the changed files are looked at.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // files = current.work.files
                // ```
                Work::Files(files) => {
                    // What:     `files.check.into_iter().collect()` turns the set of files to check into a list.
                    //           `.into_iter()` consumes the set, and `.collect()` gathers into the annotated `Vec`.
                    // Why:      The sweep takes a list; the sweep's thread sorts it, because a set of many files takes long to sort.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const listedFiles: string[] = [...files.check];
                    // ```
                    let listed_files: Vec<PathBuf> = files.check.into_iter().collect();
                    // What:     The loop below builds `announced` from the announce set without the selected track:
                    //           a path is kept unless `Some(&path)` equals the selected path.
                    // Why:      The selected track is handled by the current-track worker and must not be announced twice.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const announced: string[] = [...files.announce].filter((path) => path !== selected);
                    // ```
                    let mut announced: Vec<PathBuf> = Vec::new();
                    for path in files.announce {
                        if Some(&path) != selected.as_ref() {
                            announced.push(path);
                        }
                    }
                    // What:     `announced.sort();` sorts the announced list in place.
                    // Why:      Same reason as for the listed files: a repeatable order.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // announced.sort();
                    // ```
                    announced.sort();
                    // What:     `(listed_files, true, announced)` with no `;` is the value of this arm: a tuple of the sorted list, the
                    //           flag `true` (this list is a subset), and the announce list. A block's last expression is its value.
                    // Why:      It is the triple the `let` on the `match` is waiting for.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return [listedFiles, true, announced];
                    // ```
                    (Arc::new(listed_files), true, announced, None)
                }
            };
            // What:     `if tracks.is_empty() { next = self.refresh.finished(current.id); continue; }` handles a sweep with nothing to look at.
            //           `.is_empty()` is true for an empty list; the body ends the sweep in the coalescer at once, stores whatever it
            //           hands back in `next`, and `continue` jumps to the next pass of the loop.
            // Why:      An empty sweep must not hold the follow-up back, and the loop then starts the follow-up if there is one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (tracks.length === 0) { next = this.refresh.finished(current.id); continue; }
            // ```
            if !listed {
                crate::walked::note(tracks.len());
            }
            if tracks.is_empty() {
                next = self.refresh.finished(current.id);
                continue;
            }
            // What:     `tracing::debug!(id = current.id, tracks = tracks.len(), listed, generation = self.analysis_generation, "...");` writes a
            //           debug line with four fields; the bare `listed` is shorthand for `listed = listed`.
            // Why:      One line records what each sweep covers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // logger.debug({ id: current.id, tracks: tracks.length, listed, generation: this.analysisGeneration }, "refresh sweep started");
            // ```
            tracing::debug!(
                id = current.id,
                tracks = tracks.len(),
                listed,
                generation = self.analysis_generation,
                "refresh sweep started"
            );
            // What:     The paths whose listing is read again, as an owned list the thread can keep.
            // Why:      A replaced file's fresh size and time must replace its old scan listing and old dirty decision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const refreshPaths = refreshExtra ?? [...tracks];
            // ```
            // What:     `spawn_queue_measurement(SweepJob { ... });` starts the background sweep. `SweepJob { ... }` builds a record with
            //           every field named: a bare name (`tracks`, `listed`, `announce`) is shorthand for `name: name`; `current: selected`
            //           names a field and a different variable; `cache: self.peaks.clone()` copies the handle to the cache (a cheap copy of
            //           a handle, not of the data); `sink: Arc::clone(&self.sweep_sink)` makes a second owner of the shared report sink;
            //           `gate: SweepGate::shared()` fetches the shared pause gate; `quiet: true` makes it a refresh sweep;
            //           `refresh_id: Some(current.id)` wraps the number in `Some`, the present case of `Option`.
            // Why:      The sweep thread needs its own handles to the cache, the sink, the gate and the claim set, because it outlives
            //           this call.
            // Gotcha:   `Arc::clone(&x)` copies the pointer and bumps a count; it does not copy what the pointer points at, unlike a
            //           `.clone()` on a plain value. It is spelled `Arc::clone(&x)` instead of `x.clone()` so that a reader sees at
            //           once that the copy is cheap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // spawnQueueMeasurement({ tracks, current: selected, cache: this.peaks, sink: this.sweepSink, generation: this.analysisGeneration,
            //   gate: SweepGate.shared(), taken: this.sweepTaken, quiet: true, listed, announce, refreshId: current.id });
            // ```
            let mut job: SweepJob = SweepJob {
                tracks: Vec::new(),
                current: selected,
                cache: self.peaks.clone(),
                sink: Arc::clone(&self.sweep_sink),
                generation: self.analysis_generation,
                gate: SweepGate::shared(),
                sweeps: Arc::clone(&self.shared_by_sweeps),
                quiet: true,
                listed,
                announce,
                pages: Vec::new(),
                refresh_id: Some(current.id),
                on_measured: self.music_folder_start.measure_notify.clone(),
                private_levels: Arc::clone(&self.music_folder_start.private_levels),
                known_facts: Arc::clone(&self.music_folder_start.known_facts),
            };
            // What:     A thread reads the listings from the drive, hands them to the cache, then starts the sweep. `move ||`
            //           is a closure that takes ownership of what it names.
            // Why:      Reading asks the drive, which this thread must not wait for; the listings still reach the cache
            //           before the sweep asks it anything. The coalescer runs one refresh at a time, so no pile grows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // void (async () => { await peaks.refreshListings(refreshPaths); spawnQueueMeasurement(job); })();
            // ```
            let cache = self.peaks.clone();
            let _detached = std::thread::spawn(move || {
                // `unwrap_or_clone` takes the list out when nothing else holds it and copies it otherwise,
                // here on the sweep's thread.
                job.tracks = Arc::unwrap_or_clone(tracks);
                // A listed set has no order; a repeatable order makes the sweep and its log reproducible.
                if listed {
                    job.tracks.sort();
                }
                let refresh_paths: Vec<PathBuf> = match refresh_extra {
                    Some(extra) => extra,
                    None => job.tracks.clone(),
                };
                if !refresh_paths.is_empty() {
                    cache.refresh_listings(&refresh_paths);
                }
                spawn_queue_measurement(job);
            });
        }
    }
}
