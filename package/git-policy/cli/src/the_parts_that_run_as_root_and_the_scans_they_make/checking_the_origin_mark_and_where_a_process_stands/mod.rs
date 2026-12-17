//! Checks,
//! before a ZFS clone removal destroys anything,
//! that the clone and its origin are the objects the removal planned and that ZFS will not destroy the origin snapshot with the last clone because another program marked it to be kept,
//! with the words and the record a refusal at each of the three points leaves,
//! and reads whether a process this account may not look into stands in a mount namespace where the worktree's path is another folder.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `origin_mark.rs`:
//!   the mark's property,
//!   its three states and the one read of it the origin-cleanup design assumes.
//! - `origin_refusals.rs`:
//!   the fields a plan must carry,
//!   the object each cause names,
//!   the three message forms and what a refusal leaves.
//! - `planned_origin.rs`:
//!   the identities a removal planned,
//!   each cause a check refuses with,
//!   and the refusal of a plan that lacks one.
//! - `origin_verdict.rs`:
//!   the check at both call sites,
//!   the look before the unmount,
//!   and the three reads.
//! - `removal_history.rs`:
//!   the loss a plan already records and the one sentence a refusal prints from it.
//! - `worktree_process_mount_namespace.rs`:
//!   whether a process this account may not look into stands in a mount namespace of its own,
//!   which the module after it reads.
//! - `this_accounts_holder_in_another_mount_namespace.rs`:
//!   whether a task of this account holds an exact ZFS source in a mount namespace other than this command's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checking_the_origin_mark_and_where_a_process_stands/index.ts: one `export * from './file'` per module below.
//! ```
/// Whether a process this account may not look into stands in a mount namespace of its own,
/// read from the mount table the kernel still answers for one.
pub mod worktree_process_mount_namespace;

/// Whether a task of this account holds an exact ZFS source in another mount namespace.
pub(crate) mod this_accounts_holder_in_another_mount_namespace;

/// The mark's property,
/// its states and the one read of it.
pub mod origin_mark;

/// The loss a plan records and the sentence a refusal prints from it.
pub mod removal_history;

/// The fields a plan must carry,
/// the objects and forms a message names,
/// and what a refusal leaves.
pub mod origin_refusals;

/// The identities a removal planned,
/// each cause a check refuses with,
/// and the refusal of a plan that lacks one.
pub mod planned_origin;

/// The check,
/// the look and the three reads.
pub mod origin_verdict;

/// One cause,
/// with the word,
/// the form and the record rule it answers.
pub use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::planned_origin::OriginRefusal;

/// The mark as a reply carries it,
/// and the one read a caller outside this folder makes.
pub use origin_mark::{
    DEFER_DESTROY_PROPERTY,
    MARK_OFF,
    MARK_ON,
    OriginMark,
    USER_HOLDS_PROPERTY,
    UserHolds,
    mark_of_reply,
    origin_mark,
};

/// The fields,
/// objects,
/// forms and record rule a refusal's message rests on.
pub use origin_refusals::{
    JudgedObject,
    PlanField,
    RefusalForm,
    RefusalPoint,
    WhatARefusalLeaves,
};

/// The check,
/// the look and the verdict they answer.
pub use origin_verdict::{
    Verdict,
    check_planned_origin,
    judge_the_look,
};

/// The identities a removal planned and the fields a plan must carry.
pub use planned_origin::{
    MissingField,
    PlannedOrigin,
    PlannedOriginFields,
};

/// The loss a plan records.
pub use removal_history::RemovalHistory;
