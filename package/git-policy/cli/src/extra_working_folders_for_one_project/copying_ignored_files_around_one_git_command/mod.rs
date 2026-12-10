//! Runs the ignored-file copy around one forwarded command.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_removals_cancelling.rs`:
//!   the account's answer to a removal that a holder stopped,
//!   handed to the forwarded removal path from the one folder it may name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = runAZfsAdd(realGit, args, overlay, facts); // null: the ordinary add
//! ```
/// The account's answer to a removal that a holder stopped.
pub mod the_removals_cancelling;

pub use the_removals_cancelling::the_removals_cancelling;
