//! Computes SHA-1 and SHA-256 of bytes,
//! written out in full.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `sha_1_and_sha_256.rs`:
//!   SHA-1 and SHA-256,
//!   for the checksum of a rewritten Git index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sha_1_and_sha_256_of_bytes/index.ts: one `export * from './file'` per module below.
//! ```
/// SHA-1 and SHA-256,
/// for the checksum of a rewritten Git index.
#[cfg(target_os = "linux")]
pub mod sha_1_and_sha_256;
