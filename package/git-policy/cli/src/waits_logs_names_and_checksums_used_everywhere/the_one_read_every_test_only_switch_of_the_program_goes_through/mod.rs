//! Takes a test-only variable from this process's environment or from an environment a caller already holds,
//! and answers nothing at all in a build without the feature,
//! so a released program holds no read of one.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `test_only_switches.rs`:
//!   the one read of every test-only switch,
//!   which a build the release ships holds not at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_one_read_every_test_only_switch_of_the_program_goes_through/index.ts: one `export * from './file'` per module below.
//! ```
/// The one read of every test-only switch,
/// which a build the release ships holds not at all.
pub mod test_only_switches;
