//! Hides passwords in LFS URLs and words the message for a failed step on a worktree path.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lfs_output_mask_url_parts.rs`:
//!   the parts of a URL,
//!   read as bytes:
//!   where its scheme,
//!   its authority and the rest of it end,
//!   and which host a destination or a text names.
//! - `large_file_pointer.rs`:
//!   the size from which a blob is no longer a Git LFS pointer,
//!   and the reader of the three-line pointer `git-lfs` writes.
//! - `hiding_passwords_in_urls.rs`:
//!   hides the credentials inside URLs in the text relayed from `git-lfs`.
//! - `message_when_a_step_on_a_path_fails.rs`:
//!   the one message shape of a failed step on a path:
//!   `<path> <what> (<error>)`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lines_about_worktrees_and_large_files/index.ts: one `export * from './file'` per module below.
//! ```
/// The parts of a URL,
/// read as bytes:
/// where its scheme,
/// its authority and the rest of it end,
/// and which host a destination or a text names.
pub mod lfs_output_mask_url_parts;

/// The size from which a blob is no longer a Git LFS pointer,
/// and the reader of the three-line pointer `git-lfs` writes.
pub mod large_file_pointer;

/// Hides the credentials inside URLs in the text relayed from `git-lfs`.
pub mod hiding_passwords_in_urls;

/// The one message shape of a failed step on a path:
/// `<path> <what> (<error>)`.
pub mod message_when_a_step_on_a_path_fails;
