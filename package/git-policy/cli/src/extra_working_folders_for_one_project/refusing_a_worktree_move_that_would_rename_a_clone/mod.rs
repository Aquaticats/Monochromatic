//! Refuses one git worktree move whose new name would rename a managed clone's slot: it reads the record filed under the slot's last name and Git's own worktree list, tells a bound slot, a record that cannot be read and a record that names another path apart, and prints the one sentence a person reads, mounted or not.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `registration_gitdir.rs`:
//!   the path one registration's `gitdir` file names.
//! - `managed_move_refusal.rs`:
//!   the refusal of one `git worktree move` that would rename a managed clone's slot,
//!   mounted or not,
//!   and the sentence that says why the slot is fixed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { refuseMoveOfABoundSlot } from '@monochromatic-dev/git-policy-cli/worktree-clone-move-refusal';
//! ```
pub mod managed_move_refusal;

pub(crate) mod registration_gitdir;

pub use managed_move_refusal::{
    ManagedMoveRefusal,
    ManagedMoveRefusalCause,
    refuse_move_of_a_bound_slot,
};
