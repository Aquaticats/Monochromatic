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
///     `fingerprint_bytes` hashes one byte slice into a `FileFingerprint` (length and SHA-256 digest).
/// Why:
///     This crate re-exports it so its own controls can hash fixed byte strings,
///     and callers that already hold bytes hash them through the same rule-core function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fingerprintBytes } from 'wfwc_rule_core';
/// ```
pub use wfwc_rule_core::fingerprint_bytes;
/// What:
///     `fingerprint_file` reads one file and returns its `FileFingerprint`.
/// Why:
///     Takeover hashes the staged and active service program with this re-exported rule-core helper,
///     so the two fingerprints compare equal only for identical bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fingerprintFile } from 'wfwc_rule_core';
/// ```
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
