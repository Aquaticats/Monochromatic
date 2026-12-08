//! Turns a project folder into a btrfs subvolume, which can be copied instantly, and can undo it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_convert_journal_text.rs`:
//!   the shape of one conversion's journal,
//!   and the text it is written as.
//! - `worktree_convert_journal_writes.rs`:
//!   writing a conversion's journal into a file of its own,
//!   reading it back,
//!   and sweeping a temporary file a killed write left.
//! - `worktree_convert_journal.rs`:
//!   the journal of a conversion and the retirement of the kernel lock file older releases left.
//! - `worktree_convert_inspection.rs`:
//!   the first look at a worktree a conversion might change:
//!   the sibling name the copy is built at,
//!   and every reason the conversion must not start,
//!   with the kind of each.
//! - `worktree_convert_stage_identity.rs`:
//!   the identity of the object at a path,
//!   at a conversion's converting name,
//!   and with the directory that holds it held open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // converting_the_main_checkout/index.ts: one `export * from './file'` per module below.
//! ```
/// The first look at a worktree a conversion might change:
/// the sibling name the copy is built at,
/// and every reason the conversion must not start,
/// with the kind of each.
#[cfg(target_os = "linux")]
pub mod worktree_convert_inspection;

/// The identity of the object at a path,
/// at a conversion's converting name,
/// and with the directory that holds it held open.
#[cfg(target_os = "linux")]
pub mod worktree_convert_stage_identity;

/// The shape of one conversion's journal,
/// and the text it is written as.
#[cfg(target_os = "linux")]
pub mod worktree_convert_journal_text;

/// Writing a conversion's journal into a file of its own,
/// reading it back,
/// and sweeping a temporary file a killed write left.
#[cfg(target_os = "linux")]
pub mod worktree_convert_journal_writes;

/// The claim a conversion takes and the retirement of the kernel lock file older releases left.
#[cfg(target_os = "linux")]
pub mod worktree_convert_journal;
