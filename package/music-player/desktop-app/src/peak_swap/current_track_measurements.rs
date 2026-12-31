//! What the current track's measurements share across their threads.

/// What:
///     `Mutex` lets one thread at a time change the shared count;
///     `Condvar` parks and wakes measurement threads until a place is free or the test lets go.
/// Why:
///     Several measurement threads read and change the count,
///     and the waiting ones must wake when a running measurement finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so no lock is needed.
/// ```
use std::sync::{
    Condvar,
    Mutex,
    PoisonError,
};

/// How many current-track measurements may decode at once:
/// the song that plays and two that a skip left.
/// Why:
/// a skipped song that is already decoding finishes,
/// because its level is kept for the next play,
/// and with a place for the playing song beside it a long file that was skipped does not hold up its level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENTS_AT_ONCE = 3;
/// ```
pub(crate) const MEASUREMENTS_AT_ONCE: usize = 3;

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
    /// Free the place and wake any measurement waiting for it.
    fn drop(&mut self) {
        let mut counts =
            crate::mutex_poison_recovery::lock_recovering_from_poison(&self.measurements.counts);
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

    /// Take a place to measure a track,
    /// or end when this track is no longer the newest one.
    /// The returned turn holds the place until it drops.
    pub(crate) fn measurement_turn(
        &self,
        generation: u64,
    ) -> Option<MeasurementTurn<'_>> {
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
            // if (counts.newestGeneration !== generation) return null;
            // ```
            if counts.newest_generation != generation {
                #[cfg(test)]
                {
                    counts.left_before_measuring += 1;
                }
                return None;
            }
            // What:     Take the free place and hold it while this track decodes.
            // Why:      Checking the generation, the free place and taking it happen under one lock;
            //           two workers can never both take the last place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (counts.running < MEASUREMENTS_AT_ONCE) {
            //   counts.running += 1;
            //   ...
            //   return { free: () => { counts.running -= 1; wake.notifyAll(); } };
            // }
            // ```
            if counts.running < MEASUREMENTS_AT_ONCE {
                counts.running += 1;
                #[cfg(test)]
                {
                    counts.active += 1;
                    counts.peak_active = counts.peak_active.max(counts.active);
                    while counts.held {
                        counts = self
                            .wake
                            .wait(counts)
                            .unwrap_or_else(PoisonError::into_inner);
                    }
                }
                return Some(MeasurementTurn {
                    measurements: self,
                });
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
                .unwrap_or_else(PoisonError::into_inner);
            #[cfg(test)]
            {
                counts.parked -= 1;
            }
        }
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
