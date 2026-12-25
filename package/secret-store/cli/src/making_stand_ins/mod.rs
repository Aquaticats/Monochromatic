//! What:
//! Makes stand-ins and recognises them again.
//! A stand-in is a text that a program gets instead of a secret.
//! Why:
//! A program that never had the real value cannot give it away.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `programs_that_are_running.rs`
//! - `stand_ins.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './programs_that_are_running';
//! export * from './stand_ins';
//! ```

/// Tells whether the very program that a stand-in was made for still runs.
pub mod programs_that_are_running;

/// The text of a stand-in and the proof inside of it.
pub mod stand_ins;
