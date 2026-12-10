//! The references the wrapper writes to keep a commit reachable,
//! and the pruning that keeps them from accumulating.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `kept_reference_limits.rs`:
//!   the age,
//!   the size and the floor a kept reference is judged by,
//!   with the measurement each value rests on,
//!   and the variables that change them.
//! - `kept_reference_name.rs`:
//!   which reference names count as one the wrapper keeps a commit on,
//!   and the batch it carries.
//! - `kept_reference_words.rs`:
//!   the words a span of time is printed in,
//!   which the listing and the log line both use.
//! - `kept_references_reading.rs`:
//!   one reading of a repository's kept references:
//!   which they are,
//!   what each names,
//!   which of their commits a branch has since reached,
//!   and what the objects only they reach weigh.
//! - `kept_reference_record.rs`:
//!   what was written beside a kept reference when it was written:
//!   when,
//!   for which worktree,
//!   for which batch.
//! - `kept_reference_pass_answers.rs`:
//!   the answers one pass gives about a repository's kept references:
//!   the reasons a reference goes or stays,
//!   and the entry a person reads for each.
//! - `kept_reference_log.rs`:
//!   the line one pruned kept reference leaves in the repository's log.
//! - `kept_reference_listing.rs`:
//!   the text `git monochromatic-git-policy-cli kept-references` prints.
//! - `kept_reference_pass_bounds.rs`:
//!   the three bounds one pass is held to,
//!   with the measurement each rests on.
//! - `kept_reference_pass_plan.rs`:
//!   the judgement one reading of a repository's kept references makes of the
//!   limits.
//! - `kept_reference_pass_removal.rs`:
//!   the conditional removal of one kept reference.
//! - `kept_reference_pass.rs`:
//!   the pass:
//!   what the limits make of one reading,
//!   the conditional removal of each reference,
//!   and the record and the log line that go with it,
//!   with the answers it gives in a file of their own,
//!   and where it runs by itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_references_kept_for_unlanded_commits/index.ts: one `export * from './file'` per module below.
//! ```
/// Which reference names count as one the wrapper keeps a commit on,
/// and the batch it carries.
pub mod kept_reference_name;

/// The age,
/// the size and the floor a kept reference is judged by,
/// with the measurement each value rests on,
/// and the variables that change them.
pub mod kept_reference_limits;

/// What was written beside a kept reference when it was written:
/// when,
/// for which worktree,
/// for which batch.
pub mod kept_reference_record;

/// One reading of a repository's kept references:
/// which they are,
/// what each names,
/// which of their commits a branch has since reached,
/// and what the objects only they reach weigh.
pub mod kept_references_reading;

/// The three bounds one pass is held to.
pub mod kept_reference_pass_bounds;

/// The judgement one reading of a repository's kept references makes.
pub mod kept_reference_pass_plan;

/// The conditional removal of one kept reference.
pub mod kept_reference_pass_removal;

/// The pass:
/// what the limits make of one reading,
/// the conditional removal of each reference,
/// and the record and the log line that go with it,
/// with the answers it gives in a file of their own,
/// and where it runs by itself.
pub mod kept_reference_pass;

/// The answers one pass gives about a repository's kept references:
/// the reasons a reference goes or stays,
/// and the entry a person reads for each.
pub mod kept_reference_pass_answers;

/// The line one pruned kept reference leaves in the repository's log.
pub mod kept_reference_log;

/// The words a span of time is printed in,
/// which the listing and the log line both use.
pub mod kept_reference_words;

/// The text `git monochromatic-git-policy-cli kept-references` prints.
pub mod kept_reference_listing;
