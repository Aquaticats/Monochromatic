//! What:
//!  Re-exports the fixture overlay and its cache and configuration homes from the test-support package.
//! Why:
//!  The program's tests keep the path this module stood at while the helpers live in the test-support package.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from 'monochromatic-git-policy-test-fixtures/the-fixtures-a-git-policy-test-starts/fixture-environment-naming-a-cache-place';
//! ```

/// The overlay and the cache and configuration homes a fixture's Git children receive.
pub(crate) use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::*;
