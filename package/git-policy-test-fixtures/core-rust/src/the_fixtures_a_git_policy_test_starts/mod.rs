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
//! - `the_real_git_and_the_global_configuration_a_fixture_reads.rs`:
//!   the real Git executable and the global configuration file every fixture Git reads.
//! - `the_statements_of_the_run.rs`:
//!   reads the program's test switches from the environment and hands them to the test-folders library.
//! - `fixture_git_query_bounds.rs`:
//!   the bounds one real-Git query of a control is held to.
//! - `fixture_git_query_ending.rs`:
//!   what ended one bounded query and the seam a control places an ending in.
//! - `fixture_git_query_answer.rs`:
//!   what one bounded query answered.
//! - `fixture_git_pipes_read_beside_the_query.rs`:
//!   one pipe of a query read on a thread of its own.
//! - `fixture_git_bounded_query.rs`:
//!   the wait of one real-Git query under a bound this helper keeps.
//! - `fixture_git_commands_with_no_account_setting.rs`:
//!   the two ways a fixture starts real Git with none of the account's configuration.
//! - `fixture_git_commands.rs`:
//!   the module tree of the fixture Git commands.
//! - `fixture_repository_makers.rs`:
//!   the repository a fixture is given.
//! - `git_fixtures_shared_by_the_controls.rs`:
//!   the fixture folder and named home helpers and the module tree of real-Git commands and repository makers.
//! - `fixture_environment_naming_a_cache_place.rs`:
//!   the overlay and the cache and configuration homes a fixture's Git children receive.
//! - `making_a_named_pipe.rs`:
//!   making a named pipe for a control that reads or writes one.
//! - `copying_a_fixture_git.rs`:
//!   copying the host Git under a fixture folder.
//! - `running_a_future_on_the_test_runtime.rs`:
//!   waiting for one future on the process's shared test runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-fixtures-a-git-policy-test-starts/index.ts: one `export * from './file'` per module below.
//! ```
/// The real Git executable and the global configuration file every fixture Git reads.
pub mod the_real_git_and_the_global_configuration_a_fixture_reads;

/// Reads the program's test switches from the environment and hands them to the test-folders library.
pub mod the_statements_of_the_run;

/// The real Git executable and its global configuration,
/// the fixture folder helpers and the module tree of the
/// real-Git commands and repository makers.
pub mod git_fixtures_shared_by_the_controls;

/// The overlay and the cache and configuration homes a fixture's Git children receive.
pub mod fixture_environment_naming_a_cache_place;

/// Whether this run may make a fixture whose name is not UTF-8 under its own root.
pub mod fixture_root_taking_any_name_of_unit_tests;

/// Making a named pipe for a control that reads or writes one.
pub mod making_a_named_pipe;

/// Copying the host Git under a fixture folder.
pub mod copying_a_fixture_git;

/// Waiting for one future on the process's shared test runtime.
pub mod running_a_future_on_the_test_runtime;

/// One named pipe for a control that reads or writes one.
pub use making_a_named_pipe::make_fifo;

/// Copying the host Git under a fixture folder.
pub use copying_a_fixture_git::copy_git;

/// One future run to its end on the process's shared test runtime.
pub use running_a_future_on_the_test_runtime::await_it;
