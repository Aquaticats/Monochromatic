//! What:
//!  The marker a push carries when it is the push of an integrated merge.
//! Why:
//!  Several sessions push to one branch all day;
//! a push rejected because the remote moved cannot succeed again,
//!  and the wrapper merges what landed and pushes the merge again
//!  through the same push gates
//! (`the_stacking_of_a_failed_push.rs`).
//!  That second push carries this marker,
//!  so the policies that gate it read the integrated result
//!  and it is never integrated and pushed again.
//!  The marker is set in the planned environment only,
//! never in the process environment,
//! so nothing the person runs afterwards sees it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const CLI_GIT_STACKED_PUSH = 'CLI_GIT_STACKED_PUSH';
//! ```

/// The environment variable the stacked push carries so that it is never stacked again.
pub const STACKED_PUSH_MARKER: &str = "CLI_GIT_STACKED_PUSH";
