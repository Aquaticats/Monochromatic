//! One commit a reference lock keeps off its branch:
//! the fields a record carries,
//! shared by every folder that reads,
//! settles or words a held commit.
//! Why:
//!  The type is named by the record,
//! the settlement,
//! the service,
//! the wrapper's notices,
//!  the merge that waits behind it and the worktree removal that keeps it,
//!  so it stands in a folder of its own below all of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Held = { seq; journal; repository; commonDir; gitDir; reference; old; new; commits; index; reflog; locks; behind; created };
//! ```

use std::path::PathBuf;

/// One commit a reference lock keeps off its branch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Held {
    /// The batch number in the journal.
    pub seq: u64,
    /// The folder of the journal that holds the batch's intent.
    pub journal: PathBuf,
    /// The worktree root.
    pub repository: PathBuf,
    /// The common Git directory.
    pub common_dir: PathBuf,
    /// The worktree's own Git directory,
    /// which holds this record.
    pub git_dir: PathBuf,
    /// The branch,
    /// by the bytes Git printed for its name.
    pub reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    /// The branch before the batch.
    pub old: String,
    /// The branch after the batch.
    pub new: String,
    /// The commit each request became,
    /// in the order of the batch.
    pub commits: Vec<String>,
    /// The exact path names each request asked its commit to record,
    /// in the same order as `commits`;
    /// empty for a record written before this field existed.
    pub(crate) named_paths: Vec<Vec<Vec<u8>>>,
    /// The real index whose entries the batch updates.
    pub index: PathBuf,
    /// The message the branch move writes in the reflog,
    /// byte for byte.
    pub reflog: Vec<u8>,
    /// The locks that stood when the branch write did not happen.
    pub locks: Vec<PathBuf>,
    /// The held commits of this branch that stood before this one when it was held.
    pub behind: Vec<String>,
    /// The batch numbers of the records in `behind`,
    /// in the same order.
    pub behind_seqs: Vec<u64>,
    /// The read times of the commits in `behind`,
    /// in the same order;
    /// 0 when unknown.
    pub behind_captures: Vec<u64>,
    /// The read time of each commit of this batch,
    /// in the same order;
    /// 0 when unknown.
    pub captures: Vec<u64>,
    /// When the commit was held,
    /// as ISO 8601.
    pub created: String,
}
