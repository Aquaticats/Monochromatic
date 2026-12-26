//! Tests of the Windows pipe request format and gathered path order.

/// Imports the request codec and path sorter under test.
/// What:
///     `decode_request`,
/// `encode_request` and `sort_paths` are the functions this file tests.
/// Why:
///     The tests prove exact UTF-16 paths survive the pipe and that gathered paths have one stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeRequest, encodeRequest, sortPaths } from './wire';
/// ```
use super::wire::{
    decode_request,
    encode_request,
    sort_paths,
};
/// Imports the owned string and Windows wide-string builder.
/// What:
///     `OsString` is an owned operating-system string;
///     `OsStringExt::from_wide` builds one from raw UTF-16 units.
/// Why:
///     The lone-surrogate and long-path fixtures need units that UTF-8 cannot hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node: String.fromCharCode(...units) keeps lone surrogates.
/// ```
use std::ffi::OsString;
use std::os::windows::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The request carries paths in and out as `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///     `path_from_units` makes one owned path from exact UTF-16 units.
/// Why:
///     Fixtures with lone surrogates cannot be built from UTF-8 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathFromUnits(units: number[]): string { return String.fromCharCode(...units); }
/// ```
fn path_from_units(units: &[u16]) -> PathBuf {
    // What:     `OsString::from_wide` wraps the units without validating surrogate pairs.
    // Why:      The same units must come back from the request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return OsString.fromWide(units);
    // ```
    let text: OsString = OsString::from_wide(units);
    // What:     `.into()` converts the owned string into the owned path type.
    // Why:      The request and sorter work with paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text.into();
}

#[test]
fn paths_keep_exact_utf16_long_paths_and_lone_surrogates() {
    // What:     `long_units` is a path longer than the old 260-character limit.
    // Why:      Long paths must cross the pipe without shortening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let longUnits = Array.from('C:\\music\\', c => c.charCodeAt(0));
    // ```
    let mut long_units: Vec<u16> = "C:\\music\\".encode_utf16().collect();
    // What:     `for _ in 0..400` appends four hundred `a` units.
    // Why:      The path is well beyond the legacy path limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 400; i++) longUnits.push('a'.charCodeAt(0));
    // ```
    for _ in 0..400 {
        // What:     `long_units.push(u16::from(b'a'))` adds one unit.
        // Why:      The long path stays a plain path for comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // longUnits.push(97);
        // ```
        long_units.push(u16::from(b'a'));
    }
    // What:     `long_units.extend("\\long.flac".encode_utf16())` ends the long path with a file name.
    // Why:      It looks like a song path while being longer than 260 units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // longUnits.push(...Array.from('\\long.flac', c => c.charCodeAt(0)));
    // ```
    long_units.extend("\\long.flac".encode_utf16());
    // What:     `surrogate_units` is a path with one lone high and one lone low surrogate.
    // Why:      Exact UTF-16 must not turn them into replacement characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const surrogateUnits = [67, 58, 92, 0xd800, 97, 0xdc00, 46, 102, 108, 97, 99];
    // ```
    let surrogate_units: Vec<u16> = vec![
        u16::from(b'C'),
        u16::from(b':'),
        u16::from(b'\\'),
        0xD800,
        u16::from(b'a'),
        0xDC00,
        u16::from(b'.'),
        u16::from(b'f'),
        u16::from(b'l'),
        u16::from(b'a'),
        u16::from(b'c'),
    ];
    // What:     `paths` is the two fixture paths.
    // Why:      One encode/decode round trip checks both rules together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = [pathFromUnits(longUnits), pathFromUnits(surrogateUnits)];
    // ```
    let paths: Vec<PathBuf> = vec![
        path_from_units(&long_units),
        path_from_units(&surrogate_units),
    ];
    // What:     `bytes` is the encoded request.
    // Why:      The decoder must rebuild the same paths from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = encodeRequest(paths);
    // ```
    let bytes: Vec<u8> = encode_request(&paths, true, false);
    // What:     `decoded` is the decoded request.
    // Why:      Comparing exact units proves no lossy conversion happened, and the playing flag survives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded = decodeRequest(new Uint8Array(bytes));
    // ```
    let decoded = decode_request(&bytes).expect("the encoded request decodes");
    // What:     `assert_eq!(decoded.paths.len(), paths.len())` checks both paths arrived.
    // Why:      A missing path would hide the exactness check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded.paths.length).toBe(paths.length);
    // ```
    assert_eq!(decoded.paths.len(), paths.len());
    // What:     Asserts the start-playing flag survived the round trip.
    // Why:      `--start-playing` reaches the running player through this request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded.startPlaying).toBe(true);
    // ```
    assert!(
        decoded.start_playing,
        "the start-playing flag survives the request"
    );
    assert!(
        !decoded.complete,
        "an ordinary request is not a complete dropped list"
    );
    // What:     `for (left, right) in paths.iter().zip(decoded.paths.iter())` compares each path pair.
    // Why:      The exact UTF-16 units are what the rule requires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < paths.length; i++) expect(units(decoded.paths[i])).toEqual(units(paths[i]));
    // ```
    for (left, right) in paths.iter().zip(decoded.paths.iter()) {
        // What:     `left_units` and `right_units` collect the two exact unit lists.
        // Why:      Comparing units catches replacement characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const leftUnits = Array.from(left); const rightUnits = Array.from(right);
        // ```
        let left_units: Vec<u16> = left.as_os_str().encode_wide().collect();
        let right_units: Vec<u16> = right.as_os_str().encode_wide().collect();
        // What:     Asserts the two exact UTF-16 unit lists are equal.
        // Why:      Long paths and lone surrogates must arrive unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(rightUnits).toEqual(leftUnits);
        // ```
        assert_eq!(right_units, left_units);
    }
}

#[test]
fn gathered_paths_sort_by_case_folded_utf16_order() {
    // What:     `paths` is three names whose letter case and numbers differ.
    // Why:      The combined Explorer selection must come out in one readable order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = ['C:\\Music\\song 10.flac', 'C:\\Music\\Song 2.flac', 'C:\\Music\\song 1.flac'];
    // ```
    let mut paths: Vec<PathBuf> = vec![
        PathBuf::from("C:\\Music\\song 10.flac"),
        PathBuf::from("C:\\Music\\Song 2.flac"),
        PathBuf::from("C:\\Music\\song 1.flac"),
    ];
    // What:     Sorts the paths by case-folded UTF-16 units.
    // Why:      The order ignores the case Explorer does not show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sortPaths(paths);
    // ```
    sort_paths(&mut paths);
    // What:     `expected` is the expected sorted order.
    // Why:      Comparing whole paths checks both case folding and lexical order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = ['C:\\Music\\song 1.flac', 'C:\\Music\\song 10.flac', 'C:\\Music\\Song 2.flac'];
    // ```
    let expected: Vec<PathBuf> = vec![
        PathBuf::from("C:\\Music\\song 1.flac"),
        PathBuf::from("C:\\Music\\song 10.flac"),
        PathBuf::from("C:\\Music\\Song 2.flac"),
    ];
    // What:     Asserts the sorted list equals the expected order.
    // Why:      The twenty-song list's order is decided here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(paths).toEqual(expected);
    // ```
    assert_eq!(paths, expected);
}
