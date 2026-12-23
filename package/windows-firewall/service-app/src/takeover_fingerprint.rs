//! What:
//!     The shared file fingerprint of one program's bytes,
//!     re-exported from rule-core so the service and the console use one hash.
//! Why:
//!     The console checks the wfwc-svc.exe fingerprint and takeover checks staged and active programs with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { FileFingerprint, fingerprintBytes, fingerprintFile } from 'wfwc-rule-core';
//! ```

/// What:
///     `FileFingerprint` is the byte length and SHA-256 digest of one program file.
/// Why:
///     Takeover stores it in the journal and compares it at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from 'wfwc-rule-core';
/// ```
pub use wfwc_rule_core::FileFingerprint;
/// What:
///     `fingerprint_bytes` hashes one byte slice.
/// Why:
///     The console and takeover hash the same bytes with one function.
pub use wfwc_rule_core::fingerprint_bytes;
/// What:
///     `fingerprint_file` reads one file and returns its fingerprint.
/// Why:
///     Takeover hashes staged and active program files through one helper.
pub use wfwc_rule_core::fingerprint_file;

/// What:
///     `mod tests` declares the sidecar fingerprint control kept beside this re-export.
/// Why:
///     The hash is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_fingerprint_tests.rs` beside `takeover_fingerprint.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_fingerprint_tests.rs"]
mod tests;
