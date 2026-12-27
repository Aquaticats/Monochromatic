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
//! - `index_lock_file_reads.rs`:
//!   reading a lock's identity and content judgement.
//! - `index_lock_evidence.rs`:
//!   evidence about a foreign `index.lock` and the verdict it supports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gathering_the_evidence_about_a_foreign_index_lock/index.ts: one `export * from './file'` per module below.
//! ```
/// Reading a lock's identity and content judgement.
pub(crate) mod index_lock_file_reads;

/// Evidence about a foreign `index.lock` and the verdict it supports.
pub mod index_lock_evidence;
