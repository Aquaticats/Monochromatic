//! What:
//!     The test pause hook and forward phase numbers for the take-over progress lines.
//! Why:
//!     The forward steps live beside the runner so the runner stays under the file line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function maybePause(pauseAtPhase: TakeoverPhase | null, phase: TakeoverPhase): void
//! export function phaseStep(phase: TakeoverPhase): number
//! ```

/// What:
///     `TakeoverPhase` names the take-over phases this file pauses at and numbers.
/// Why:
///     The pause comparison and phase step match use the same phase values as the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPhase } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::TakeoverPhase;

/// What:
///     `maybe_pause` pauses at the named phase only in test builds with the test-hooks feature.
/// Why:
///     Kill and resume tests need a stable stopping point without shipping the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maybePause(pauseAtPhase: string | null, phase: string): void
/// ```
#[cfg(feature = "test-hooks")]
pub(crate) fn maybe_pause(
    pause_at_phase: Option<TakeoverPhase>,
    phase: TakeoverPhase,
) {
    if pause_at_phase == Some(phase) {
        println!(
            "paused at phase {}; kill this process to test resume",
            phase.name()
        );
        loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    }
}

/// What:
///     `maybe_pause` is a no-op in normal builds.
/// Why:
///     The pause option and its behavior exist only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maybePause(pauseAtPhase: string | null, phase: string): void {}
/// ```
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn maybe_pause(
    _pause_at_phase: Option<TakeoverPhase>,
    _phase: TakeoverPhase,
) {
}

/// What:
///     `phase_step` gives the progress number of each forward takeover phase.
/// Why:
///     Progress lines report how far the step is through its phases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseStep(phase: string): number
/// ```
pub(crate) fn phase_step(phase: TakeoverPhase) -> usize {
    return match phase {
        TakeoverPhase::Prepared => 1,
        TakeoverPhase::Staged => 2,
        TakeoverPhase::Stopped => 3,
        TakeoverPhase::RulesApplied => 4,
        TakeoverPhase::BinariesSwapped => 5,
        TakeoverPhase::ServiceConfigured => 6,
        TakeoverPhase::FilesKept => 7,
        TakeoverPhase::Done => 8,
        TakeoverPhase::RollingBack | TakeoverPhase::RolledBack => 8,
    };
}
