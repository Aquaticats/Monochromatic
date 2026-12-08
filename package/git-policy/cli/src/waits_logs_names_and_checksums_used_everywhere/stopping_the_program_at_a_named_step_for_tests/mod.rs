//! Lets a test stop or pause the program at a named step by setting an environment variable.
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
//! // stopping_the_program_at_a_named_step_for_tests/index.ts: one `export * from './file'` per module below.
//! ```
/// The one read of every test-only switch,
/// which a build the release ships holds not at all.
pub mod test_only_switches;
