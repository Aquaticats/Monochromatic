//! The two limits of the folder that keeps copies of what a command throws away,
//! the days and bytes a copy may reach before it goes,
//! their defaults,
//! and the reading of a size such as 256m.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `discarded_prune_limits.rs`:
//!   the two limits of the folder of saved copies,
//!   their defaults and the reading of a size such as `256m`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_limits_of_the_saved_copies/index.ts: one `export * from './file'` per module below.
//! ```
/// The two limits of the folder of saved copies,
/// their defaults and the reading of a size such as `256m`.
pub mod discarded_prune_limits;
