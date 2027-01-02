//! The names one run gets from its folder,
//! its branch and its `--name`:
//! the machine,
//! the kept machine for the next run,
//! and the limits a name keeps.
//!
//! It replaces `package/mvm/cli/src/backend/run-commit/run-commit-name-words.ts` and the files beside it that the plan lists.
//! Piece 1 of the plan.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `words.rs`:
//!   folds text into words,
//!   cuts at a word boundary and normalises `--prefix`.
//! - `place_name_limits.rs`:
//!   the length and suffix limits a place hands in.
//! - `worktree_words.rs`:
//!   folds the branch or folder and drops branch kind,
//!   package scope and small words.
//! - `digests_and_legacy_names.rs`:
//!   the worktree path digest and the old template name still looked up.
//! - `names_by_place.rs`:
//!   machine,
//!   template and named-template names cut to one place's limits.
//! - `name_validation.rs`:
//!   the name checks and refusal sentences one place's rules use.
//!
//! The digest text comes from the crate's `sha256_text` folder.

/// Declare the file that reads the worktree path digest and the old name.
mod digests_and_legacy_names;

/// Declare the file that checks names against a place's rules.
mod name_validation;

/// Declare the file that cuts names to one place's limits.
mod names_by_place;

/// Declare the file that holds one place's name limits.
mod place_name_limits;

/// Declare the file that folds text into words.
mod words;

/// Declare the file that folds the branch or folder into words.
mod worktree_words;

/// Re-export the old template name and the worktree path digest:
/// the run looks a warm template up by the old name.
pub use digests_and_legacy_names::{
    legacy_worktree_machine_name_of,
    worktree_digest_of,
};
/// Re-export the name checks and refusal sentences:
/// a provider side refuses a name with these words.
pub use name_validation::{
    name_limit_sentence,
    validate_lowercase_machine_name,
    validate_rfc1123_machine_name,
    validate_rfc1123_template_name,
};
/// Re-export the names cut to one place's limits:
/// a run asks for its machine and template names here.
pub use names_by_place::{
    machine_name_for,
    machine_name_head_for,
    named_template_name_for,
    template_name_for,
};
/// Re-export one place's name limits:
/// the caller hands in the limits of the place it runs on.
pub use place_name_limits::PlaceNameLimits;
/// Re-export the word folding and prefix normaliser:
/// every name starts from folded words.
pub use words::{
    normalise_run_commit_prefix,
    words_of,
};
/// Re-export the worktree words input and reader:
/// the caller hands in what Git and the folder answered.
pub use worktree_words::{
    WorktreeWordsInput,
    run_commit_words_of,
};
