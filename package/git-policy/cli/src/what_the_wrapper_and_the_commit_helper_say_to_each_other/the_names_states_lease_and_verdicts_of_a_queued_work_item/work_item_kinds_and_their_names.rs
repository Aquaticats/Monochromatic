//! What:
//!  The kinds of work a landed object can ask for,
//! and the names that pick a consumer's handler,
//! and what a handler of that work came to (`Verdict`).
//! Why:
//!  One record format carries every asynchronous job (`work_item.rs`),
//! and the kind is the first part of an item's id and the first part of a claim's file name,
//! so the names are written here once and read by the queue,
//! the claims and the service's handlers.
//! The types sit in a file of their own so the record's file stays short enough to read whole.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WorkKind = 'review' | 'push' | 'maintenance' | 'trash' | 'prewarm' | 'relink' | 'subvolume-delete' | 'snapshot-ahead'; kind.name(); kind.fromName('push')
//! type Verdict = { kind: 'done' } | { kind: 'doneWithNote', note: string } | { kind: 'delivered', commit: string, said: string } | { kind: 'failed', text: string } | { kind: 'skipped', text: string } | { kind: 'retry', text: string };
//! ```

/// What:
///  The kind of work an item asks for.
/// Why:
///   One record format carries every asynchronous job;
/// the kind picks the consumer's handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkKind = 'review' | 'push' | 'maintenance';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkKind {
    /// The standards-review shadow run.
    Review,
    /// An auto-push of the branch.
    Push,
    /// Repository maintenance.
    Maintenance,
    /// Emptying a directory of left-out files that a snapshot-made worktree set aside.
    Trash,
    /// Filling a new worktree's Cargo build directory from its source's,
    /// which the add no longer waits for.
    Prewarm,
    /// Relinking the copied package state of a new worktree,
    /// with each tool's own install,
    /// which the add no longer waits for.
    Relink,
    /// Deleting the subvolume of a removed worktree,
    /// which the removal no longer waits for.
    SubvolumeDelete,
    /// Making a snapshot of a worktree ahead of the next add,
    /// which the add would otherwise force on the person's thread.
    SnapshotAhead,
    /// Examining and removing the worktrees whose branches a merge landed,
    /// which the merge hands over instead of waiting for.
    LandedSweep,
}

/// Methods over a kind.
impl WorkKind {
    /// The kind's name,
    /// which is also the start of an item's id.
    pub fn name(self) -> &'static str {
        return match self {
            WorkKind::Review => "review",
            WorkKind::Push => "push",
            WorkKind::Maintenance => "maintenance",
            WorkKind::Trash => "trash",
            WorkKind::Prewarm => "prewarm",
            WorkKind::Relink => "relink",
            WorkKind::SubvolumeDelete => "subvolume-delete",
            WorkKind::SnapshotAhead => "snapshot-ahead",
            WorkKind::LandedSweep => "landed-sweep",
        };
    }

    /// The kind a name spells.
    pub fn from_name(name: &str) -> Option<WorkKind> {
        for kind in [
            WorkKind::Review,
            WorkKind::Push,
            WorkKind::Maintenance,
            WorkKind::Trash,
            WorkKind::Prewarm,
            WorkKind::Relink,
            WorkKind::SubvolumeDelete,
            WorkKind::SnapshotAhead,
            WorkKind::LandedSweep,
        ] {
            if kind.name() == name {
                return Some(kind);
            }
        }
        return None;
    }
}

/// What a handler came to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// The work was done,
    /// or there was nothing to do.
    Done,
    /// What:
    ///  The work was done and its finished record keeps `note`,
    ///  the one fact later readers need after the handler's own report is gone.
    /// Why:
    ///   A relink that fetched missing metadata once with the network records that fact and the package in its `done` record.
    DoneWithNote(String),
    /// What:
    ///  The push delivered the commit,
    ///  and the words are what the server and the reconcile said about it,
    /// which the person is told through a record.
    /// Why:
    ///   Only the push answers this,
    /// and the record is written where every other record of a push is written,
    ///  by the step that settles it,
    /// so that a storage that refused the words leaves the item not done and says why
    /// (`service_work_settling_a_verdict.rs`),
    /// and so that both the round and the retry plan record what a landed push said.
    ///  The commit is the one the push sent,
    /// never the newest record the round claimed:
    /// the record is named for it,
    ///  and a commit that landed after the claim is what the push sends.
    Delivered {
        /// The commit the push sent,
        /// which its record is named for.
        commit: String,
        /// What the push chose to show,
        /// which is nothing when it said nothing.
        said: String,
    },
    /// The work failed;
    /// the text is what the person should be told.
    Failed(String),
    /// What:
    ///  The push went to an address that holds no repository,
    ///  so this release plans no later try for it.
    /// Why:
    ///   That failure stops the retry like a conflict does,
    /// and the notice that says so is worded from the address,
    /// so the proof travels with the verdict rather than being asked for again where the notice is written.
    NoRemoteAtTheAddress {
        /// The address the push went to,
        /// exactly as the repository's configuration gives it.
        address: String,
        /// Git's own words for the refusal.
        said: String,
    },
    /// Nothing was done and nothing is left to retry,
    /// but the person should be told why;
    /// the text is what they are told.
    Skipped(String),
    /// The push failed for a reason that can pass (a stall,
    /// the network,
    /// an LFS server error,
    /// a held lock,
    /// a remote that advanced again,
    /// the server's protected-branch refusal);
    /// the text is what the person should be told,
    /// and the service tries the push again on its own,
    /// with growing pauses,
    /// for a fixed number of tries when the cause is the server's protected-branch refusal.
    Retry(String),
    /// What:
    ///  This service cannot see every program of the computer,
    ///  so it did not do the work,
    ///  and the text says why,
    ///  to follow the words "this one".
    /// Why:
    ///   The work is neither tried nor failed:
    /// its record goes back to the queue with its tries untouched,
    /// for a service that can see.
    LeftForAServiceThatSees(String),
}
