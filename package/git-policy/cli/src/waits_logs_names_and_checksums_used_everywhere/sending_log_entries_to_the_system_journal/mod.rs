//! Sends log entries to the systemd journal over its native socket.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_line_a_command_printed_once_kept_in_the_journal.rs`:
//!   one printed line sent as one journal entry,
//!   with the facts its caller states,
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sending_log_entries_to_the_system_journal/index.ts: one `export * from './file'` per module below.
//! ```
/// One printed line sent as one journal entry,
/// so what a command said once is findable after its terminal is gone.
pub mod a_line_a_command_printed_once_kept_in_the_journal;
