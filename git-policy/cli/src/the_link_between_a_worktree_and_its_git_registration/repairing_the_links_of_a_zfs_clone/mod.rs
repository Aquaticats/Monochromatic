//! The report of a damaged link between a worktree and its Git registration.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repair_report.rs`:
//!   the four states of one link and the lines a person reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { reportOf, theLinksReport } from '@monochromatic-dev/git-policy-cli/worktree-clone-link-repair';
//! ```
/// The four states of one link and the lines a person reads.
pub mod repair_report;

pub use repair_report::{
    LinkRepair,
    LinkRepairReport,
    class_of,
    link_report_lines,
    link_report_of,
};
