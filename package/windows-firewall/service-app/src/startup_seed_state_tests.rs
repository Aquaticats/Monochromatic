//! Controls for the startup recent-refusal worker state.

/// What:
///     `crate::startup_seed_state::SeedState` is the three-state worker progress value.
/// Why:
///     The controls check once-only spawning and retry after failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeedState } from './startup_seed_state.ts';
/// ```
use crate::startup_seed_state::SeedState;

/// A pending startup worker is not spawned a second time while it runs.
#[test]
fn pending_startup_worker_is_spawned_once() {
    let mut state: SeedState = SeedState::NotYet;
    assert!(state.take_spawn());
    assert!(!state.take_spawn());
    state.finish(true);
    assert!(state.is_done());
    assert!(!state.take_spawn());
}

/// A failed read may be tried again on the next tick.
#[test]
fn failed_startup_read_is_tried_again() {
    let mut state: SeedState = SeedState::NotYet;
    assert!(state.take_spawn());
    state.finish(false);
    assert!(!state.is_done());
    assert!(state.take_spawn());
}
