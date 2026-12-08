//! Starts children, relays signals and keeps their output in files.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `shown_so_it_cannot_rewrite_the_line.rs`:
//!   a name another program chose,
//!   shown so that no byte of it can move a terminal's cursor,
//!   end the line or speak as this program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting_programs_catching_signals_and_keeping_their_output/index.ts: one `export * from './file'` per module below.
//! ```
/// A name another program chose,
/// shown so that no byte of it can move a terminal's cursor,
/// end the line or speak as this program.
pub mod shown_so_it_cannot_rewrite_the_line;
