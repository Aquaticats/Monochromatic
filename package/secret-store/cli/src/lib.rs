//! What:
//! The library behind the `secret` program.
//! Why:
//! Kept apart from `main.rs`,
//! so tests can call each step without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export {};
//! ```
