//! What:
//!  The fixtures the tests of the Git policy program start:
//!  the statements a test run reads from its environment and hands to the test-folders library,
//!  the disposable folders and named home directories a control writes in,
//!  the isolated environment its Git children receive,
//!  and the real Git commands and repositories a control measures against.
//! Why:
//!  These fixtures name the program's own switches and the real Git it measures,
//!  so they belong in no library a released program links,
//!  and the tests of the program's bottom folders may name them without naming the program's own helper folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './the-fixtures-a-git-policy-test-starts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The fixtures a test of the Git policy program starts.
pub mod the_fixtures_a_git_policy_test_starts;
