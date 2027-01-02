//! What:
//!     Which exit statuses mean the command did not finish because its machine
//!     or its connection was lost.
//! Why:
//!     Nothing is left to pull or save for such a run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // command-was-lost.ts: runCommitCommandWasLost
//! ```

/// Import the three statuses that name a lost machine or connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS, RUN_COMMIT_NO_RECORD_EXIT_STATUS } from './connection-gave-up.ts';
/// import { RUN_COMMIT_MACHINE_GONE_EXIT_STATUS } from './machine-gone.ts';
/// ```
use super::statuses::{
    RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
    RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    RUN_COMMIT_NO_RECORD_EXIT_STATUS,
};

/// What:
///     Whether a command status means the machine or connection was lost.
/// Why:
///     A lost command leaves no result to read or template to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitCommandWasLost(exitCode: number): boolean
/// ```
pub fn run_commit_command_was_lost(exit_code: i32) -> bool {
    return exit_code == RUN_COMMIT_MACHINE_GONE_EXIT_STATUS
        || exit_code == RUN_COMMIT_NO_RECORD_EXIT_STATUS
        || exit_code == RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS;
}
