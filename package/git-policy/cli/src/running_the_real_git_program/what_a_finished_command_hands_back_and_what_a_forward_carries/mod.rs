//! Holds what one command hands back when it runs:
//! the exit status and the bytes of each stream of a command that only finishes,
//! how a run the wrapper handed to Git ended,
//! the facts a forward that stays alive around Git carries,
//! and how that forward ended.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_finished_command.rs`:
//!   what a command hands back when it runs:
//!   the status and the streams of one that only finishes,
//!   how a forwarded run ended,
//!   the facts a forward that stays alive around Git carries,
//!   and how it ended.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_a_finished_command_hands_back_and_what_a_forward_carries/index.ts: one `export * from './file'` per module below.
//! ```
/// What a command hands back when it runs:
/// the status and the streams of one that only finishes,
/// how a forwarded run ended,
/// the facts a forward that stays alive around Git carries,
/// and how it ended.
pub mod a_finished_command;
