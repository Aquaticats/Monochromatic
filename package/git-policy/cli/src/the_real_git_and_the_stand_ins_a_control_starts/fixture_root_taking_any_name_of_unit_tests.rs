//! What:
//!  Re-exports the unit-test wrapper for a fixture root that takes any name from the test-support package,
//!  with its controls beside it.
//! Why:
//!  The wrappers live in the test-support package and the controls stay with the program's tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from 'monochromatic-git-policy-test-fixtures/the-fixtures-a-git-policy-test-starts/fixture-root-taking-any-name-of-unit-tests';
//! ```

/// Whether this run may go on to make a fixture whose name is not valid UTF-8.
pub(crate) use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::*;

/// Controls for the wrapper above.
#[path = "fixture_root_taking_any_name_of_unit_tests_tests.rs"]
mod tests;
