//! What:
//! Installing a direct fix’s corrections into the worktree,
//! all or none:
//! the journal an interrupted install is finished from,
//! the attributes a file carries,
//! and the sentences an install reports.
//! Why:
//! A correction reaches the disk either whole or not at all,
//! so the preparation, the writes and the journal that proves them stand together.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `direct_fix_install_records.rs`:
//!   the correction an install is given,
//!   the site it prepared,
//!   and what it leaves for the person.
//! - `direct_fix_install_preparing.rs`:
//!   proving every selected file still holds the bytes the fix read,
//!   and writing the corrected bytes into its journal.
//! - `putting_corrections_into_the_private_index.rs`:
//!   installing a direct fix's corrections into the worktree,
//!   all or none.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // putting_corrected_files_into_the_private_index/index.ts: one `export * from './file'` per module below.
//! ```

/// The correction an install is given,
///  the site it prepared,
///  and what it leaves for the person.
pub mod direct_fix_install_records;

/// Proving every selected file still holds the bytes the fix read,
///  and writing the corrected bytes into its journal.
pub mod direct_fix_install_preparing;

/// Installing a direct fix's corrections into the worktree,
///  all or none.
pub mod putting_corrections_into_the_private_index;
