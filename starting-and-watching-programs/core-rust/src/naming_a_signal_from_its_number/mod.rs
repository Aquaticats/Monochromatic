//! What:
//!  Names a signal from its number,
//!  the way Node's child process reports `signalCode`.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `signal_name.rs`:
//!   The name of one signal number,
//!   or nothing when the number names no signal this library knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // naming_a_signal_from_its_number/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The name of one signal number,
/// or nothing when the number names no signal this library knows.
pub mod signal_name;

//endregion The files of this folder
