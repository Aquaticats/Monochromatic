//! What:
//!  Re-exports the statements this program's test runs make about themselves from the test-support package.
//! Why:
//!  The binary controls include this file by path and the program's tests name this path,
//!  while the reader sits in the test-support package with the other fixtures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from 'monochromatic-git-policy-test-fixtures/the-fixtures-a-git-policy-test-starts/the-statements-of-the-run';
//! ```

/// The statements this program's test runs make about themselves,
/// read from this program's own environment.
pub(crate) use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::*;
