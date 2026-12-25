//! What:
//!  The counts of one walk for the leave-out.
//! Why:
//!  The walk fills them and `worktree_trash.rs` hands them to its caller,
//!  so they stand in a file of their own that both use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WalkWork = { foldersListed: number; entriesListed: number; entryLookups: number };
//! ```

/// What:
///     A `struct` is a record type.
///     `#[derive(..)]` writes copying,
///     printing,
///     comparing and an all-zero starting value for it.
///     `usize` is an unsigned count,
///     not `u32` or `i64`,
///     because the lengths of lists are `usize`.
/// Why:
///     A test and the add's timing record count the walk's work instead of timing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkWork = { foldersListed: number; entriesListed: number; entryLookups: number };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WalkWork {
    /// How many folders were listed.
    pub folders_listed: usize,
    /// How many names those listings held,
    /// files and folders.
    pub entries_listed: usize,
    /// How many folders were asked for their inode number.
    pub entry_lookups: usize,
}
