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
/// What:
/// `pub fn license_block_max_lines() -> u32` exposes the block line limit to Kotlin.
/// Why:
/// Android's instrumented notice check asserts that no block exceeds the limit without copying its number;
/// `u32` is the 32-bit unsigned whole number UniFFI exports directly (siblings `u8`,
/// `u64` and `i32`),
/// wide enough for any line limit and matching Kotlin's `Int`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function licenseBlockMaxLines(): number { return LICENSE_BLOCK_MAX_LINES; }
/// ```
#[uniffi::export]
pub fn license_block_max_lines() -> u32 {
    // What: widen the crate's `usize` limit to the 32-bit number Kotlin receives.
    // Why:  UniFFI exports `u32` as Kotlin's `Int`, while `usize` has no direct UniFFI mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return LICENSE_BLOCK_MAX_LINES;
    // ```
    return crate::LICENSE_BLOCK_MAX_LINES as u32;
}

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
