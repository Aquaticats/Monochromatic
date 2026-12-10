//! Spells two values of the record that says what a clone removal will destroy,
//! an unsigned number with no sign and no leading zero and the moment the removal started as an ISO 8601 second with the machine's own offset,
//! and reads both back.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `canonical_decimal.rs`:
//!   the one spelling a plan's numbers take.
//! - `started_moment.rs`:
//!   the `started` field's shape and value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proven = proveTheLineage(reads, recorded, requested);
//! const plan = proven.firstWrite(facts);
//! return enterTheRemoval(folder, plan);
//! ```
pub mod canonical_decimal;

pub mod started_moment;

pub use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::PLAN_HEADER;

pub use canonical_decimal::{
    decimal_digits,
    is_canonical_decimal,
    parse_canonical_u64,
};

pub use started_moment::{
    is_seconds_with_offset,
    now_with_offset,
};
