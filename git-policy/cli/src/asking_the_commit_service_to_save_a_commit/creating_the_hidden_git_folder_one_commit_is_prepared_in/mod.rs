//! Creates the hidden Git folder one commit is prepared in:
//! an empty bare repository with its config and alternates,
//! the links to the real Git folder,
//! the conclusion state and the refs,
//! taking a finished tree the commit service drew or the pool holds when one is there.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `shadow_create.rs`:
//!   creation of the shadow repository of one transaction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // creating_the_hidden_git_folder_one_commit_is_prepared_in/index.ts: one `export * from './file'` per module below.
//! ```
/// Creation of the shadow repository of one transaction.
pub mod shadow_create;
