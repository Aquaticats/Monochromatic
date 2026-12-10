//! The environment variables added for every real Git the program starts.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // environment_variables_for_git_children/index.ts: one `export * from './file'` per module below.
//! ```
/// Variables added to every real-Git child:
///  lock PID injection and the forward-target marker.
pub mod environment_variables_for_git_children;
