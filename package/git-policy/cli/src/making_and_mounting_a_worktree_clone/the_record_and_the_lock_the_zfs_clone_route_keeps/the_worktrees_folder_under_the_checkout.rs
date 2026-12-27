//! What:
//!  The names of the wrapper's worktrees folder below the checkout,
//!  which holds every worktree the ZFS clone route makes.
//! Why:
//!  The add's gate and the record folder both place a slot below that folder,
//!  and one pair of names keeps them agreeing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const worktreesParent = join(checkout, '.claude', 'worktrees');
//! ```

/// The folder,
/// below the checkout,
/// that holds every worktree the route makes.
pub const WORKTREES_FOLDER: &str = "worktrees";

/// The wrapper's own folder below the checkout,
/// which holds the worktrees folder.
pub const WRAPPER_FOLDER_BELOW_THE_CHECKOUT: &str = ".claude";
