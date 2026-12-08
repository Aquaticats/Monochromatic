//! Reviews landed commits against the written standards with one HTTPS call and keeps the log of the answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `review_gateway_credential.rs`:
//!   the standards-review credential:
//!   redacted when printed,
//!   read from the wrapper's environment,
//!   sent in the work message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reviewing_landed_commits_against_standards/index.ts: one `export * from './file'` per module below.
//! ```
/// The standards-review credential:
/// redacted when printed,
/// read from the wrapper's environment,
/// sent in the work message.
pub mod review_gateway_credential;
