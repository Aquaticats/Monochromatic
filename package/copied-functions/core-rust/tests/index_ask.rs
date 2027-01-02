//! Controls for asking which committed functions stand elsewhere.

/// Import the public index calls and record type.
/// What:
///     These are the calls a caller uses to build,
///     open and ask an index.
/// Why:
///     The tests drive only the public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildIndex, openIndex, type FunctionRecord, type IndexedFile } from '../src/index.ts';
/// ```
use monochromatic_copied_functions::{
    Function,
    IndexedFile,
    build_index,
    open_index,
};

/// What:
///     A checksum shared by the copied functions in these tests.
/// Why:
///     Rule MGN asks for named values instead of bare numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COPIED_CHECKSUM = 0x3333;
/// ```
const COPIED_CHECKSUM: u64 = 0x3333;

/// What:
///     A checksum unique to one function in these tests.
/// Why:
///     The solo function must not be reported as a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOLO_CHECKSUM = 0x4444;
/// ```
const SOLO_CHECKSUM: u64 = 0x4444;

/// What:
///     A named declaration line for the older indexed place.
/// Why:
///     The answer must carry the indexed line number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_LINE = 11;
/// ```
const OLD_LINE: usize = 11;

/// What:
///     A named declaration line for the incoming function.
/// Why:
///     The answer names the incoming function's own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEW_LINE = 23;
/// ```
const NEW_LINE: usize = 23;

/// What:
///     Builds one `Function` record with a given checksum and line.
/// Why:
///     Index tests need records without scanning source text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionRecord(name: string, checksum: bigint, line: number): FunctionRecord
/// ```
fn function_record(
    name: &str,
    checksum: u64,
    first_line: usize,
) -> Function {
    return Function {
        name: String::from(name),
        first_line,
        code_lines: first_line,
        body_checksum: checksum,
    };
}

#[test]
fn an_index_match_names_its_place_and_skips_the_same_path() {
    let indexed = [
        IndexedFile {
            path: b"src/old.rs".to_vec(),
            functions: vec![function_record("old", COPIED_CHECKSUM, OLD_LINE)],
        },
        IndexedFile {
            path: vec![0xff_u8, b'/', b'x'],
            functions: vec![function_record("other", COPIED_CHECKSUM, OLD_LINE + 1)],
        },
    ];
    let bytes = build_index(&indexed, b"old-commit");
    let mut index = match open_index(bytes.as_slice()) {
        Ok(value) => value,
        Err(error) => panic!("built index must open: {error:?}"),
    };
    let incoming = [IndexedFile {
        path: b"src/old.rs".to_vec(),
        functions: vec![function_record("new", COPIED_CHECKSUM, NEW_LINE)],
    }];
    let copies = match index.find_copies(&incoming) {
        Ok(value) => value,
        Err(error) => panic!("query must read an intact index: {error:?}"),
    };
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].path, b"src/old.rs");
    assert_eq!(copies[0].function.first_line, NEW_LINE);
    assert_eq!(copies[0].other_places.len(), 1);
    assert_eq!(copies[0].other_places[0].path, vec![0xff_u8, b'/', b'x']);
    assert_eq!(copies[0].other_places[0].first_line, OLD_LINE + 1);
    assert_eq!(copies[0].other_places[0].body_checksum, COPIED_CHECKSUM);
}

#[test]
fn an_empty_index_still_finds_two_copies_within_one_commit() {
    let bytes = build_index(&[], b"empty");
    let mut index = match open_index(bytes.as_slice()) {
        Ok(value) => value,
        Err(error) => panic!("built index must open: {error:?}"),
    };
    let incoming = [
        IndexedFile {
            path: b"src/first.rs".to_vec(),
            functions: vec![function_record("first", COPIED_CHECKSUM, NEW_LINE)],
        },
        IndexedFile {
            path: b"src/second.rs".to_vec(),
            functions: vec![function_record("second", COPIED_CHECKSUM, NEW_LINE + 1)],
        },
        IndexedFile {
            path: b"src/solo.rs".to_vec(),
            functions: vec![function_record("solo", SOLO_CHECKSUM, NEW_LINE + 2)],
        },
    ];
    let copies = match index.find_copies(&incoming) {
        Ok(value) => value,
        Err(error) => panic!("query must read an intact index: {error:?}"),
    };
    assert_eq!(copies.len(), 2);
    assert_eq!(copies[0].function.name, "first");
    assert_eq!(copies[0].other_places.len(), 1);
    assert_eq!(copies[0].other_places[0].path, b"src/second.rs");
    assert_eq!(copies[1].function.name, "second");
    assert_eq!(copies[1].other_places.len(), 1);
    assert_eq!(copies[1].other_places[0].path, b"src/first.rs");
}
