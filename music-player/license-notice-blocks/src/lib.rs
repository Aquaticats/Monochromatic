//! The license-notice splitter shared by the desktop and Android music players.
//!
//! What:
//! it cuts the third-party notice text into the section titles,
//! subsection titles,
//! wrapped prose paragraphs and preformatted lines the Licenses page lists,
//! each block holding at most [`license_notice_blocks::LICENSE_BLOCK_MAX_LINES`] source lines.
//! It knows neither Slint nor Android,
//! so both apps draw one answer from one crate.
//! Why:
//! the desktop and Android players used to cut the notices differently,
//! so neither page could show all four block kinds,
//! and the format is written in one place (`package/third-party-notices/core/src/format.ts`).

/// What:
/// `pub mod license_notice_blocks;` declares the notice text splitter and its block types.
/// Why:
/// the desktop host and the Android binding need one model for what each notice block is and what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as licenseNoticeBlocks from "./license_notice_blocks";
/// ```
pub mod license_notice_blocks;

/// What:
/// `pub use license_notice_blocks::{...};` offers the splitter types and constants at the crate root.
/// Why:
/// the desktop host names `license_notice_blocks::split_license_notices` and its block types without a module hop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { LICENSE_BLOCK_MAX_LINES, LicenseBlock, LicenseBlockKind, splitLicenseNotices } from "./license_notice_blocks";
/// ```
pub use license_notice_blocks::{
    LICENSE_BLOCK_MAX_LINES,
    LicenseBlock,
    LicenseBlockKind,
    split_license_notices,
};

/// What:
/// `#[cfg(feature = "uniffi")] pub mod uniffi_ffi;` declares the UniFFI surface module.
/// Why:
/// the Android app binds to the shared splitter through UniFFI's JNI backend,
/// while the desktop app keeps calling the Rust function directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The generated binding module exports the shared function and records.
/// ```
#[cfg(feature = "uniffi")]
pub mod uniffi_ffi;

// What:
// `#[cfg(feature = "uniffi")] uniffi::setup_scaffolding!();` declares this crate's UniFFI namespace.
// Why:
// the JNI backend reads the namespace and generated scaffolding from the crate's exported metadata;
// the macro is behind the feature so the desktop builds no UniFFI code.
//
// In TS you'd write (pseudocode):
// ```ts
// // No direct equivalent: the binding generator reads the module's exported metadata instead.
// ```
#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();

/// Unit tests of the notice text splitter,
/// in the sidecar file `license_notice_blocks_tests.rs`.
/// What:
/// `#[cfg(test)] #[path = ...] mod tests;` compiles that file only for tests.
/// Why:
/// the splitter rules are checked without a window or Android type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./license_notice_blocks_tests";
/// ```
#[cfg(test)]
#[path = "license_notice_blocks_tests.rs"]
mod tests;
