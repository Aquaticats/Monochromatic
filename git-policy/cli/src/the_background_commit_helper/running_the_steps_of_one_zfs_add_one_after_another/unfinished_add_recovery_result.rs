//! What:
//!  How one unfinished ZFS add was settled,
//!  and the one line that names the ending.
//! Why:
//!  The two endings differ in what a person may do next:
//!  an exchanged worktree may be used,
//!  and a rolled-back slot holds no worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RecoveryEnd = 'finished-the-exchange' | 'rolled-back';
//! ```

/// What:
///  How one unfinished add was settled,
///  which is the word its one line names.
/// Why:
///  The two endings differ in what a person may do next:
///  an exchanged worktree may be used,
///  and a rolled-back slot holds no worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecoveryEnd = 'finished-the-exchange' | 'rolled-back';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RecoveryEnd {
    /// The fill was prepared,
    /// or the exchange had run,
    /// and the worktree is whole.
    FinishedTheExchange,
    /// The clone and snapshot were destroyed,
    /// and the registration and records removed.
    RolledBack,
}

impl RecoveryEnd {
    /// The one line a person reads for this ending.
    pub(super) fn line(
        self,
        slot: &str,
    ) -> String {
        return match self {
            RecoveryEnd::FinishedTheExchange => format!(
                "monochromatic-git-policy-cli: finished the exchange for the unfinished ZFS add at `{slot}`: the slot holds the registration's pointer and the worktree is whole\n"
            ),
            RecoveryEnd::RolledBack => format!(
                "monochromatic-git-policy-cli: rolled back the unfinished ZFS add at `{slot}`: its clone, origin snapshot, registration and records are gone and no worktree stands there\n"
            ),
        };
    }
}

/// What:
///  What one recovery pass left for its command to print,
///  and whether a typed removal already removed its slot.
/// Why:
///  A typed removal whose add rolled back has nothing left for Git to remove,
///  so the command ends successfully with that line instead of starting Git on a gone path.
#[derive(Debug)]
pub(crate) struct RecoveryReport {
    /// The lines the command prints before anything else.
    pub(crate) lines: Vec<String>,
    /// Whether a typed removal's slot was removed by the settle that ran for it.
    pub(crate) typed_removal_removed_the_slot: bool,
}
