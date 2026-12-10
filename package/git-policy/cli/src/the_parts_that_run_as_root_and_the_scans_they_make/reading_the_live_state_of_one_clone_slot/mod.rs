//! Reads,
//! from the machine it runs on,
//! every value the report of one slot is decided from:
//! the binding record under the repository's Git common directory,
//! the removal's plan folder,
//! the clone's own mount intent through the gated ZFS device,
//! this process's mount table,
//! and the Git registration the record names.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `slot_state_live_read.rs`:
//!   the gated intent read and the call that fills one slot's readings from
//!   the machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { readSlot, GatedCloneIntentReads } from '@monochromatic-dev/git-policy-cli/worktree-clone-slot-state';
//! import { reportOf } from '@monochromatic-dev/git-policy-cli/worktree-clone-slot-state';
//! ```
pub mod slot_state_live_read;

pub use slot_state_live_read::{
    CloneIntentReads,
    GatedCloneIntentReads,
    SlotReadingSources,
    read_slot,
};
