//! Controls for the copy of one file the tree placing makes:
//! the placing calls the copy its caller handed it and no other,
//! and the copy this library's own controls hand in never replaces a destination that is already there;
//! both are what a library that names no function of the program owes its caller.
//!
//! Why:
//!  The library names no function of the program,
//!  so the program's exclusive copy arrives as a value
//!  (`package_repair_tree_clone_placing.rs`,
//!  `CopyFileExclusively`);
//!  a placing that reached a copy of its own instead would be a library saving files after all,
//!  and the clone's share of the disk's data would be the library's to keep rather than the program's.
//!  The copy these controls hand in is the plan's own description of the form a library may keep:
//!  a create-new open,
//!  a copy and a sync.

use super::Entry;
use super::Kind;
use super::place;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::Path;
use std::path::PathBuf;

/// The bytes a copy that belongs to this control writes,
/// which the program's own copy would never write:
/// it writes the source's bytes.
const WHAT_THIS_CONTROL_WRITES: &[u8] = b"the copy this control handed the placing";

/// The bytes a destination this control made before the placing ran holds,
/// and which the placing must not replace.
const WHAT_WAS_ALREADY_THERE: &[u8] = b"the file that was already there";

/// What:
///  The copy this library's own controls hand in:
///  the destination is opened so that it is created and never replaced,
///  the source's bytes are copied into it,
///  and the bytes are synced.
/// Why:
///   It is the form the plan names for a copy the library keeps,
///   and it is enough for a control:
///   nothing of it shares the disk's data,
///   which is the program's copy's own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = (source, destination) => { const out = openSync(destination, 'wx'); copyFileSync(source, out); fsyncSync(out); };
/// ```
fn a_plain_copy(
    source: &Path,
    destination: &Path,
) -> std::io::Result<()> {
    let mut input: std::fs::File = std::fs::File::open(source)?;
    let mut output: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    std::io::copy(&mut input, &mut output)?;
    return output.sync_all();
}

/// What:
///  The copy that writes this control's own bytes and never the source's.
/// Why:
///   A placing that called the program's copy,
///   or any copy of its own,
///   would write the source's bytes into the destination,
///   so the bytes the destination holds say which copy ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marked = (source, destination) => writeFileSync(destination, WHAT_THIS_CONTROL_WRITES, { flag: 'wx' });
/// ```
fn a_copy_that_writes_these_bytes(
    _source: &Path,
    destination: &Path,
) -> std::io::Result<()> {
    let mut output: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    std::io::Write::write_all(&mut output, WHAT_THIS_CONTROL_WRITES)?;
    return output.sync_all();
}

/// One regular file of a fixture:
/// its path below the source root,
/// and the fact that it is a file rather than a folder or a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = { relative: 'a-file', kind: 'file' };
/// ```
fn one_file() -> Entry {
    return Entry {
        relative: PathBuf::from("a-file"),
        kind: Kind::File,
    };
}

/// What:
///  A placing handed one copy writes what that copy writes,
///  so the copy the caller gave is the one that ran.
/// Why:
///   The bytes are the whole evidence:
///  the source holds other bytes,
///  so a placing that reached the program's copy,
///  or a copy of its own,
///  leaves the source's bytes in the destination and this control fails by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// place(source, destination, entry, aCopyThatWritesTheseBytes);
/// expect(readFileSync(destination.join('a-file'))).toEqual(WHAT_THIS_CONTROL_WRITES);
/// ```
#[test]
fn the_placing_calls_the_copy_it_was_handed_and_no_other() {
    let root: PathBuf = fixture("tree-placing-calls-the-copy-it-was-handed");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    std::fs::create_dir_all(destination.as_path()).expect("the destination folder");
    std::fs::write(source.join("a-file"), b"the source's own bytes").expect("the source file");
    let left_out = place(
        source.as_path(),
        destination.as_path(),
        &one_file(),
        a_copy_that_writes_these_bytes,
    )
    .expect("the placing answers");
    assert!(
        left_out.is_none(),
        "a file the copy could make is no file the placing leaves out"
    );
    let written: Vec<u8> =
        std::fs::read(destination.join("a-file")).expect("the destination file");
    assert_eq!(
        written, WHAT_THIS_CONTROL_WRITES,
        "the placing called the copy this control handed it"
    );
    remove(root.as_path());
}

/// What:
///  A destination that is already there is never replaced,
///  and the placing says which file it could not place.
/// Why:
///   Exclusive creation is what keeps a clone from overwriting a file a build made while it ran,
///   so the copy this library's controls hand in refuses the file that is there,
///   that file keeps its own bytes,
///   and the placing answers the file it left out rather than only a reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(destination.join('a-file'), WHAT_WAS_ALREADY_THERE);
/// expect(() => place(source, destination, entry, aPlainCopy)).toThrow();
/// expect(readFileSync(destination.join('a-file'))).toEqual(WHAT_WAS_ALREADY_THERE);
/// ```
#[test]
fn a_destination_that_is_already_there_is_never_replaced() {
    let root: PathBuf = fixture("tree-placing-keeps-a-destination-that-is-there");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    std::fs::create_dir_all(destination.as_path()).expect("the destination folder");
    std::fs::write(source.join("a-file"), b"the source's own bytes").expect("the source file");
    std::fs::write(destination.join("a-file"), WHAT_WAS_ALREADY_THERE)
        .expect("the file that is already there");
    let refused = place(
        source.as_path(),
        destination.as_path(),
        &one_file(),
        a_plain_copy,
    );
    assert!(
        refused.is_err(),
        "a copy that never replaces a destination refuses the file that is there"
    );
    let kept: Vec<u8> =
        std::fs::read(destination.join("a-file")).expect("the destination file still stands");
    assert_eq!(
        kept, WHAT_WAS_ALREADY_THERE,
        "the file that was already there keeps its own bytes"
    );
    remove(root.as_path());
}
