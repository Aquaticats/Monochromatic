//! What:
//!  The merge a handed-up push publishes,
//!  kept from the frame that made it until that push answers.
//! Why:
//!   The reconcile run hands its merge push to the caller and answers once it returns,
//!  and it keeps the remote tip,
//!  the merge commit,
//!  the merged files and the warnings in one value of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WaitingForTheMergePush = { remoteTip: string; mergeOid: string; merged: Merged[] };
//! ```

/// The files a word-level merge resolved,
/// which the words of a published merge list.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;

/// The merge a handed-up push publishes,
/// kept from the frame that made it until that push answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitingForTheMergePush = { remoteTip: string; mergeOid: string; merged: Merged[] };
/// ```
pub(crate) struct WaitingForTheMergePush {
    /// The remote tip the merge was made against,
    /// which a refusal of the push is kept against.
    pub(crate) remote_tip: String,
    /// The merge commit the pushed command publishes.
    pub(crate) merge_oid: String,
    /// The files the word pass merged,
    /// which the words of a published merge list.
    pub(crate) merged: Vec<Merged>,
    /// The warning sentences for closing words before issue references in the merge message.
    pub(crate) warnings: Vec<String>,
}
