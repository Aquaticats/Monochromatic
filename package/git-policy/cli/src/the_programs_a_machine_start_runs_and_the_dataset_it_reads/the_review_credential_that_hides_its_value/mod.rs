//! The gateway credential a standards review carries from the wrapper to the service,
//! a value that prints as redacted and takes an explicit call to read,
//! which is read from the wrapper's own environment and travels only in the in-memory work message over the user-only socket.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_review_key.rs`:
//!   the standards-review credential:
//!   redacted when printed,
//!   read from the wrapper's environment,
//!   sent in the work message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_review_credential_that_hides_its_value/index.ts: one `export * from './file'` per module below.
//! ```
/// The standards-review credential:
/// redacted when printed,
/// read from the wrapper's environment,
/// sent in the work message.
pub mod service_review_key;
