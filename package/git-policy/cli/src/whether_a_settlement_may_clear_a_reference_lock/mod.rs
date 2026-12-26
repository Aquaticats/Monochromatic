//! Whether a held commit's settlement may clear a reference lock.
//! Why:
//!  The settlement,
//! the landing's entry points,
//! the service's waits and the merge isolation all name this choice,
//!  so it lives in a folder of its own below them.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `clearing.rs`:
//!   the choice of whether a settlement may clear a proven stale reference lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // whether_a_settlement_may_clear_a_reference_lock/index.ts: one `export * from './file'` per module below.
//! ```
/// The choice of whether a settlement may clear a proven stale reference lock.
pub mod clearing;
