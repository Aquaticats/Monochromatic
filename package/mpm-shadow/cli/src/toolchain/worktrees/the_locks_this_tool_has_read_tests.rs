//! What:
//! Tests of the record's own text:
//! the header that tells this file from any other,
//! the one line per lock,
//! a path whose name holds a space,
//! and the header an earlier release wrote.
//! Why:
//! The record is the only witness for a lock whose folder a later run cannot reach,
//! so a text read wrongly is either a lock read as not recorded or a record read as an answer about the wrong file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the locks this tool has read', () => { it('names one lock a line', ...); });
//! ```

/// Imports the readings under test,
/// and the file's own name so a test writes where the tool writes.
use super::{
    TheLocksThisToolHasRead,
    read_apart,
    the_file_in,
};
/// Imports the scratch-directory helper.
use crate::test_scratch::scratch;
/// Imports the file-system module.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

#[test]
fn a_path_with_a_space_is_read_back_as_the_path_it_names() {
    // What: one line whose path holds a space, and a line whose first word is not this file's.
    // Why: the path is everything after the prefix, so a reader that split the line on spaces would name a folder that
    //  does not exist.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(directory.path());
    fs::write(
        &file,
        "# the lock files a run of mpm-shadow has read or written, one to a line; delete a line when no lock will be at \
         that path again\n\
         lock /home/a folder/toolchain.lock.json\n\
         something else\n",
    )
    .expect("write the record");
    let held: TheLocksThisToolHasRead = read_apart(Some(&file));
    let TheLocksThisToolHasRead::Names(locks) = held else {
        panic!("the record is read: {held:?}");
    };
    assert_eq!(locks.len(), 1, "{locks:?}");
    assert!(
        locks.contains(&PathBuf::from("/home/a folder/toolchain.lock.json")),
        "the path is everything after the prefix: {locks:?}"
    );
}

#[test]
fn a_record_an_earlier_release_wrote_is_read_as_this_one() {
    // What: a record whose first line is the header `0.2.7-alpha.31` and every release before it wrote, naming one lock.
    // Why: every line an earlier release wrote is a lock a run read, and a lock a run read may still be behind a folder
    //  this run cannot reach; reading that file as another program's text would keep every install on the account.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(directory.path());
    fs::write(
        &file,
        "# the lock files a run of mpm-shadow has read, one to a line; delete a line when no lock will be at that path \
         again\n\
         lock /home/read/toolchain.lock.json\n",
    )
    .expect("write the record");
    let held: TheLocksThisToolHasRead = read_apart(Some(&file));
    assert!(
        matches!(held, TheLocksThisToolHasRead::Names(ref locks) if locks.contains(&PathBuf::from("/home/read/toolchain.lock.json"))),
        "an earlier release's record is this tool's record: {held:?}"
    );
}

#[test]
fn a_text_with_another_header_is_not_this_record() {
    // What: a file whose first line is not this file's header, holding a line that begins with the prefix.
    // Why: a text this release reads as its own record is a text it answers "no lock was read here" from, which is the
    //  answer that lets a removal happen.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(directory.path());
    fs::write(&file, "a text of another program\nlock /home/x/toolchain.lock.json\n").expect("write the text");
    assert!(
        matches!(read_apart(Some(&file)), TheLocksThisToolHasRead::CouldNotBeRead(_)),
        "a text of another shape is a record this run cannot read"
    );
}

#[test]
fn a_record_that_is_not_there_names_no_lock_and_a_folder_is_one_this_run_cannot_read() {
    // What: no file at the path, then a folder there.
    // Why: "nothing is recorded yet" and "the record cannot be read" are the two states the rule tells apart, and a
    //  folder is the second.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(&directory.path().join("nothing-here"));
    assert!(
        matches!(read_apart(Some(&file)), TheLocksThisToolHasRead::Names(locks) if locks.is_empty()),
        "a record that was never written names no lock"
    );
    let as_folder: &Path = directory.path();
    assert!(
        matches!(read_apart(Some(as_folder)), TheLocksThisToolHasRead::CouldNotBeRead(_)),
        "a folder where the record belongs is a record this run cannot read"
    );
}
