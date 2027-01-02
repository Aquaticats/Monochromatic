//! What:
//!     The exit statuses of a run and the sentences that go with them:
//!     a machine that is gone,
//!     a connection that was lost,
//!     a command that never started,
//!     and the lines about what a run kept.
//! Why:
//!     One `mvm run-commit` must give the same status and the same sentence
//!     as today's program for every way a run can end,
//!     and decide the same about starting again.
//!     Nothing here reads a file,
//!     starts a program,
//!     asks a clock or reads an
//!     environment variable;
//!     a caller hands in what it needs.
//!
//! It replaces these files of `package/mvm/cli/src/`:
//! `backend/run-commit/machine-gone.ts`,
//! `backend/run-commit/connection-lost.ts`,
//! `backend/run-commit/connection-gave-up.ts`,
//! `backend/run-commit/command-was-lost.ts`,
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
//! - `statuses.rs`:
//!   the exit status numbers a run ends with on its own.
//! - `machine_gone.rs`:
//!   why a machine is gone and its sentence.
//! - `connection_lost.rs`:
//!   what streaming one guest command line came to.
//! - `connection_gave_up.rs`:
//!   the gave-up and broke-off sentences.
//! - `command_was_lost.rs`:
//!   which statuses mean nothing is left to pull or save.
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
//! export * from './machine-gone.ts';
//! export * from './connection-lost.ts';
//! export * from './connection-gave-up.ts';
//! export * from './command-was-lost.ts';
//! export * from './command-not-started.ts';
//! export * from './no-machine-error.ts';
//! export * from './run-commit-refusal-message.ts';
//! export * from './starting-again-after-a-machine-was-lost.ts';
//! export * from './machine-may-still-stand.ts';
//! export * from './keep-machine-ask.ts';
//! export * from './run-commit-kept-template-line.ts';
//! ```

/// What:
///     Whether a status means nothing is left to pull or save.
/// Why:
///     Lost commands skip the pull and the template save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // command-was-lost.ts
/// ```
pub mod command_was_lost;
/// What:
///     The sentences for a connection that gave up or broke off.
/// Why:
///     Each sentence says whether the command may still run in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // connection-gave-up.ts
/// ```
pub mod connection_gave_up;
/// What:
///     What streaming one guest command line came to.
/// Why:
///     A transport failure is told apart from the command's own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // connection-lost.ts
/// ```
pub mod connection_lost;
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
///     Why a machine is gone and the sentence for it.
/// Why:
///     The gone sentence names the machine,
///     the provider and the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // machine-gone.ts
/// ```
pub mod machine_gone;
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
///     The exit status numbers a run can end with on its own.
/// Why:
///     Callers read the numbers to tell the ways a run ends apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // statuses.ts
/// ```
pub mod statuses;

/// What:
///     The command-was-lost question re-exported at the folder's face.
/// Why:
///     The guest phases ask it before pulling or saving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runCommitCommandWasLost } from './command-was-lost.ts';
/// ```
pub use command_was_lost::run_commit_command_was_lost;
/// What:
///     The gave-up sentences re-exported at the folder's face.
/// Why:
///     The streams that give up print them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { noRecordSentence, connectionLostSentence } from './connection-gave-up.ts';
/// ```
pub use connection_gave_up::{
    connection_broke_unanswered_sentence,
    connection_broke_while_running_sentence,
    connection_lost_sentence,
    no_record_sentence,
};
/// What:
///     The streamed-command outcome re-exported at the folder's face.
/// Why:
///     A provider port answers this outcome for one guest command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { guestCommandOutcomeOf, type GuestCommandOutcome } from './connection-lost.ts';
/// ```
pub use connection_lost::{
    GuestCommandOutcome,
    guest_command_outcome_of,
};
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
///     The gone reason and its sentence re-exported at the folder's face.
/// Why:
///     A stream outcome and a run core both name them here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runCommitMachineGoneSentence, type RunCommitMachineGoneReason } from './machine-gone.ts';
/// ```
pub use machine_gone::{
    RunCommitMachineGoneReason,
    run_commit_machine_gone_sentence,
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
/// What:
///     The status numbers re-exported at the folder's face.
/// Why:
///     A caller of this folder names one status without reaching into a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RUN_COMMIT_MACHINE_GONE_EXIT_STATUS } from './statuses.ts';
/// ```
pub use statuses::{
    CONNECTION_LOST_EXIT_STATUS,
    MACHINE_MAY_STILL_STAND_EXIT_STATUS,
    RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS,
    RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
    RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    RUN_COMMIT_NO_MACHINE_EXIT_STATUS,
    RUN_COMMIT_NO_RECORD_EXIT_STATUS,
};
