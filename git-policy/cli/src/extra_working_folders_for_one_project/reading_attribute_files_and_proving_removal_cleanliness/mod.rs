//! Reads every attribute file Git could apply to a path and answers which attribute converts one,
//! and proves,
//! by Git's own reading of a worktree and by this crate's own reading of the index and the untracked entries,
//! that the files at a worktree a removal would destroy are clean.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_worktrees_cleanliness_sentence.rs`:
//!   the sentence a removal without force prints when the worktree is not proven clean.
//! - `worktree_clean_a_removals_proof.rs`:
//!   the cleanliness proof a removal makes,
//!   which reads through the marks of a bisect and a stopped rebase and judges a worktree whose
//!   `HEAD` names no commit by what that state leaves readable.
//!
//! - `the_slots_cleanliness.rs`:
//!   Git's own reading of the files at a slot a removal without force refuses to take,
//!   as the seam a host control answers.
//!
//! - `worktree_clean_content_attribute_bytes.rs`:
//!   the bytes of one attributes file,
//!   up to the room the caller's bound leaves.
//!
//! - `worktree_clean_content_attribute_configuration.rs`:
//!   where Git takes the attributes files that apply whatever the path is.
//!
//! - `worktree_clean_content_attribute_file_identity.rs`:
//!   which file a name holds,
//!   as its device and inode.
//!
//! - `worktree_clean_content_attributes.rs`:
//!   which attribute files apply to one path,
//!   and what the decision does with the answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_attribute_files_and_proving_removal_cleanliness/index.ts: one `export * from './file'` per module below.
//! ```
/// The cleanliness proof a removal makes,
/// which reads through the marks of a bisect and a stopped rebase and judges a worktree whose
/// `HEAD` names no commit by what that state leaves readable.
#[cfg(target_os = "linux")]
pub mod worktree_clean_a_removals_proof;

/// Which file a name holds,
/// as its device and inode.
pub mod worktree_clean_content_attribute_file_identity;

/// The bytes of one attributes file,
/// up to the room the caller's bound leaves.
pub mod worktree_clean_content_attribute_bytes;

/// Where Git takes the attributes files that apply whatever the path is.
pub mod worktree_clean_content_attribute_configuration;

/// Which attribute files apply to one path,
/// and what the decision does with the answer.
pub mod worktree_clean_content_attributes;

/// Git's own reading of the files at a slot a removal without force refuses to take.
#[cfg(unix)]
pub mod the_slots_cleanliness;

/// The configuration and attribute locations a content decision reads in a fixture;
/// never part of the release executable.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod fixture_content_decision;

/// The sentence a removal without force prints when the worktree is not proven clean.
pub mod a_worktrees_cleanliness_sentence;
