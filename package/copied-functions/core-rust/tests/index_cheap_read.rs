//! Controls for how little an index query reads from a large index.

/// Import the public index calls and the reader trait.
/// What:
///     These are the calls a caller uses to open and ask an index through its own reader.
/// Why:
///     The counting reader measures what the crate asks of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildIndex, openIndex, type IndexBytes, type IndexedFile } from '../src/index.ts';
/// ```
use monochromatic_copied_functions::{
    Function,
    IndexBytes,
    IndexedFile,
    build_index,
    open_index,
};
/// What:
///     The shared counter cells a test reads after a query.
/// Why:
///     The open index owns the reader,
///     so the test keeps the counters outside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rc, RefCell } from './shared-cell.ts';
/// ```
use std::cell::RefCell;
/// What:
///     The shared counter handle type.
/// Why:
///     The test and reader must see the same counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Rc<RefCell<Counters>>
/// ```
use std::rc::Rc;

/// What:
///     The smaller number of functions in the measured index.
/// Why:
///     The larger index is ten times as large in one named step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALL_FUNCTIONS = 1_000;
/// ```
const SMALL_FUNCTIONS: usize = 1_000;

/// What:
///     How many times larger the large index is than the small one.
/// Why:
///     Rule MGN names the growth factor instead of burying it in arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROWTH_FACTOR = 10;
/// ```
const GROWTH_FACTOR: usize = 10;

/// What:
///     How many functions each measured file holds.
/// Why:
///     Paths are written once and shared by their file's places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FUNCTIONS_PER_FILE = 10;
/// ```
const FUNCTIONS_PER_FILE: usize = 10;

/// What:
///     How many changed functions are looked up in one query.
/// Why:
///     The commit check looks up the functions of a few changed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASKED_FUNCTIONS = 5;
/// ```
const ASKED_FUNCTIONS: usize = 5;

/// What:
///     A named checksum base so no test uses a bare checksum label.
/// Why:
///     Every indexed function gets a distinct stable checksum from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKSUM_BASE = 1n;
/// ```
const CHECKSUM_BASE: u64 = 1;

/// What:
///     The byte counters and read count of the counting reader.
/// Why:
///     Rule HFM counts bytes and reads rather than milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counters = { bytes: bigint; reads: bigint };
/// ```
#[derive(Debug, Default)]
struct Counters {
    /// Total bytes handed to the crate through reads.
    bytes: u64,
    /// Number of read calls the crate made.
    reads: u64,
}

/// What:
///     A byte-slice reader that adds every requested read to shared counters.
/// Why:
///     It measures exactly how much of a large index a query touches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CountingReader implements IndexBytes { constructor(bytes: Uint8Array, counters: Rc<RefCell<Counters>>) {} }
/// ```
struct CountingReader<'bytes> {
    /// The index bytes being read.
    bytes: &'bytes [u8],
    /// The shared counters updated by every read.
    counters: Rc<RefCell<Counters>>,
}

/// What:
///     The reader trait implementation that records bytes and reads.
/// Why:
///     The crate sees the same `IndexBytes` surface as a file reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements IndexBytes
/// ```
impl IndexBytes for CountingReader<'_> {
    /// What:
    ///     Returns the length of the measured bytes.
    /// Why:
    ///     The index checks its header length against this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// length(): bigint { return BigInt(this.bytes.length); }
    /// ```
    fn length(&self) -> u64 {
        return self.bytes.len() as u64;
    }

    /// What:
    ///     Copies the requested range and adds it to the counters.
    /// Why:
    ///     Counting both bytes and calls shows a query reads few places.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAt(offset, destination) { counters.bytes += destination.length; counters.reads += 1; ... }
    /// ```
    fn read_at(
        &mut self,
        offset: u64,
        destination: &mut [u8],
    ) -> bool {
        let Ok(start) = usize::try_from(offset) else {
            return false;
        };
        let Some(end) = start.checked_add(destination.len()) else {
            return false;
        };
        let Some(source) = self.bytes.get(start..end) else {
            return false;
        };
        destination.copy_from_slice(source);
        let mut counters = self.counters.borrow_mut();
        counters.bytes += destination.len() as u64;
        counters.reads += 1;
        return true;
    }
}

