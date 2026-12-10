//! Decides whether one file PATH offers as `git` is real Git,
//! a copy or a launcher of this wrapper,
//! or a file that cannot be run at all.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `deciding_if_a_path_is_real_git.rs`:
//!   decide whether one PATH candidate is real Git,
//!   a monochromatic-git-policy-cli wrapper,
//!   or unusable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deciding_whether_one_path_entry_is_the_real_git/index.ts: one `export * from './file'` per module below.
//! ```
/// Wrapper self-exclusion for one PATH candidate.
pub mod deciding_if_a_path_is_real_git;
