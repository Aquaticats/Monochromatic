//! Path fixtures for the drop target tests.

use std::ffi::OsString;
use std::os::windows::ffi::{
    OsStrExt,
    OsStringExt,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `path_from_units` builds one path from exact UTF-16 code units.
///     `units` is a borrowed slice of those units.
/// Why:
///     Test fixtures with lone surrogates cannot be written as UTF-8 strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathFromUnits(units: number[]): string { return String.fromCharCode(...units); }
/// ```
pub(super) fn path_from_units(units: &[u16]) -> PathBuf {
    // What:     `text` is the operating-system string built from the units.
    // Why:      `PathBuf` wraps an owned `OsString`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = String.fromCharCode(...units);
    // ```
    let text: OsString = OsString::from_wide(units);
    // What:     Returns the owned path.
    // Why:      The drop target's result is a list of owned paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return PathBuf::from(text);
}

/// What:
///     `units_of` gives one path's exact UTF-16 code units.
/// Why:
///     Comparing units proves lone surrogates were not replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitsOf(path: string): number[] { return Array.from(path, c => c.charCodeAt(0)); }
/// ```
pub(super) fn units_of(path: &Path) -> Vec<u16> {
    // What:     Collects the path's wide units.
    // Why:      The exact unit list is compared with the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...path].map((c) => c.charCodeAt(0));
    // ```
    return path.as_os_str().encode_wide().collect();
}

/// What:
///     `utf16` encodes a Rust string as UTF-16 units for a fixture path.
/// Why:
///     The fake data object takes units rather than text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const utf16 = (text: string): number[] => Array.from(text, c => c.charCodeAt(0));
/// ```
pub(super) fn utf16(text: &str) -> Vec<u16> {
    // What:     Returns the text's UTF-16 code units.
    // Why:      Every fixture path is built in the same unit form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Array.from(text, (c) => c.charCodeAt(0));
    // ```
    return text.encode_utf16().collect();
}
