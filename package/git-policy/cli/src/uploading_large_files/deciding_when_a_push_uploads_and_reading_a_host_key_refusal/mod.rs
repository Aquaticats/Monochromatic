//! Decides whether a push uploads its large files,
//! with the switch that turns that step off and the words a parent prints around it,
//! and reads what a transcript says when this machine does not know the remote's SSH host key.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lfs_pre_push_host_key_refusal.rs`:
//!   what a transcript says about an SSH host key this machine does not know,
//!   and the lines of it the started program wrote itself.
//! - `lfs_pre_push.rs`:
//!   when a push needs the Git LFS upload,
//!   and the texts the parent prints around it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deciding_when_a_push_uploads_and_reading_a_host_key_refusal/index.ts: one `export * from './file'` per module below.
//! ```
/// What a transcript says about an SSH host key this machine does not know,
/// and the lines of it the started program wrote itself.
pub mod lfs_pre_push_host_key_refusal;

/// When a push needs the Git LFS upload,
/// and the texts the parent prints around it.
pub mod lfs_pre_push;
