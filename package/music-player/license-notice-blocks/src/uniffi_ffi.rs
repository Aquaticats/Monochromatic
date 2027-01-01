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
/// `pub struct LicenseNoticeTexts { kinds, texts }` is the whole notice split as two parallel lists.
/// Why:
/// Android draws only the blocks in view,
/// so sending one byte per block's kind and the texts without a record object per block avoids building
/// thousands of block records before the page opens;
/// `Vec<u8>` carries the kind codes (siblings `Vec<u16>` and `Vec<u32>`),
/// one byte each,
/// and `Vec<String>` carries owned texts (sibling `Vec<&str>`,
/// which cannot cross UniFFI).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LicenseNoticeTexts = { kinds: Uint8Array; texts: string[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LicenseNoticeTexts {
    /// One kind code per block:
    /// 0 section,
    /// 1 subsection,
    /// 2 prose,
    /// 3 lines.
    pub kinds: Vec<u8>,
    /// Each block's text,
    /// in the same order as `kinds`.
    pub texts: Vec<String>,
}

/// What:
/// `fn kind_code(kind: &LicenseBlockKind) -> u8` maps one shared block kind to its one-byte Kotlin code.
/// Why:
/// the compact list carries a byte per block instead of one enum object per block.
/// `&LicenseBlockKind` borrows the kind (sibling `LicenseBlockKind`,
/// which would move it);
/// `u8` is one byte,
/// enough for the four kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindCode(kind: LicenseBlockKind): number { return kind === "section" ? 0 : kind === "subsection" ? 1 : kind === "prose" ? 2 : 3; }
/// ```
fn kind_code(kind: &crate::LicenseBlockKind) -> u8 {
    // Give each shared kind the code Android maps back to its generated page kind.
    return match kind {
        crate::LicenseBlockKind::Section => 0,
        crate::LicenseBlockKind::Subsection => 1,
        crate::LicenseBlockKind::Prose => 2,
        crate::LicenseBlockKind::Lines => 3,
    };
}

/// What:
/// `pub fn split_license_notice_texts(notices: String) -> LicenseNoticeTexts` exposes the splitter as parallel lists.
/// Why:
/// Android wraps these in a lazy list that makes one page block record when a row is drawn,
/// so a 10,801-block notice opens without allocating 10,801 intermediate records.
/// `String` is owned text (sibling `&str`);
/// `LicenseNoticeTexts` is the exported parallel-list record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function splitLicenseNoticeTexts(notices: string): LicenseNoticeTexts {
///   const blocks = splitLicenseNoticesImpl(notices);
///   return { kinds: Uint8Array.from(blocks.map((b) => kindCode(b.kind))), texts: blocks.map((b) => b.text) };
/// }
/// ```
#[uniffi::export]
pub fn split_license_notice_texts(notices: String) -> LicenseNoticeTexts {
    // Split the text once with the shared splitter.
    let blocks: Vec<LicenseBlock> = crate::license_notice_blocks::split_license_notices(&notices);
    // One kind byte and one text per block, in file order.
    let mut kinds: Vec<u8> = Vec::with_capacity(blocks.len());
    // The block texts, moved out of the records so no text is copied twice.
    let mut texts: Vec<String> = Vec::with_capacity(blocks.len());
    for block in blocks {
        kinds.push(kind_code(&block.kind));
        texts.push(block.text);
    }
    // Hand Kotlin the two parallel lists in one record.
    return LicenseNoticeTexts {
        kinds,
        texts,
    };
}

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
