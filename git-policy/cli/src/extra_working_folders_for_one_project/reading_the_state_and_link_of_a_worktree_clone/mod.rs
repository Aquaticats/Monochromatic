//! Reads,
//! from a worktree clone's record and from the machine,
//! what a command that meets the clone has:
//! which slot it is,
//! the state it is in and its report with the dataset and the next safe action,
//! the report of its link to its Git registration,
//! and the paths one `git worktree repair` names.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `live_link_report.rs`:
//!   the same report read from the record and the machine,
//!   and the paths one `git worktree repair` names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { reportOf, theLinksReport } from '@monochromatic-dev/git-policy-cli/worktree-clone-link-repair';
//! ```
/// The report read from the record and the machine.
pub mod live_link_report;

pub use live_link_report::{
    SlotAtTheCommand,
    repair_paths,
    the_links_report,
    the_slot_at,
    the_slot_at_with,
};
