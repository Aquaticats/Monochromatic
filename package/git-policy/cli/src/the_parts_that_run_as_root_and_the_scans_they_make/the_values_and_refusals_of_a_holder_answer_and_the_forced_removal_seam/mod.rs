//! Holds what one holder scan's answer names,
//! a mount's id,
//! root and mount point,
//! the namespace that holds the clone and every read the scan could not complete,
//! the budget and the read position the answer's reader spends,
//! the refusals that answer a file which is not that answer,
//! and the seam a forced removal hands the holders its own scan saw over.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_mounts.rs`:
//!   one mount of the dataset as a report names it.
//! - `holder_scan_detail_budget.rs`:
//!   the findings one scan may still list.
//! - `holder_scan_refusals.rs`:
//!   why a text is not a result.
//! - `holder_scan_parse_cursor.rs`:
//!   the place the next line is expected at and the canonical decimal count a value carries.
//! - `incomplete_reads.rs`:
//!   every read the scan could not complete and what each cause means.
//! - `namespace_holder.rs`:
//!   one namespace and the mounts of the dataset it holds.
//! - `the_holders_a_forced_removal_hands_over.rs`:
//!   the seam a removal carrying two forces hands the holders its own scan saw over through:
//!   one holder as the scan named it,
//!   the question one scan asks,
//!   what the arm did,
//!   and the refusal a person reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam/index.ts: one `export * from './file'` per module below.
//! ```
/// The seam a forced removal hands the holders its own scan saw over through:
/// one holder as the scan named it,
/// the question one scan asks,
/// what the arm did and the refusal a person reads.
pub mod the_holders_a_forced_removal_hands_over;

/// One mount of the dataset as a report names it.
pub mod held_mounts;

/// One namespace and the mounts of the dataset it holds.
pub mod namespace_holder;

/// Every read the scan could not complete.
pub mod incomplete_reads;

/// The findings one scan may still list.
pub(crate) mod holder_scan_detail_budget;

/// Why a text is not a result.
pub mod holder_scan_refusals;

/// The place the next line is expected at.
pub mod holder_scan_parse_cursor;

/// One mount of the dataset.
pub use held_mounts::HeldMount;

/// Why a text is not a result.
pub use holder_scan_refusals::HolderScanRefusal;

/// Every read the scan could not complete.
pub use incomplete_reads::IncompleteRead;

/// One namespace and its mounts of the dataset.
pub use namespace_holder::NamespaceHolder;
