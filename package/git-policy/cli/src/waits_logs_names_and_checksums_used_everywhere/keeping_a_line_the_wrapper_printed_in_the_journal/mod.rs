//! Sends the line a command printed once to the systemd journal as one entry that names the facts its caller states,
//! as a datagram sent without waiting,
//! so the line is findable after the command ends and never fails the command.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `client_journal.rs`:
//!   one entry from the wrapper a person ran to the journal,
//!   sent without waiting.
//! - `a_line_a_command_printed_once_kept_in_the_journal.rs`:
//!   one printed line sent as one journal entry,
//!   with the facts its caller states,
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_a_line_the_wrapper_printed_in_the_journal/index.ts: one `export * from './file'` per module below.
//! ```
/// One printed line sent as one journal entry,
/// so what a command said once is findable after its terminal is gone.
pub mod a_line_a_command_printed_once_kept_in_the_journal;

/// One entry from the wrapper a person ran to the journal,
/// sent without waiting.
#[cfg(target_os = "linux")]
pub mod client_journal;
