//! UniFFI surface of the shared license-notice splitter behind the `uniffi` feature.
//!
//! What:
//! `split_license_notices` exposes the one-pass splitter to Kotlin,
//! returning each block's kind and text as generated records.
//! Why:
//! Android reads the whole notice asset once and asks the shared crate for every block in one call,
//! so the two apps cannot drift in how they cut the notices.

/// What:
/// `use crate::license_notice_blocks::LicenseBlock;` imports the block record UniFFI exports to Kotlin.
/// Why:
/// each returned block crosses the boundary with the same kind and text the desktop draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LicenseBlock } from "./license_notice_blocks";
/// ```
use crate::license_notice_blocks::LicenseBlock;

/// What:
/// `pub fn split_license_notices(notices: String) -> Vec<LicenseBlock>` exposes the splitter to Kotlin.
/// Why:
/// UniFFI passes Kotlin's `String` by value as an owned `String`,
/// and returns the whole block list in one boundary call.
/// `String` is owned text (sibling `&str`,
/// which borrows);
/// `Vec<LicenseBlock>` is the growable block list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function splitLicenseNotices(notices: string): LicenseBlock[] { return splitLicenseNoticesImpl(notices); }
/// ```
#[uniffi::export]
pub fn split_license_notices(notices: String) -> Vec<LicenseBlock> {
    // What: delegate to the crate's own splitter with the borrowed text.
    // Why:  one implementation serves both apps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return splitLicenseNoticesImpl(notices);
    // ```
    return crate::license_notice_blocks::split_license_notices(&notices);
}