/// What:
///     Builds one function record with a named checksum and line.
/// Why:
///     The measured index needs known distinct checksums without scanning source.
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
        name: String::from("measured"),
        first_line,
        code_lines: first_line,
        body_checksum: checksum,
    };
}

/// What:
///     Builds an index with `function_count` distinct functions spread across files.
/// Why:
///     The small and large indexes differ only in how many functions they hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexOfSize(functionCount: number): Uint8Array
/// ```
fn index_of_size(function_count: usize) -> Vec<u8> {
    let mut files: Vec<IndexedFile> = Vec::new();
    let mut remaining = function_count;
    let mut file_number: usize = 0;
    let mut checksum = CHECKSUM_BASE;
    while remaining > 0 {
        let in_file = remaining.min(FUNCTIONS_PER_FILE);
        let mut functions: Vec<Function> = Vec::new();
        for line in 0..in_file {
            functions.push(function_record(checksum, line + 1));
            checksum += 1;
        }
        files.push(IndexedFile {
            path: format!("src/file_{file_number}.rs").into_bytes(),
            functions,
        });
        remaining -= in_file;
        file_number += 1;
    }
    return build_index(&files, b"measure-commit");
}

/// What:
///     Asks an index of one size for a few functions and returns bytes and reads.
/// Why:
///     The same five checksums are asked in both sizes,
///     and only the amount read is measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureAsk(indexBytes: Uint8Array): Counters
/// ```
fn measure_ask(index_bytes: &[u8]) -> (u64, u64, usize, usize) {
    let counters = Rc::new(RefCell::new(Counters::default()));
    let reader = CountingReader {
        bytes: index_bytes,
        counters: Rc::clone(&counters),
    };
    let mut index = match open_index(reader) {
        Ok(value) => value,
        Err(error) => panic!("built index must open: {error:?}"),
    };
    let mut asked_files: Vec<IndexedFile> = Vec::new();
    for asked in 0..ASKED_FUNCTIONS {
        let checksum = CHECKSUM_BASE + (asked as u64) * (FUNCTIONS_PER_FILE as u64 * 5);
        asked_files.push(IndexedFile {
            path: format!("changed/file_{asked}.rs").into_bytes(),
            functions: vec![function_record(checksum, 1)],
        });
    }
    let copies = match index.find_copies(&asked_files) {
        Ok(value) => value,
        Err(error) => panic!("query must read an intact index: {error:?}"),
    };
    let measured = counters.borrow();
    return (
        measured.bytes,
        measured.reads,
        copies.len(),
        index_bytes.len(),
    );
}

#[test]
fn asking_five_functions_reads_a_small_part_that_hardly_grows() {
    let small_bytes = index_of_size(SMALL_FUNCTIONS);
    let large_bytes = index_of_size(SMALL_FUNCTIONS * GROWTH_FACTOR);
    let (small_read, small_reads, small_copies, small_size) = measure_ask(&small_bytes);
    let (large_read, large_reads, large_copies, large_size) = measure_ask(&large_bytes);
    assert_eq!(small_copies, ASKED_FUNCTIONS);
    assert_eq!(large_copies, ASKED_FUNCTIONS);
    assert!(
        large_read * 20 < large_size as u64,
        "reading {large_read} of {large_size} bytes is not a small part",
    );
    assert!(
        large_reads < small_reads * 2,
        "reads grew from {small_reads} to {large_reads}",
    );
    assert!(
        large_read < small_read * 2,
        "bytes read grew from {small_read} to {large_read} with a {small_size}-byte vs {large_size}-byte index",
    );
}
