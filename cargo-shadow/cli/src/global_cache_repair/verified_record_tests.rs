//! What:
//! The unit tests of the verified record's bounded read and link-safe write.
//! Why:
//! A symbolic link,
//! named pipe or oversized file at the record name must not be followed,
//! held or read whole as if it were the tool's own record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // verified-record.unit.test.ts
//! describe('verified record file', () => { ... });
//! ```

/// What:
/// `use super::{expected_line, matches, write};` imports the record functions under test.
/// Why:
/// The controls build a real record and compare it with metadata from a real file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedLine, matches, write } from './verified-record.ts';
/// ```
use super::{
    expected_line,
    matches,
    write,
};
/// What:
/// `use crate::test_scratch::scratch;` imports one empty scratch folder removed when the test ends.
/// Why:
/// No fixture may use the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts';
/// ```
use crate::test_scratch::scratch;
/// What:
/// `use std::fs;` imports the file-system calls that build the fixtures.
/// Why:
/// Each control writes a source file,
/// a record file and a link in its scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync, symlinkSync } from 'node:fs';
/// ```
use std::fs;

#[test]
fn writes_and_matches_a_regular_record_of_the_current_identity() {
    let root = scratch();
    let database = root.path().join("database");
    fs::write(&database, b"database bytes").expect("write the database fixture");
    let metadata = fs::metadata(&database).expect("read the database metadata");
    let record = root.path().join("record");

    write(&record, &metadata);

    assert!(matches(&record, &metadata));
    assert_eq!(
        fs::read_to_string(&record).expect("read the written record"),
        expected_line(&metadata)
    );
}

#[test]
fn refuses_a_symbolic_link_without_reading_or_writing_its_target() {
    let root = scratch();
    let database = root.path().join("database");
    fs::write(&database, b"database bytes").expect("write the database fixture");
    let metadata = fs::metadata(&database).expect("read the database metadata");
    let target = root.path().join("target");
    let identity_line: String = expected_line(&metadata);
    fs::write(&target, identity_line.as_bytes()).expect("write the target fixture");
    let record = root.path().join("record");
    std::os::unix::fs::symlink(&target, &record).expect("link the record to the target");

    assert!(
        !matches(&record, &metadata),
        "a symbolic link at the record path matched the database identity"
    );
    fs::write(&target, b"target bytes").expect("replace the target fixture");
    write(&record, &metadata);
    assert_eq!(
        fs::read(&target).expect("read the link target after the write"),
        b"target bytes",
        "the record write followed the symbolic link and changed its target"
    );
}

#[test]
fn refuses_a_record_longer_than_the_identity_line() {
    let root = scratch();
    let database = root.path().join("database");
    fs::write(&database, b"database bytes").expect("write the database fixture");
    let metadata = fs::metadata(&database).expect("read the database metadata");
    let record = root.path().join("record");
    let oversized = format!("{} ", expected_line(&metadata));
    fs::write(&record, oversized.as_bytes()).expect("write an oversized record");

    assert!(
        !matches(&record, &metadata),
        "a record longer than the identity line matched"
    );
}
