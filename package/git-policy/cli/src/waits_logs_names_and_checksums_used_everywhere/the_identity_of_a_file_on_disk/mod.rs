//! What:
//!  The identity an unchanged file keeps on disk,
//!  read from its metadata.
//! Why:
//!  A file is replaced only while it still has the identity a check recorded,
//!  so the fields and their reading stand in one place.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `file_identity.rs`:
//!   the identity an unchanged file keeps on disk,
//!   read from its metadata.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_identity_of_a_file_on_disk/index.ts: one `export * from './file'` per module below.
//! ```
/// The identity an unchanged file keeps on disk,
/// read from its metadata.
pub mod file_identity;
