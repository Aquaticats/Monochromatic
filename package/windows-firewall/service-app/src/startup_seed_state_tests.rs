//! Controls for the startup recent-refusal worker state.

/// What:
///     `crate::startup_seed_state::{ finish_seed, take_seed_spawn }` are the tested state steps.
/// Why:
///     They show the runtime starts that worker once and can still answer between ticks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { finishSeed, takeSeedSpawn } from './startup_seed_state.ts';
/// ```
use crate::startup_seed_state::{
    finish_seed,
    take_seed_spawn,
};

/// A pending startup worker is not spawned a second time while it runs.
#[test]
fn pending_startup_worker_is_spawned_once() {
    let mut seeded: bool = false;
    let mut seeding: bool = false;
    assert!(take_seed_spawn(&mut seeding, seeded));
    assert!(!take_seed_spawn(&mut seeding, seeded));
    finish_seed(&mut seeded, &mut seeding);
    assert!(seeded);
    assert!(!seeding);
    assert!(!take_seed_spawn(&mut seeding, seeded));
}
