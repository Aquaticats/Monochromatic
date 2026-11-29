//! What:
//!  What the top level does next:
//!  the value a step hands up,
//!  how a command it handed up is run,
//!  and the one loop that runs it.
//! Why:
//!  Two parts of the program used to plan and run another invocation inside their own frame:
//!  the push of an integrated race
//!  (`the_stacking_of_a_failed_push.rs`)
//!  and the finish of a stopped operation
//!  (`merge_second_pass_finish_step.rs`).
//!  Both answer with the command they need run,
//!  and this folder is the one place that runs a command a part of the program asked for,
//!  so the wrapper still never starts itself
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `what_a_step_answers.rs`:
//!   the step the loop drives,
//!   what it answers,
//!   the two ways a command it hands up is run,
//!   and the depth of the finishes a run has entered.
//! - `running_the_action.rs`:
//!   the action one invocation planned, performed:
//!   become Git,
//!   run Git as a child,
//!   hand a step up,
//!   or write a report and end.
//! - `running_an_invocation.rs`:
//!   one invocation from a command's own start through its planning to its action.
//! - `the_loop.rs`:
//!   the loop itself,
//!   with the stack a handed-up command that stops and hands one up needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // whatTheTopLevelDoesNext/index.ts: one `export * from './file'` per module below.
//! ```

/// What a step answers the loop with,
/// and how a command it hands up is run.
pub(crate) mod what_a_step_answers;

/// The action one invocation planned, performed.
pub(crate) mod running_the_action;

/// One invocation from a command's own start through its planning to its action.
pub(crate) mod running_an_invocation;

/// The loop itself, the stack a handed-up command needs,
/// and the one entry the executable calls.
pub(crate) mod the_loop;
