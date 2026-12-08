//! Runs the repository scanner over those bytes and names its failures.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_forbidden_strings_scanner.rs`:
//!   the linked forbidden-strings scanner:
//!   one load per invocation,
//!   typed redacted findings.
//! - `which_rules_files_the_scanner_loads.rs`:
//!   rules-file precedence and which candidates the scanner is given.
//! - `content_the_parent_commit_already_has.rs`:
//!   which candidates hold content that a parent commit's tree already holds,
//!   found by exact object name.
//! - `scanning_one_version.rs`:
//!   one scan pass over a candidate version's exact bytes.
//! - `failure_codes_of_scanning.rs`:
//!   which engine failure code each candidate and scanner failure carries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scanning_those_bytes_for_forbidden_strings/index.ts: one `export * from './file'` per module below.
//! ```
/// Which candidates hold content that a parent commit's tree already holds,
///  found by exact object name.
pub mod content_the_parent_commit_already_has;

/// The linked forbidden-strings scanner:
///  one load per invocation,
///  typed redacted findings.
pub mod the_forbidden_strings_scanner;

/// Rules-file precedence and which candidates the scanner is given.
pub mod which_rules_files_the_scanner_loads;

/// One scan pass over a candidate version's exact bytes.
pub mod scanning_one_version;

/// Which engine failure code each candidate and scanner failure carries.
pub mod failure_codes_of_scanning;

/// Process isolation and rule fixtures for scanner controls;
///  never in the release build.
#[cfg(test)]
pub(crate) mod scanner_test_support;
