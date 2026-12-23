//! What:
//!     The state of the startup recent-refusal worker.
//! Why:
//!     The runtime thread starts that worker once and stays free for pipe answers while it runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeSeedSpawn(seeding: { value: boolean }, seeded: boolean): boolean
//! export function finishSeed(seeded: { value: boolean }, seeding: { value: boolean }): void
//! ```

/// What:
///     `take_seed_spawn` claims the one startup spawn when no seed result is present yet.
/// Why:
///     Each tick before the worker answers must not start a second slow Security log read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeSeedSpawn(seeding: boolean, seeded: boolean): boolean {
///   return !seeded && !seeding;
/// }
/// ```
pub fn take_seed_spawn(
    seeding: &mut bool,
    seeded: bool,
) -> bool {
    if seeded || *seeding {
        // `false` says a worker already runs or the seed is already done.
        return false;
    }
    *seeding = true;
    return true;
}

/// What:
///     `finish_seed` marks the recent-refusal worker done whether it read or failed.
/// Why:
///     A finished worker frees the slot and the seeded flag records what is known now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishSeed(seeded: boolean, seeding: boolean): void {
///   seeding = false;
///   seeded = true;
/// }
/// ```
pub fn finish_seed(
    seeded: &mut bool,
    seeding: &mut bool,
) {
    *seeding = false;
    *seeded = true;
}

/// What:
///     `mod tests` declares the startup worker controls.
/// Why:
///     The spawn and finish rules are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `startup_seed_state_tests.rs` beside `startup_seed_state.rs`.
/// ```
#[cfg(test)]
#[path = "startup_seed_state_tests.rs"]
mod tests;
