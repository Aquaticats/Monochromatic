//! The lower-case SHA-256 hexadecimal text of one or more texts fed in order as one digest.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hex_of_parts.rs`:
//!   the hexadecimal text of the parts fed into one sha256.

/// Declare the file that builds the hexadecimal text.
mod hex_of_parts;

/// Re-export the hexadecimal text builder:
/// the names of a run and the lock pins both hash with it.
pub(crate) use hex_of_parts::sha256_hex_of_parts;
