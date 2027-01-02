//! What:
//!     What one `mvm run-commit` decides and says for itself:
//!     a kept machine and its ask,
//!     what a run kept,
//!     the refusal to rent and the decision to start again.
//! Why:
//!     One `mvm run-commit` must decide the same about starting again
//!     and print the same lines as today's program.
//!     What both `mvm` and this program say about a command and its machine
//!     stands in `monochromatic-mvm-command-and-machine`.
//!     Nothing here reads a file,
//!     starts a program,
//!     asks a clock or reads an
//!     environment variable;
//!     a caller hands in what it needs.
//!
//! It replaces these files of `package/mvm/cli/src/`:
//! `backend/run-commit/command-not-started.ts`,
//! `backend/run-commit/no-machine-error.ts`,
//! `backend/run-commit/run-commit-refusal-message.ts`,
//! `backend/run-commit/starting-again-after-a-machine-was-lost.ts`,
//! `machine-may-still-stand.ts`,
//! `backend/run-commit/keep-machine-ask.ts` and
//! `backend/run-commit/run-commit-kept-template-line.ts`.
//! Piece 5 of the plan.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `no_machine_error.rs`:
//!   the refusal that no machine could be rented.
//! - `run_commit_refusal_message.rs`:
//!   the no-offer and exhausted messages.
//! - `starting_again_after_a_machine_was_lost.rs`:
//!   starting again after a loss.
//! - `machine_may_still_stand.rs`:
//!   the may-still-stand sentence.
//! - `keep_machine_ask.rs`:
//!   the kept-machine ask and its first difference.
//! - `kept_template_lines.rs`:
//!   the start and end lines about what was kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './no-machine-error.ts';
//! export * from './run-commit-refusal-message.ts';
//! export * from './starting-again-after-a-machine-was-lost.ts';
//! export * from './machine-may-still-stand.ts';
//! export * from './keep-machine-ask.ts';
//! export * from './run-commit-kept-template-line.ts';
//! ```

/// What:
///     The ask of one kept-machine call and its first difference.
/// Why:
///     A kept machine is taken only for the same ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // keep-machine-ask.ts
/// ```
pub mod keep_machine_ask;
/// What:
///     The start and end lines about what a run kept.
/// Why:
///     A person reads what the next run starts from and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // run-commit-kept-template-line.ts
/// ```
pub mod kept_template_lines;
/// What:
///     The sentence for a machine that may still stand.
/// Why:
///     A person needs the label and the commands that end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // machine-may-still-stand.ts
/// ```
pub mod machine_may_still_stand;
/// What:
///     The error that no machine could be rented.
/// Why:
///     The failure report ends such a run with status `120`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no-machine-error.ts
/// ```
pub mod no_machine_error;
/// What:
///     The messages when no provider offer can run a job.
/// Why:
///     Each message names every refusal and passover,
///     in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // run-commit-refusal-message.ts
/// ```
pub mod run_commit_refusal_message;
/// What:
///     Deciding about starting again after a machine was lost.
/// Why:
///     Spot losses are counted before a run must leave spot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // starting-again-after-a-machine-was-lost.ts
/// ```
pub mod starting_again_after_a_machine_was_lost;

/// What:
///     The kept-machine ask re-exported at the folder's face.
/// Why:
///     A kept-machine call builds and compares asks here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { keepMachineAskOf, keepMachineAskDifferenceOf } from './keep-machine-ask.ts';
/// ```
pub use keep_machine_ask::{
    KeepMachineAsk,
    KeepMachineAskDefaults,
    KeepMachineCall,
    NeedReasons,
    keep_machine_ask_difference_of,
    keep_machine_ask_of,
};
/// What:
///     The kept-template lines re-exported at the folder's face.
/// Why:
///     A run prints them at its start and at its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runCommitStartLine, runCommitEndLine } from './run-commit-kept-template-line.ts';
/// ```
pub use kept_template_lines::{
    KeptTemplateWords,
    RunCommitTemplateState,
    run_commit_end_line,
    run_commit_start_line,
};
/// What:
///     The may-still-stand sentence re-exported at the folder's face.
/// Why:
///     A failed destroy prints it on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { machineMayStillStandSentence } from './machine-may-still-stand.ts';
/// ```
pub use machine_may_still_stand::machine_may_still_stand_sentence;
/// What:
///     The command-not-started status re-exported for this crate's scripts.
/// Why:
///     The shared crate names the fate,
///     and the guest scripts here read its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS } from './command-not-started.ts';
/// ```
pub use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS;
/// What:
///     The no-machine error re-exported at the folder's face.
/// Why:
///     The failure report tells it apart by type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RunCommitNoMachineError } from './no-machine-error.ts';
/// ```
pub use no_machine_error::RunCommitNoMachineError;
/// What:
///     The refusal messages re-exported at the folder's face.
/// Why:
///     The attempt chooser throws them when no offer can run the job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { NEEDS_VM_HINT, runCommitNoOfferMessage, runCommitExhaustedMessage } from './run-commit-refusal-message.ts';
/// ```
pub use run_commit_refusal_message::{
    NEEDS_VM_HINT,
    run_commit_exhausted_message,
    run_commit_no_offer_message,
};
/// What:
///     The starting-again decision re-exported at the folder's face.
/// Why:
///     The run core asks it after a machine was taken away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { providerTookTheMachine, startsAgainAfterALoss } from './starting-again-after-a-machine-was-lost.ts';
/// ```
pub use starting_again_after_a_machine_was_lost::{
    LOSSES_BEFORE_NO_SPOT,
    LostMachine,
    provider_took_the_machine,
    starts_again_after_a_loss,
};
