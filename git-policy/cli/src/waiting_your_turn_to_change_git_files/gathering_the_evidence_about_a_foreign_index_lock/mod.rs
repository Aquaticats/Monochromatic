//! Reads a lock file another program wrote,
//! with its device,
//! inode and change time,
//! Git's own PID file beside it,
//! and the processes that hold it open,
//! says whether the holder is proven alive,
//! proven gone,
//! or not proven at all,
//! and hands that scan of the processes to every caller as one function.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_lock_evidence_pid_file_text_parts.rs`:
//!   the missing-path test and the bounded quote of a malformed PID file.
//! - `index_lock_evidence_holder_scans.rs`:
//!   the holder scans of the program for a question about a lock,
//!   with the program's own variable name filled in.
//! - `index_lock_evidence.rs`:
//!   evidence about a foreign `index.lock` and the verdict it supports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gathering_the_evidence_about_a_foreign_index_lock/index.ts: one `export * from './file'` per module below.
//! ```
/// The missing-path test and the bounded quote of a malformed PID file.
pub mod index_lock_evidence_pid_file_text_parts;

/// Evidence about a foreign `index.lock` and the verdict it supports.
pub mod index_lock_evidence_holder_scans;

pub mod index_lock_evidence;
