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
use std::process::Command;

/// What:
///  A program is written under a name that is not valid text,
///  and it runs.
/// Why:
///   The `dd` of Ubuntu's Rust tools ended with a failure when such a name stood in its own arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executable(path, '#!/bin/sh\nexit 7\n'); assert.equal(spawnSync(path).status, 7);
/// ```
#[test]
fn a_program_is_written_under_a_name_that_is_not_valid_text() {
    let folder = fixture("executable-with-any-name");
    let path = folder.join(OsStr::from_bytes(b"program-\xff"));
    executable(&path, b"#!/bin/sh\nexit 7\n");
    let status = Command::new(&path).status().expect("the program starts");
    assert_eq!(status.code(), Some(7));
}
