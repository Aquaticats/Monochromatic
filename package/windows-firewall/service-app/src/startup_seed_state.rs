//! What:
//!     The three states of the startup recent-refusal worker.
//! Why:
//!     The runtime starts that worker once,
//!     retries after a failed read,
//!     and stops trying after success.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SeedState = 'not_yet' | 'reading' | 'done';
//! ```

/// What:
///     `SeedState` is whether the startup recent-refusal read has not started,
///     is running,
///     or finished.
/// Why:
///     Three named states read easier than two booleans and keep a failure retryable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeedState = 'not_yet' | 'reading' | 'done';
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SeedState {
    /// No worker has run yet,
    /// or the last one failed and the next tick may try again.
    #[default]
    NotYet,
    /// A worker is reading and classifying recent refusals right now.
    Reading,
    /// The recent refusals were read and applied;
    /// no retry is needed.
    Done,
}

/// What:
///     `SeedState` methods move between its three states.
/// Why:
///     The runtime asks whether to spawn and reports success or failure through these one-line calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SeedState {
///   takeSpawn(): boolean { if (this === 'not_yet') { this.state = 'reading'; return true; } return false; }
///   finish(success: boolean): SeedState { return success ? 'done' : 'not_yet'; }
/// }
/// ```
impl SeedState {
    /// What:
    ///     `take_spawn` claims the one worker start when the state is `NotYet`.
    /// Why:
    ///     Each tick must not start a second worker while one reads the log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeSpawn(): boolean
    /// ```
    pub fn take_spawn(&mut self) -> bool {
        if *self != SeedState::NotYet {
            // `false` says a worker already runs or the seed is already done.
            return false;
        }
        *self = SeedState::Reading;
        return true;
    }

    /// What:
    ///     `finish` becomes `Done` only on success and `NotYet` on failure so a later tick retries.
    /// Why:
    ///     A Security log that cannot be read once must be read again on the next try.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(success: boolean): SeedState { return success ? 'done' : 'not_yet'; }
    /// ```
    pub fn finish(
        &mut self,
        success: bool,
    ) {
        *self = if success {
            SeedState::Done
        } else {
            SeedState::NotYet
        };
    }

    /// What:
    ///     `is_done` says whether the recent refusals were already seeded.
    /// Why:
    ///     The wake schedule keeps no seed wake pending after success.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isDone(): boolean { return this === 'done'; }
    /// ```
    pub fn is_done(&self) -> bool {
        return *self == SeedState::Done;
    }
}

/// What:
///     `mod tests` declares the startup worker controls.
/// Why:
///     The spawn,
///     retry and finish rules are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `startup_seed_state_tests.rs` beside `startup_seed_state.rs`.
/// ```
#[cfg(test)]
#[path = "startup_seed_state_tests.rs"]
mod tests;
