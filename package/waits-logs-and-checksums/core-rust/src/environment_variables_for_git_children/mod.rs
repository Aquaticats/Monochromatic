//! The environment variables added for every real Git the program starts.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `environment_variables_for_git_children.rs`:
//!   the environment variables monochromatic-git-policy-cli adds for every real Git it starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // environment_variables_for_git_children/index.ts: one `export * from './file'` per module below.
//! ```
/// Variables added to every real-Git child:
///  lock PID injection and the forward-target marker.
// The folder and its one file carry the same name, which the placement data decided
// (`doc/the-folder-and-its-file-carry-the-same-name-and-clippys-module-inception-rule-2026-12-10.md`).
#[allow(clippy::module_inception)]
pub mod environment_variables_for_git_children;
