//! Says where a transaction's hidden Git folder is,
//! builds the request that runs Git inside it,
//! with every variable that would send Git elsewhere removed,
//! the redirect check a pool fill reads and hooks pointed at a folder that does not exist,
//! and removes that folder once the commit is done with it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `shadow_git.rs`:
//!   git commands run against a transaction's shadow repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // naming_a_hidden_git_folder_and_the_requests_that_run_git_inside_it/index.ts: one `export * from './file'` per module below.
//! ```
/// Git commands run against a transaction's shadow repository.
pub mod shadow_git;
