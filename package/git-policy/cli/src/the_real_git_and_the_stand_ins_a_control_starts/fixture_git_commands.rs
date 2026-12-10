//! What:
//!  The ways the controls start real Git in a fixture:
//! one that answers its output,
//! one that requires it to have succeeded,
//! and one that keeps a bound on the query and answers,
//!  for the last status the wait returned,
//! whether that status was the signal this helper sends at the bound.
//! Why:
//!  Every control that needs a repository,
//!  a commit or an answer from Git starts it the same way,
//! with no system or global
//!  configuration and a fixed identity,
//!  so nothing of the account's own configuration reaches a fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! spawnSync(REAL_GIT, args, { cwd, env: { PATH: '/usr/bin:/bin', GIT_CONFIG_NOSYSTEM: '1', ... } })
//! ```
//!
//! The parts of this module,
//! each using only the parts listed before it:
//!
//! - `fixture_git_query_bounds.rs`:
//!   every bound one of these queries is held to,
//!   beside the measurement that sizes it.
//! - `fixture_git_commands_with_no_account_setting.rs`:
//!   the two ways a fixture starts real Git,
//!   with none of the account's configuration.
//! - `fixture_git_query_ending.rs`:
//!   what ended a query,
//!   and the seam a control places an ending in.
//! - `fixture_git_query_answer.rs`:
//!   what one bounded query answered.
//! - `fixture_git_pipes_read_beside_the_query.rs`:
//!   one pipe of a query read on a thread of its own,
//!   and the kernel's answer about it.
//! - `fixture_git_bounded_query.rs`:
//!   the wait itself,
//!   under a bound this helper keeps.

/// What:
///  Every bound one of these queries is held to,
///  beside the measurement or the bound of this crate that sizes it.
/// Why:
///  The wait below reads all of them,
/// and a control reads the ones its own assertion is measured against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FIXTURE_GIT_BOUND, PIPE_GRACE } from './fixture_git_query_bounds'
/// ```
#[path = "fixture_git_query_bounds.rs"]
pub(crate) mod query_bounds;

/// What:
///  The two ways a fixture starts real Git:
///  one that answers its output and one that requires success.
/// Why:
///  Many controls need a repository or a commit and nothing of the account's configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { git, gitOutput } from './fixture_git_commands_with_no_account_setting'
/// ```
#[path = "fixture_git_commands_with_no_account_setting.rs"]
pub(crate) mod with_no_account_setting;

/// What:
///  What ended one bounded query,
///  and the seam a control arms to place an ending before the bound's signal.
/// Why:
///  A caller answers each ending with its own sentence,
/// so the ending it reads has to be the last status the wait returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QueryEnding, armTheEndingSeam } from './fixture_git_query_ending'
/// ```
#[path = "fixture_git_query_ending.rs"]
pub(crate) mod query_ending;

/// What:
///  What one bounded query answered:
///  its status and bytes,
/// its ending,
/// and what a descendant still holds.
/// Why:
///  A caller and a control both read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QueryAnswer } from './fixture_git_query_answer'
/// ```
#[path = "fixture_git_query_answer.rs"]
pub(crate) mod query_answer;

/// What:
///  One pipe of a query,
/// read on a thread of its own,
///  and the kernel's own answer about that pipe.
/// Why:
///  A pipe a descendant holds must not hold the answer past its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { draining, hasEndedWithin, theReaderHandedOverWhatItRead } from './fixture_git_pipes_read_beside_the_query'
/// ```
#[path = "fixture_git_pipes_read_beside_the_query.rs"]
mod pipes_read_beside_the_query;

/// What:
///  The one bounded query itself:
///  it starts the query in a group of its own,
///  watches the clock,
///  and at the bound ends that group and reaps the query.
/// Why:
///  The bound is this helper's own promise,
/// so this helper keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { realGitWithin } from './fixture_git_bounded_query'
/// ```
#[path = "fixture_git_bounded_query.rs"]
pub(crate) mod bounded_query;
/// What:
///  How long a query this helper killed may take to be reaped.
/// Why:
///  The controls that place an ending inside the bound's window read it.
#[cfg(test)]
use query_bounds::REAPING;

/// The controls of the bounded query above.
#[cfg(test)]
#[path = "fixture_git_commands_tests.rs"]
mod tests;
