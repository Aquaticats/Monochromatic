//! What:
//!  Starts a child again when the kernel refuses it for lack of processes,
//!  and keeps what a child writes in two anonymous files,
//!  so that output outlives the command that started the child and no reader has to wait for it.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `output_capture.rs`:
//!   A file of this library.
//! - `start_retry.rs`:
//!   A file of this library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a_start_that_is_tried_again_and_output_that_outlives_the_command/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// A file of this library.
pub mod output_capture;

/// A file of this library.
pub mod start_retry;

//endregion The files of this folder
