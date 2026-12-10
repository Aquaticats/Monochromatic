//! Keeps what one start carries so that a wrapper cannot start itself as Git:
//! the marker's words,
//! the memory record a launcher cannot clear,
//! the check that stops the start and the words it refuses with,
//! and the cache of what one Git executable printed for its version.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `start_marker.rs`:
//!   the marker every start of the real Git carries:
//!   its value,
//!   the way it is read back,
//!   and the one lookup of it in an environment.
//!
//! - `chain_starts_record.rs`:
//!   the marker the last wrapper start wrote for its Git,
//!   carried in a small memory file whose descriptor every child inherits.
//!
//! - `started_as_git_the_process_chain.rs`:
//!   the chain of process records above this one,
//!   the environments a launcher's clearing cannot reach,
//!   and the walk that finds the marker another start wrote there.
//!
//! - `started_as_git.rs`:
//!   the marker that every start of the real Git carries,
//!   the check that stops a monochromatic-git-policy-cli executable which finds it was started as that Git,
//!   and the words that check refuses with.
//!
//! - `git_version_cache.rs`:
//!   a private,
//!   per-user cache of the text `git version` prints,
//!   keyed by the identity of the Git executable that printed it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_chain_of_starts_and_the_cached_git_version/index.ts: one `export * from './file'` per module below.
//! ```
/// The marker every start of real Git carries:
///  its format,
///  and the one lookup of it in an environment.
pub mod start_marker;

/// The chain record carried in an inherited descriptor:
///  the start that a launcher which clears the environment cannot hide.
pub mod chain_starts_record;

/// The chain of process records above this one,
///  and the walk that finds the marker another start wrote there.
pub mod started_as_git_the_process_chain;

/// The marker every real-Git start carries and the check that stops a wrapper which finds it was started as Git.
pub mod started_as_git;

/// The private per-user cache of the version text,
/// keyed by the Git executable's identity.
pub mod git_version_cache;
