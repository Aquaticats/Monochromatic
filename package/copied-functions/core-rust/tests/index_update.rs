//! Controls for bringing an index forward and comparing it with a fresh build.

/// Import the public index calls and input type.
/// What:
///     These are the calls a caller uses to build,
///     open and bring an index forward.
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
///     A named checksum for the first function in these tests.
/// Why:
///     Rule MGN asks for named values instead of bare numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKSUM_A = 0xaa;
/// ```
const CHECKSUM_A: u64 = 0xaa;

/// What:
///     A named checksum for the changed function in these tests.
/// Why:
///     The old checksum must disappear when the file is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKSUM_B = 0xbb;
/// ```
const CHECKSUM_B: u64 = 0xbb;

/// What:
///     A named checksum for the gone file's function in these tests.
/// Why:
///     The gone path must leave no place behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKSUM_GONE = 0xcc;
/// ```
const CHECKSUM_GONE: u64 = 0xcc;

/// What:
///     A named checksum for the renamed file's function in these tests.
/// Why:
///     Rename keeps the function under the new path only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKSUM_RENAMED = 0xdd;
/// ```
const CHECKSUM_RENAMED: u64 = 0xdd;

/// What:
///     A named checksum for the newly added file's function in these tests.
/// Why:
///     The new path must enter the index on update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKSUM_NEW = 0xee;
/// ```
const CHECKSUM_NEW: u64 = 0xee;

/// What:
///     A named first line used by these test functions.
/// Why:
///     Place records carry one-based line numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE = 5;
/// ```
const LINE: usize = 5;

/// What:
///     Builds one `Function` record with a given name and checksum.
/// Why:
///     Update tests need records without scanning source text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionRecord(name: string, checksum: bigint): FunctionRecord
/// ```
fn function_record(
    name: &str,
    checksum: u64,
) -> Function {
    return Function {
        name: String::from(name),
        first_line: LINE,
        code_lines: LINE,
        body_checksum: checksum,
    };
}

/// What:
///     Builds one `IndexedFile` with a path and one function.
/// Why:
///     Each update case names a path and the function it now holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexedFile(path: string, checksum: bigint): IndexedFile
/// ```
fn indexed_file(
    path: &str,
    checksum: u64,
) -> IndexedFile {
    return IndexedFile {
        path: path.as_bytes().to_vec(),
        functions: vec![function_record(path, checksum)],
    };
}

/// What:
///     Runs one update from the same initial index and compares it with a fresh build.
/// Why:
///     Every case keeps the postcondition that brought-forward bytes equal fresh-build bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertUpdateEqualsBuild(initial: IndexedFile[], changed: IndexedFile[], removed: string[], commit: string): void
/// ```
fn assert_update_equals_build(
    initial: &[IndexedFile],
    changed: &[IndexedFile],
    removed: &[&str],
    commit: &[u8],
) {
    let initial_bytes = build_index(initial, b"initial-commit");
    let mut index = match open_index(initial_bytes.as_slice()) {
        Ok(value) => value,
        Err(error) => panic!("initial index must open: {error:?}"),
    };
    let removed_paths: Vec<Vec<u8>> = removed
        .iter()
        .map(|path| return path.as_bytes().to_vec())
        .collect();
    let brought = match index.bring_forward(changed, &removed_paths, commit) {
        Ok(value) => value,
        Err(error) => panic!("update must read an intact index: {error:?}"),
    };
    let mut final_files: Vec<IndexedFile> = Vec::new();
    for file in initial {
        if removed.contains(&std::str::from_utf8(file.path.as_slice()).expect("test path is text"))
            || changed.iter().any(|item| return item.path == file.path)
        {
            continue;
        }
        final_files.push(file.clone());
    }
    for file in changed {
        final_files.push(file.clone());
    }
    let expected = build_index(&final_files, commit);
    assert_eq!(brought, expected);
}

#[test]
fn bringing_an_index_forward_equals_building_the_final_state() {
    let initial = [
        indexed_file("src/keep.rs", CHECKSUM_A),
        indexed_file("src/change.rs", CHECKSUM_B),
        indexed_file("src/gone.rs", CHECKSUM_GONE),
        indexed_file("src/rename_from.rs", CHECKSUM_RENAMED),
    ];
    assert_update_equals_build(
        &initial,
        &[indexed_file("src/new.rs", CHECKSUM_NEW)],
        &[],
        b"new-file",
    );
    assert_update_equals_build(
        &initial,
        &[indexed_file("src/change.rs", CHECKSUM_A)],
        &[],
        b"changed-file",
    );
    assert_update_equals_build(&initial, &[], &["src/gone.rs"], b"gone-file");
    assert_update_equals_build(
        &initial,
        &[indexed_file("src/rename_to.rs", CHECKSUM_RENAMED)],
        &["src/rename_from.rs"],
        b"renamed-file",
    );
    assert_update_equals_build(
        &initial,
        &[IndexedFile {
            path: b"src/change.rs".to_vec(),
            functions: Vec::new(),
        }],
        &[],
        b"emptied-file",
    );
}

#[test]
fn bringing_an_index_forward_carries_the_new_commit() {
    let initial = [indexed_file("src/keep.rs", CHECKSUM_A)];
    let initial_bytes = build_index(&initial, b"old-commit");
    let mut index = match open_index(initial_bytes.as_slice()) {
        Ok(value) => value,
        Err(error) => panic!("initial index must open: {error:?}"),
    };
    let brought = match index.bring_forward(&[], &[], b"new-commit") {
        Ok(value) => value,
        Err(error) => panic!("update must read an intact index: {error:?}"),
    };
    let reopened = match open_index(brought.as_slice()) {
        Ok(value) => value,
        Err(error) => panic!("brought index must open: {error:?}"),
    };
    assert_eq!(reopened.commit(), b"new-commit");
}
