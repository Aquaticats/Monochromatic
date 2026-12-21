//! What:
//! The shapes that describe a Git operation in progress.
//! Why:
//! The reader and the prompt share these types,
//! and keeping them apart lets the reader file stay short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type OperationKind =
//!   | 'rebase'
//!   | 'apply-mailbox'
//!   | 'apply-mailbox-or-rebase'
//!   | 'merge'
//!   | 'cherry-pick'
//!   | 'revert'
//!   | 'bisect';
//! type OperationProgress = { step: string; total: string };
//! type OperationInProgress = { kind: OperationKind; progress: OperationProgress | undefined };
//! ```

/// What:
/// Which Git operation `git-prompt.sh` reports from the marker files.
/// Why:
/// Each marker file names one kind of unfinished operation,
/// and `git-prompt.sh` gives each kind its own label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperationKind =
///   | 'rebase'
///   | 'apply-mailbox'
///   | 'apply-mailbox-or-rebase'
///   | 'merge'
///   | 'cherry-pick'
///   | 'revert'
///   | 'bisect';
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperationKind {
    /// `rebase-merge`,
    /// or `rebase-apply` with its `rebasing` file:
    /// `|REBASE`.
    Rebase,
    /// `rebase-apply` with its `applying` file:
    /// `|AM`.
    ApplyMailbox,
    /// `rebase-apply` with neither marker:
    /// `|AM/REBASE`.
    ApplyMailboxOrRebase,
    /// `MERGE_HEAD`:
    /// `|MERGING`.
    Merge,
    /// `CHERRY_PICK_HEAD` or a pick line in `sequencer/todo`:
    /// `|CHERRY-PICKING`.
    CherryPick,
    /// `REVERT_HEAD` or a revert line in `sequencer/todo`:
    /// `|REVERTING`.
    Revert,
    /// `BISECT_LOG`:
    /// `|BISECTING`.
    Bisect,
}

/// What:
/// The step and total numbers `git-prompt.sh` reads from a rebase's files.
/// Why:
/// `git-prompt.sh` appends `step/total` when both files have a non-empty first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperationProgress = { step: string; total: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationProgress {
    /// The first line of `msgnum` for `rebase-merge` or `next` for `rebase-apply`.
    pub step: String,
    /// The first line of `end` for `rebase-merge` or `last` for `rebase-apply`.
    pub total: String,
}

/// What:
/// One unfinished Git operation and its optional progress.
/// Why:
/// The prompt shows the operation kind and any progress that Git's files record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperationInProgress = { kind: OperationKind; progress?: OperationProgress };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationInProgress {
    /// The operation `git-prompt.sh` reports.
    pub kind: OperationKind,
    /// The step and total when both progress files carry them.
    pub progress: Option<OperationProgress>,
}
