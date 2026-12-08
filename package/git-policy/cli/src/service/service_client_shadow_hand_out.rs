//! What:
//!  The question a commit asks its service before it builds anything:
//!  has a finished shadow been drawn ahead of me,
//!  and where is it.
//! Why:
//!  The owner chose the service to rename a pool member into place ahead of a commit
//!  (`doc/planning/git-policy-cli-shadow-pool-claim-rename-options.md`,
//!  "The design the owner's decision made"),
//!  and what a commit pays for that is one question on a connection of its own.
//!  The whole exchange is bounded by `DRAWN_ANSWER_DEADLINE`,
//!  which the record's measured answers make a hundred and fifty times the largest one seen,
//!  and every way it can end is the same for the commit:
//!  a socket nobody listens on,
//!  a service that does not answer,
//!  a stock that is empty,
//!  and an answer that names a tree this invocation cannot use
//!  all leave the commit to take the pool's member or make its own creation,
//!  which is what it did before the pool existed.
//!  Nothing here says anything on the terminal:
//!  a commit that fell back is slower for a reason the person cannot act on,
//!  and the record of its build names the stretches that were slow.
//!
//!  The ask itself stands with the shadow it asks for,
//!  in `shadow/shadow_create.rs`,
//!  because a commit that takes a finished tree is the only reader it has.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const deadline = 250; // DRAWN_ANSWER_DEADLINE, the span one ask has
//! ```

/// The span of one ask,
/// which its deadline is written in.
use std::time::Duration;

/// The span one ask has,
/// from the connection to the last byte of the answer.
/// Measured:
///  a stand-in service answered the question this replaces in 0.043 ms at the median,
///  0.069 ms at the ninetieth percentile,
///  0.135 ms at the ninety-ninth and 1.684 ms at the largest of 3,000 round trips
///  (`doc/planning/git-policy-cli-shadow-pool-claim-rename-options.md`,
///  "A.
/// The service hands a drawn tree out"),
///  so this is a hundred and fifty times the largest answer seen:
///  it covers a stalled listing or a busy service and stays far inside the owner's five seconds,
///  and a commit that waits past it takes today's path rather than waiting for an answer that is not coming.
pub const DRAWN_ANSWER_DEADLINE: Duration = Duration::from_millis(250);

/// The ask is controlled in the test module.
#[cfg(test)]
#[path = "service_client_shadow_hand_out_tests.rs"]
mod tests;
