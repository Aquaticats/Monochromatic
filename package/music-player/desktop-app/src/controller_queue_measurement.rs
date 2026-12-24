//! Queue sweep start method moved out of controller.rs to keep its code lines bounded.

/// Import the controller type.
use crate::controller::Controller;
/// Import the sweep spawner.
use crate::measure::spawn_queue_measurement;
/// Import the shared sweep gate.
use crate::sweep_gate::SweepGate;
/// Import the sweep job record.
use crate::sweep_report::SweepJob;
/// Import the fingerprint claims set.
use std::collections::HashSet;
/// Import shared ownership and the fingerprint lock.
use std::sync::{Arc, Mutex};

/// Queue sweep start method on the controller.
impl Controller {
    /// What:
    ///      `fn start_queue_measurement(&mut self)`.
    ///  Kick off the background sweep that pre-measures every non-current track in the current queue into the
    ///           shared cache.
    ///  Read-only borrow (it only clones paths and the cache handle).
    /// Why:
    ///       Called on every queue load so later track changes hit the cache,
    ///  while the dedicated current-track measurement owns the visible track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startQueueMeasurement(): void { ... }
    /// ```
    pub(crate) fn start_queue_measurement(&mut self) {
        if self.music_folder_start.library.is_some()
            && self.music_folder_start.folder_writable.is_none()
        {
            self.music_folder_start.measurement_wanted = true;
            return;
        }
        // A cache still being given its listing answers nothing yet, so a sweep now would measure
        // again what it holds. `poll_private_listing` starts it once the listing is in.
        if self.music_folder_start.wake_feed.is_some() {
            self.music_folder_start.measurement_wanted = true;
            return;
        }
        self.music_folder_start.measurement_wanted = false;
        self.music_folder_start.sweep_started = true;
        // What:     `self.analysis_generation = self.analysis_generation.wrapping_add(1);`.
        //           Advance the generation so reports from the sweep this load replaces are dropped.
        // Why:      Sweeps are never cancelled, so the generation is the only way to tell them apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.analysisGeneration += 1;
        // ```
        self.analysis_generation = self.analysis_generation.wrapping_add(1);
        // What:     `self.sweep_claims = new set`. A new load starts with no fingerprint taken.
        // Why:      The claims of the replaced queue's sweeps must not make this load's sweep skip a file.
        self.sweep_claims = Arc::new(Mutex::new(HashSet::new()));
        // What:     `self.refresh.reset();`. The refresh that ran for the replaced queue, and what was asked while it ran, are forgotten.
        // Why:      The sweep of this load looks at every track, and the paths asked before belong to the old queue.
        self.refresh.reset();
        // What:     `let current = self.queue.current_path().cloned();`. The track playback is on.
        // Why:      The fan-out skips it, because the current-track worker owns that one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = this.queue.currentPath();
        // ```
        let current = self.queue.current_path().cloned();
        // What:     `spawn_queue_measurement(SweepJob { ... });`. Start the sweep over every queue track.
        // Why:      The sweep peeks all tracks for rows, and measures the non-current ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnQueueMeasurement({ tracks: this.queue.tracks(), current, cache: this.peaks, sink: this.sweepSink, generation: this.analysisGeneration });
        // ```
        // What:     Group the queue's display names into page groups in the window's display order.
        // Why:      The sweep's peek walks pages in the order the user sees them, one page lookup at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pages = pageGroups(this.queue.displayPaths());
        // ```
        let pages: Vec<Vec<usize>> = crate::peakcache::pages::page_groups(&self.queue.display_paths());
        spawn_queue_measurement(SweepJob {
            tracks: self.queue.tracks().to_vec(),
            current,
            cache: self.peaks.clone(),
            sink: Arc::clone(&self.sweep_sink),
            generation: self.analysis_generation,
            gate: SweepGate::shared(),
            claims: Arc::clone(&self.sweep_claims),
            quiet: false,
            listed: false,
            announce: Vec::new(),
            pages,
            refresh_id: None,
            on_measured: self.music_folder_start.measure_notify.clone(),
            private_levels: Arc::clone(&self.music_folder_start.private_levels),
            known_facts: Arc::clone(&self.music_folder_start.known_facts),
        });
        // What:     Tell the actor the startable tracks of the freshly loaded queue.
        // Why:      The saved track and its page then get their table entries before the library sweep runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tellStartableTracks();
        // ```
        self.tell_startable_tracks();
    }

}
