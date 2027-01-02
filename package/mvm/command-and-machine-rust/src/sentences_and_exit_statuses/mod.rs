//! What:
//!     What became of a command and its machine:
//!     the run's own statuses,
//!     why a machine is gone,
//!     a lost connection and the sentences that go with them.
//! Why:
//!     Both `mvm/cli-rust` and `package/run-commit/core-rust` must give the same status and sentence
//!     as today's program for every way a command or its machine can end.
//!     Nothing here reads a file,
//!     starts a program,
//!     asks a clock or reads an environment variable;
//!     a caller hands in what it needs.
//!
//! It replaces these files of `package/mvm/cli/src/`:
//! `backend/run-commit/machine-gone.ts`,
//! `backend/run-commit/connection-lost.ts`,
//! `backend/run-commit/connection-gave-up.ts`,
//! `backend/run-commit/command-was-lost.ts` and
//! the fate statuses of `statuses.ts`.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `statuses.rs`:
//!   the status numbers naming a command's or machine's fate.
//! - `machine_gone.rs`:
//!   why a machine is gone and its sentence.
//! - `connection_lost.rs`:
//!   what streaming one guest command line came to.
//! - `connection_gave_up.rs`:
//!   the gave-up and broke-off sentences.
//! - `command_was_lost.rs`:
//!   which statuses mean nothing is left to pull or save.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './machine-gone.ts';
//! export * from './connection-lost.ts';
//! export * from './connection-gave-up.ts';
//! export * from './command-was-lost.ts';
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
///     The status numbers naming a command's or machine's fate.
/// Why:
///     Callers read them to tell the ways a command or machine ends apart.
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
