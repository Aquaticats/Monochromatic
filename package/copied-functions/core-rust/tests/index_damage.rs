//! Controls for damaged index bytes:
//! cuts,
//! changed bytes and foreign versions.

/// Import the public index calls and the unreadable answer.
/// What:
///     These are the calls a caller uses when it may meet a damaged index.
/// Why:
///     The tests drive only the public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IndexUnreadable, buildIndex, openIndex, type IndexedFile } from '../src/index.ts';
/// ```
use monochromatic_copied_functions::{
    Function,
    IndexUnreadable,
    IndexedFile,
    build_index,
    open_index,
};

/// What:
///     A named checksum shared by two indexed functions.
/// Why:
///     Mutation tests need both a hit and a second place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_CHECKSUM = 0x5151;
/// ```
const SHARED_CHECKSUM: u64 = 0x5151;

/// What:
///     A named checksum for one unique indexed function.
/// Why:
///     Mutation tests need a second search target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOLO_CHECKSUM = 0x5252;
/// ```
const SOLO_CHECKSUM: u64 = 0x5252;

/// What:
///     A named declaration line used by these test functions.
/// Why:
///     Place records carry one-based line numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE = 4;
/// ```
const LINE: usize = 4;

/// What:
///     Builds one `Function` record with a checksum and line.
/// Why:
///     Damage tests need records without scanning source text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionRecord(checksum: bigint, line: number): FunctionRecord
/// ```
fn function_record(
    checksum: u64,
    first_line: usize,
) -> Function {
    return Function {
        name: String::from("recorded"),
        first_line,
        code_lines: first_line,
        body_checksum: checksum,
    };
}

/// What:
///     Builds a small index used by the damage controls.
/// Why:
///     Every damage case mutates a copy of the same valid bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sampleIndex(): Uint8Array
/// ```
fn sample_index() -> Vec<u8> {
    let files = [
        IndexedFile {
            path: b"src/a.rs".to_vec(),
            functions: vec![function_record(SHARED_CHECKSUM, LINE)],
        },
        IndexedFile {
            path: b"src/b.rs".to_vec(),
            functions: vec![function_record(SHARED_CHECKSUM, LINE + 1)],
        },
        IndexedFile {
            path: b"src/c.rs".to_vec(),
            functions: vec![function_record(SOLO_CHECKSUM, LINE + 2)],
        },
    ];
    return build_index(&files, b"damage-commit");
}

/// What:
///     The incoming files used to make queries read indexed places.
/// Why:
///     A changed path does not exclude index places of other paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function incomingFiles(): IndexedFile[]
/// ```
fn incoming_files() -> [IndexedFile; 1] {
    return [IndexedFile {
        path: b"src/incoming.rs".to_vec(),
        functions: vec![
            function_record(SHARED_CHECKSUM, LINE + 10),
            function_record(SOLO_CHECKSUM, LINE + 11),
        ],
    }];
}

/// What:
///     All other places found in a valid sample index.
/// Why:
///     A damaged index must never return a place outside this set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baselinePlaces(): FunctionPlace[]
/// ```
fn baseline_places() -> Vec<monochromatic_copied_functions::FunctionPlace> {
    let bytes = sample_index();
    let mut index = match open_index(bytes.as_slice()) {
        Ok(value) => value,
        Err(error) => panic!("sample index must open: {error:?}"),
    };
    let copies = match index.find_copies(&incoming_files()) {
        Ok(value) => value,
        Err(error) => panic!("sample query must succeed: {error:?}"),
    };
    let mut places = Vec::new();
    for copy in copies {
        for place in copy.other_places {
            places.push(place);
        }
    }
    return places;
}

#[test]
fn cutting_an_index_at_every_length_is_unreadable() {
    let bytes = sample_index();
    for cut in 0..bytes.len() {
        let result = open_index(&bytes[..cut]);
        assert!(
            matches!(result, Err(IndexUnreadable)),
            "cut at {cut} must be unreadable",
        );
    }
}

#[test]
fn changing_any_single_byte_never_panics_and_never_names_a_wrong_place() {
    let original = sample_index();
    let allowed = baseline_places();
    for position in 0..original.len() {
        let mut changed = original.clone();
        changed[position] ^= 0x5a;
        let opened = open_index(changed.as_slice());
        let Ok(mut index) = opened else {
            continue;
        };
        let found = index.find_copies(&incoming_files());
        let Ok(copies) = found else {
            continue;
        };
        for copy in copies {
            for place in copy.other_places {
                assert!(
                    allowed.contains(&place),
                    "byte {position} changed must not name place {place:?}",
                );
            }
        }
    }
}

#[test]
fn another_format_version_is_unreadable() {
    let mut bytes = sample_index();
    let version_offset = 8;
    bytes[version_offset] = 2;
    let result = open_index(bytes.as_slice());
    assert!(matches!(result, Err(IndexUnreadable)));
}
