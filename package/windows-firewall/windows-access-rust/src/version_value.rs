//! What:
//!     Small value helpers for reading a file's version resource and for decoding wide text.
//! Why:
//!     They contain no Windows calls,
//!     so their choices are tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function chooseTranslation(bytes: Uint8Array): [number, number] | undefined
//! export function productNameQuery(language: number, codepage: number): string
//! export function stringFromWideUnits(units: Uint16Array): string
//! ```

/// What:
///     `choose_translation` reads the first `(language, codepage)` pair from
///     the bytes of a version resource's `Translation` value.
///     It returns `Option<(u16, u16)>`:
///     a pair of 16-bit unsigned numbers or nothing;
///     its sibling `(u16, u16)` would need a sentinel for an empty table.
/// Why:
///     Windows stores each translation as four little-endian bytes,
///     and the query path needs those two numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chooseTranslation(bytes: Uint8Array): [number, number] | undefined
/// ```
pub fn choose_translation(bytes: &[u8]) -> Option<(u16, u16)> {
    // `get(..4)` returns nothing when fewer than four bytes exist.
    let head: &[u8] = bytes.get(..4)?;
    let language: u16 = u16::from_le_bytes([head[0], head[1]]);
    let codepage: u16 = u16::from_le_bytes([head[2], head[3]]);
    return Some((language, codepage));
}

/// What:
///     `product_name_query` builds the version-query path for a file's `ProductName` string.
///     It returns owned `String` because the path is formatted from two numbers.
/// Why:
///     `VerQueryValueW` takes this exact backslash-separated path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function productNameQuery(language: number, codepage: number): string
/// ```
pub fn product_name_query(
    language: u16,
    codepage: u16,
) -> String {
    // `format!` writes four uppercase hex digits for each number, as Windows names the block.
    return format!("\\StringFileInfo\\{language:04X}{codepage:04X}\\ProductName");
}

/// What:
///     `is_zero_unit` says whether one UTF-16 unit is the terminator zero.
/// Why:
///     The wide-string decoder stops at the first zero unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZeroUnit(unit: number): boolean { return unit === 0; }
/// ```
fn is_zero_unit(unit: &u16) -> bool {
    return *unit == 0;
}

/// What:
///     `string_from_wide_units` turns UTF-16 code units into owned Rust text,
///     stopping at the first zero unit and replacing unpaired surrogates safely.
///     `String` owns the decoded text;
///     its sibling `&str` cannot borrow from a temporary decode.
/// Why:
///     Windows version resources and shell paths arrive as UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringFromWideUnits(units: Uint16Array): string
/// ```
pub fn string_from_wide_units(units: &[u16]) -> String {
    // `position` finds the first zero unit; `unwrap_or` uses the whole slice when none exists.
    let end: usize = units.iter().position(is_zero_unit).unwrap_or(units.len());
    let body: &[u16] = &units[..end];
    // `String::from_utf16_lossy` decodes UTF-16 and substitutes U+FFFD for unpaired surrogates.
    return String::from_utf16_lossy(body);
}

/// What:
///     `mod tests` declares `src/version_value_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls cover the translation table,
///     the product name query and wide-text decoding with an unpaired surrogate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `version_value_tests.rs` beside `version_value.rs`.
/// ```
#[cfg(test)]
#[path = "version_value_tests.rs"]
mod tests;
