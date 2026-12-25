//! What:
//! Puts real values into a request in the place of stand-ins.
//! Why:
//! This is the only place where a secret leaves the store for a site.
//! It happens only where the rules say that this site expects this secret.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `replacing_stand_ins.rs`
//! - `a_store_for_tests.rs`
//! - `in_headers.rs`
//! - `in_addresses.rs`
//! - `in_texts.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './replacing_stand_ins';
//! export * from './in_headers';
//! export * from './in_addresses';
//! export * from './in_texts';
//! ```

/// Replaces the stand-ins in one text,
/// if the rules allow it there.
pub mod replacing_stand_ins;

/// A small store with rules and secrets,
/// which the tests of this folder share.
#[cfg(test)]
pub mod a_store_for_tests;

/// Goes through the headers of a request.
pub mod in_headers;

/// Goes through the path and the fields of an address.
pub mod in_addresses;

/// Goes through the fields of a JSON text or a form.
pub mod in_texts;
