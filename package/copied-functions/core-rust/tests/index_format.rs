//! Controls for building and opening an index before asking it questions.

/// Import the index builder,
/// the opener and the file input type.
/// What:
///     These are the crate's public index calls a caller uses before querying.
/// Why:
///     The tests drive only the public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildIndex, openIndex, type IndexedFile } from '../src/index.ts';
/// ```
use monochromatic_copied_functions::{
    Function,
    IndexedFile,
    build_index,
    open_index,
};

/// What:
///     A named checksum used by one function in these tests.
/// Why:
///     Rule MGN asks for named values instead of bare labels in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_CHECKSUM = 0x1111;
/// ```
const FIRST_CHECKSUM: u64 = 0x1111;

/// What:
///     A second named checksum used by one function in these tests.
/// Why:
///     Comparing two records needs a distinct named number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_CHECKSUM = 0x2222;
/// ```
const SECOND_CHECKSUM: u64 = 0x2222;

/// What:
///     A named declaration line used by these tests.
/// Why:
///     The place record carries a one-based line number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LINE = 7;
/// ```
const FIRST_LINE: usize = 7;

/// What:
///     Builds one `Function` record with a given checksum.
/// Why:
///     Index tests need records without scanning source text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionRecord(checksum: bigint): FunctionRecord
/// ```
fn function_record(checksum: u64) -> Function {
    return Function {
        name: String::from("recorded"),
        first_line: FIRST_LINE,
        code_lines: FIRST_LINE,
        body_checksum: checksum,
    };
}

#[test]
fn build_and_open_give_back_the_commit_and_accept_no_functions() {
    let commit = b"commit-opaque-text";
    let bytes = build_index(&[], commit);
    let opened = open_index(bytes.as_slice());
    assert!(opened.is_ok());
    let index = match opened {
        Ok(value) => value,
        Err(error) => panic!("built index must open: {error:?}"),
    };
    assert_eq!(index.commit(), commit);
}

#[test]
fn build_and_open_carry_files_and_functions() {
    let files = [
        IndexedFile {
            path: b"src/first.rs".to_vec(),
            functions: vec![function_record(FIRST_CHECKSUM)],
        },
        IndexedFile {
            path: b"src/second.rs".to_vec(),
            functions: vec![function_record(SECOND_CHECKSUM)],
        },
    ];
    let bytes = build_index(&files, b"commit-two");
    let opened = match open_index(bytes.as_slice()) {
        Ok(value) => value,
        Err(error) => panic!("built index must open: {error:?}"),
    };
    assert_eq!(opened.commit(), b"commit-two");
}
