//! What:
//!  The exit status of a usage,
//!  configuration or wrapper failure that kept Git from running.
//! Why:
//!  The wrapper's contract reserves one status for these,
//!  distinct from a policy finding and from a command's own status,
//!  and the commands that end in one are spread over the whole crate:
//!  a value every folder names belongs with the small shared building blocks
//!  (`doc/planning/cli-git-source-layout.md`,
//!  "Small helpers to the basic tools").
//!  Until the crate split's round 4 it lived beside `what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in`,
//!  which made three folders name the one that decides what a command ends in
//!  (`doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
//!  question 2).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ENGINE_FAILURE_EXIT_CODE = 2;
//! ```

/// What:
///  Exit code for a usage,
///  configuration or wrapper failure that kept Git from running.
///  `i32` is a signed 32-bit integer,
///  the type of a process exit status;
///  its unsigned sibling `u32` cannot hold the status a signal leaves.
/// Why:
///   The wrapper's contract reserves 2 for these,
///  distinct from 1 for policy findings,
///  so one value says it wherever a command ends in a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENGINE_FAILURE_EXIT_CODE = 2;
/// ```
pub const ENGINE_FAILURE_EXIT_CODE: i32 = 2;
