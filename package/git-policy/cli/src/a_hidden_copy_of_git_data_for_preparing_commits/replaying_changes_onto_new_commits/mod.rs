//! Re-applies prepared changes onto commits that landed in the meantime.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `replay_capture_order.rs`:
//!   replay:
//!   capture order over the landed first-parent history and the per-path decision (`replay_capture_order`).
//! - `replay_patch.rs`:
//!   replay:
//!   the unified-diff parser of subsumption (`replay_patch`).
//! - `replay_containment.rs`:
//!   replay:
//!   the one-sided extension of subsumption over zero-context hunks (`replay_containment`).
//! - `replay_reverse_apply.rs`:
//!   replay:
//!   the exact strict reverse check of subsumption (`replay_reverse_apply`).
//! - `replay_merge.rs`:
//!   replay:
//!   the merge tree,
//!   the first conflicting landed commit,
//!   and the replayed commit rebuild (`replay_merge`).
//! - `replay_shadow.rs`:
//!   replay:
//!   the shadow-repository Git runner that every replay step uses (`replay_shadow`).
//! - `replay_shared_paths.rs`:
//!   replay:
//!   shared paths of the landed history and the prepared commit,
//!   with their three entries (`replay_shared_paths`).
//! - `replay_subsumption_text.rs`:
//!   replay:
//!   the text half of subsumption over index-named blobs and hunks (`replay_subsumption_text`).
//! - `replay_subsumption.rs`:
//!   replay:
//!   subsumption rules and the synthetic merge base (`replay_subsumption`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replaying_changes_onto_new_commits/index.ts: one `export * from './file'` per module below.
//! ```
/// Replay:
/// the unified-diff parser of subsumption (`replay_patch`).
pub mod replay_patch;

/// Replay:
/// the exact strict reverse check of subsumption (`replay_reverse_apply`).
pub mod replay_reverse_apply;

/// Replay:
/// the one-sided extension of subsumption over zero-context hunks (`replay_containment`).
pub mod replay_containment;

/// Replay:
/// capture order over the landed first-parent history and the per-path decision (`replay_capture_order`).
pub mod replay_capture_order;

/// Replay:
/// the shadow-repository Git runner that every replay step uses (`replay_shadow`).
pub mod replay_shadow;

/// Replay:
/// shared paths of the landed history and the prepared commit,
/// with their three entries (`replay_shared_paths`).
pub mod replay_shared_paths;

/// Replay:
/// the text half of subsumption over index-named blobs and hunks (`replay_subsumption_text`).
pub mod replay_subsumption_text;

/// Replay:
/// subsumption rules and the synthetic merge base (`replay_subsumption`).
pub mod replay_subsumption;

/// Replay:
/// the merge tree,
/// the first conflicting landed commit,
/// and the replayed commit rebuild (`replay_merge`).
pub mod replay_merge;
