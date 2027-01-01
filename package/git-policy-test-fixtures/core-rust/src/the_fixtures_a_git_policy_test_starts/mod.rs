//! What:
//!  The statements a test run reads from its environment,
//!  the disposable folders and named homes a control uses,
//!  the isolated environment of its Git children,
//!  and the real Git commands and repositories it starts.
//! Why:
//!  A test of the Git policy program needs all of them,
//!  and none may stand in a helper folder of the program itself
//!  or in a library that names no part of any program.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_statements_of_the_run.rs`:
//!   reads the program's test switches from the environment and hands them to the test-folders library.
//! - `fixture_environment_naming_a_cache_place.rs`:
//!   the overlay and the cache and configuration homes a fixture's Git children receive.
//! - `fixture_root_taking_any_name_of_unit_tests.rs`:
//!   whether this run may make a fixture whose name is not UTF-8 under its own root.
//! - `git_fixtures_shared_by_the_controls.rs`:
//!   the real Git executable and its global configuration,
//!   the fixture folder helpers and the module tree of the
//!   real-Git commands and repository makers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-fixtures-a-git-policy-test-starts/index.ts: one `export * from './file'` per module below.
//! ```
/// Reads the program's test switches from the environment and hands them to the test-folders library.
pub mod the_statements_of_the_run;

/// The overlay and the cache and configuration homes a fixture's Git children receive.
pub mod fixture_environment_naming_a_cache_place;

/// Whether this run may make a fixture whose name is not UTF-8 under its own root.
#[cfg(target_os = "linux")]
pub mod fixture_root_taking_any_name_of_unit_tests;

/// The real Git executable and its global configuration,
/// the fixture folder helpers and the module tree of the
/// real-Git commands and repository makers.
pub mod git_fixtures_shared_by_the_controls;
