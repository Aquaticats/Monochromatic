//! Decides from the ref files,
//! with no Git process,
//! whether one of the names a merge,
//! a rebase,
//! a cherry-pick or a revert leaves behind may be there,
//! and leaves the name to Git whenever it cannot prove it absent.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `sequencer_marker.rs`:
//!   proof,
//!   without a Git process,
//!   that a sequencer marker names nothing on the files ref storage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deciding_without_git_whether_a_marker_name_may_exist/index.ts: one `export * from './file'` per module below.
//! ```
/// Proof,
/// without a Git process,
/// that a sequencer marker names nothing on the files ref storage.
pub mod sequencer_marker;
