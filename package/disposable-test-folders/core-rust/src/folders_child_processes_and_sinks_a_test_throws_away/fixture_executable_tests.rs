//! What:
//!  Checks of the writer of executable fixture files.
//! Why:
//!  A fixture's name is any row of bytes,
//! and the writer hands it to a program of the system that may take only valid text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a program is written under a name that is not valid text', () => { … });
//! ```

/// The writer under check and the folder its file stands in.
use super::super::disposable_test_folders::fixture;
use super::executable;
/// A file name made of any bytes.
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;

/// What:
///  A program is written under a name that is not valid text,
///  whole and with the mode that lets it run.
/// Why:
///   The `dd` of Ubuntu's Rust tools ended with a failure when such a name stood in its own arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executable(path, program); assert.deepEqual(readFileSync(path), program);
/// ```
#[test]
fn a_program_is_written_under_a_name_that_is_not_valid_text() {
    let path = fixture("executable-with-any-name").join(OsStr::from_bytes(b"program-\xff"));
    let program = b"#!/bin/sh\nexit 7\n";
    executable(&path, program);
    assert_eq!(std::fs::read(&path).expect("the program is there"), program);
    let mode = std::fs::metadata(&path)
        .expect("the program is there")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755);
}
