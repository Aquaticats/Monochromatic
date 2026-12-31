//! What the current track's measurements share across their threads.

/// What:
///     `Mutex` lets one thread at a time change the shared count;
///     `Condvar` parks and wakes measurement threads until a place is free or the test lets go.
/// Why:
///     Several measurement threads read and change the count,
///     and the waiting ones must wake when a
///     running measurement finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so no lock is needed.
/// ```
use std::sync::{
    Condvar,
    Mutex,
};

/// Counts of the current-track measurements and the newest track start.
#[derive(Default)]
struct Counts {
    /// Generation of the newest track start whose measurement was requested.
    newest_generation: u64,
    /// Measurements that hold a thread now.
    running: usize,
    /// How many measurements entered the gate in this test.
    #[cfg(test)]
    entered: usize,
    /// How many measurements are inside the gate now in this test.
    #[cfg(test)]
    active: usize,
    /// The largest count of active measurements seen in this test.
    #[cfg(test)]
    peak_active: usize,
    /// How many measurements ended before reaching the gate in this test.
    #[cfg(test)]
    left_before_measuring: usize,
    /// How many measurements wait for a turn in this test.
    #[cfg(test)]
    parked: usize,
    /// Whether measurements wait at the gate until the test lets them go.
    #[cfg(test)]
    held: bool,
}

/// Shared state that limits how many current-track measurements decode at once.
#[derive(Default)]
pub(crate) struct CurrentTrackMeasurements {
    /// The counts,
    /// guarded so checking a place and taking it is one step.
    counts: Mutex<Counts>,
    /// Wakes measurements waiting for a place and the test waiting to release them.
    wake: Condvar,
}

/// One measurement's place while it decodes;
/// dropping it frees the place.
pub(crate) struct MeasurementTurn<'a> {
    /// The shared counts this place belongs to.
    measurements: &'a CurrentTrackMeasurements,
}

/// Dropping the turn frees the place and wakes a waiting measurement.
impl Drop for MeasurementTurn<'_> {
    fn drop(&mut self) {
        let mut counts = crate::mutex_poison_recovery::lock_recovering_from_poison(
            &self.measurements.counts,
        );
        counts.running -= 1;
        #[cfg(test)]
        {
            counts.active -= 1;
        }
        self.measurements.wake.notify_all();
    }
}

/// Steps on the shared counts.
impl CurrentTrackMeasurements {
    /// Record that the current track's generation is `generation` and wake measurements waiting for a place.
    pub(crate) fn begin(
        &self,
        generation: u64,
    ) {
        let mut counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        if counts.newest_generation != generation {
            counts.newest_generation = generation;
            self.wake.notify_all();
        }
    }

    /// Wait until this measurement may go on,
    /// or end when this track is no longer the newest one.
    /// Returns whether the worker should go on to measure.
    pub(crate) fn wait_for_turn(
        &self,
        generation: u64,
    ) -> bool {
        let mut counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        #[cfg(test)]
        {
            counts.entered += 1;
        }
        loop {
            // What:     Stop when a newer track started after this worker was spawned.
            // Why:      The listener skipped this song, so it must start no decoder of its own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (counts.newestGeneration !== generation) return false;
            // ```
            if counts.newest_generation != generation {
                #[cfg(test)]
                {
                    counts.left_before_measuring += 1;
                }
                return false;
            }
            // What:     Go on when no other current-track measurement is decoding now.
            // Why:      The place is free, so this worker measures.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (counts.running === 0) return true;
            // ```
            if counts.running == 0 {
                return true;
            }
            // What:     Park until a track start or a finished measurement wakes this worker.
            // Why:      A skip wakes it to stop, and a finished decode wakes it to take the free place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // counts = await wake.wait(counts);
            // ```
            #[cfg(test)]
            {
                counts.parked += 1;
            }
            counts = self
                .wake
                .wait(counts)
                .unwrap_or_else(|poisoned| return poisoned.into_inner());
            #[cfg(test)]
            {
                counts.parked -= 1;
            }
        }
    }

    /// Take a place to measure a track and hold it until the returned turn drops.
    pub(crate) fn start_measuring(&self) -> MeasurementTurn<'_> {
        let mut counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        counts.running += 1;
        #[cfg(test)]
        {
            counts.active += 1;
            counts.peak_active = counts.peak_active.max(counts.active);
            while counts.held {
                counts = self
                    .wake
                    .wait(counts)
                    .unwrap_or_else(|poisoned| return poisoned.into_inner());
            }
        }
        return MeasurementTurn {
            measurements: self,
        };
    }

    /// Start counting this test's measurements and hold them until the test releases them.
    #[cfg(test)]
    pub(crate) fn hold_for_test(&self) {
        let mut counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        counts.entered = 0;
        counts.active = 0;
        counts.peak_active = 0;
        counts.left_before_measuring = 0;
        counts.parked = 0;
        counts.held = true;
    }

    /// Let the held measurements go on.
    #[cfg(test)]
    pub(crate) fn release_for_test(&self) {
        let mut counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        counts.held = false;
        self.wake.notify_all();
    }

    /// How many measurements entered the gate in this test.
    #[cfg(test)]
    pub(crate) fn entered_for_test(&self) -> usize {
        let counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        return counts.entered;
    }

    /// The largest count of active measurements seen in this test.
    #[cfg(test)]
    pub(crate) fn peak_active_for_test(&self) -> usize {
        let counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        return counts.peak_active;
    }

    /// How many measurements are active,
    /// waiting or ended before the gate in this test.
    #[cfg(test)]
    pub(crate) fn settled_for_test(&self) -> usize {
        let counts = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.counts);
        return counts.active + counts.left_before_measuring + counts.parked;
    }
}
