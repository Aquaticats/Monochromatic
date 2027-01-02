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
//! - `sha256_text.rs`:
//!   the lower-case SHA-256 hex text of one text.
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

mod words;
mod place_name_limits;
mod sha256_text;
mod worktree_words;
mod digests_and_legacy_names;
mod names_by_place;
mod name_validation;

pub use words::{
    normalise_run_commit_prefix,
    words_of,
};
pub use place_name_limits::PlaceNameLimits;
pub use worktree_words::{
    WorktreeWordsInput,
    run_commit_words_of,
    worktree_top_of,
};
pub use digests_and_legacy_names::{
    legacy_worktree_machine_name_of,
    worktree_digest_of,
};
pub use names_by_place::{
    machine_name_for,
    machine_name_head_for,
    named_template_name_for,
    template_name_for,
};
pub use name_validation::{
    name_limit_sentence,
    validate_lowercase_machine_name,
    validate_rfc1123_machine_name,
    validate_rfc1123_template_name,
};
