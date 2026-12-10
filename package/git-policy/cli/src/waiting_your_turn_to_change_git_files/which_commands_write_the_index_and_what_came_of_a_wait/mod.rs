//! Answers whether a typed Git command writes the real index,
//! which is why it takes the landing lock,
//! and keeps the record of what came of one wait for any program's hold on the index lock.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_wait_outcome.rs`:
//!   what came of one wait:
//!   not held,
//!   released,
//!   a gone owner,
//!   the ceiling,
//!   or another command's holder.
//! - `does_a_command_write_the_index.rs`:
//!   index-writer classification and the commands that coordinate with a landing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // which_commands_write_the_index_and_what_came_of_a_wait/index.ts: one `export * from './file'` per module below.
//! ```
/// Index-writer classification and the commands that coordinate with a landing.
pub mod does_a_command_write_the_index;

/// What came of one wait:
///  not held,
///  released,
///  a gone owner,
///  the ceiling,
///  or another command's holder.
pub mod index_wait_outcome;
