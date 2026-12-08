//! Sends log entries to the systemd journal over its native socket.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `journal_entry_from_the_wrapper.rs`:
//!   one entry from the wrapper a person ran to the journal,
//!   sent without waiting.
//! - `journald_native_the_bounds_of_one_entry.rs`:
//!   the most characters of a message,
//!   of a field value and of a field name.
//! - `journald_native_the_fields_of_one_entry.rs`:
//!   the fields of one entry,
//!   written as the protocol carries them.
//! - `journald_native_the_sink.rs`:
//!   where the entries of one process go,
//!   decided once.
//! - `journald_native_the_stream_writer.rs`:
//!   a write to the stream that never waits for room.
//! - `journald_native_the_words_of_one_entry.rs`:
//!   how serious an entry is,
//!   and the text of one entry cut and made one line.
//! - `a_line_a_command_printed_once_kept_in_the_journal.rs`:
//!   one printed line sent as one journal entry,
//!   with the facts its caller states,
//! - `journald_native_where_an_entry_goes.rs`:
//!   whether standard error is the journal,
//!   and the address a datagram is sent to.
//! - `where_journal_entries_are_sent.rs`:
//!   the address native journal entries are sent to.
//! - `writing_to_the_system_journal.rs`:
//!   the native journal protocol and the standard error fallback the service's entries go through.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sending_log_entries_to_the_system_journal/index.ts: one `export * from './file'` per module below.
//! ```
/// One printed line sent as one journal entry,
/// so what a command said once is findable after its terminal is gone.
pub mod a_line_a_command_printed_once_kept_in_the_journal;

/// The bounds one native journal entry is held to.
pub mod journald_native_the_bounds_of_one_entry;

/// How serious an entry is,
/// and the text of one entry cut and made one line.
pub mod journald_native_the_words_of_one_entry;

/// The fields of one entry,
/// written as the protocol carries them.
pub mod journald_native_the_fields_of_one_entry;

/// Whether standard error is the journal,
/// and the address a datagram is sent to.
pub mod journald_native_where_an_entry_goes;

/// Where the entries of one process go,
/// decided once.
pub mod journald_native_the_sink;

/// A write to the journal's stream that never waits for room.
pub mod journald_native_the_stream_writer;

/// The native journal protocol and the standard error fallback the service's entries go through.
pub mod writing_to_the_system_journal;

/// The address native journal entries are sent to.
pub mod where_journal_entries_are_sent;

/// One entry from the wrapper a person ran to the journal,
/// sent without waiting.
#[cfg(target_os = "linux")]
pub mod journal_entry_from_the_wrapper;
