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

use super::CopyFileFailure;
use super::Entry;
use super::Kind;
use super::place;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::os::unix::fs::PermissionsExt;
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
///  A failed copy before the destination was created.
/// Why:
///  The placing must treat a failure from an open that made nothing as another command's file when one stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beforeCreate = (error: Error): CopyFileFailure => ({ error, madeTheDestination: false });
/// ```
fn copy_failed_before_making_the_destination(error: std::io::Error) -> CopyFileFailure {
    return CopyFileFailure {
        error,
        made_the_destination: false,
    };
}

/// What:
///  A failed copy after the destination was created.
/// Why:
///  The partial destination is then this copy's own to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const afterCreate = (error: Error): CopyFileFailure => ({ error, madeTheDestination: true });
/// ```
fn copy_failed_after_making_the_destination(error: std::io::Error) -> CopyFileFailure {
    return CopyFileFailure {
        error,
        made_the_destination: true,
    };
}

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
) -> Result<(), CopyFileFailure> {
    let mut input: std::fs::File =
        std::fs::File::open(source).map_err(copy_failed_before_making_the_destination)?;
    let mut output: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(copy_failed_before_making_the_destination)?;
    std::io::copy(&mut input, &mut output).map_err(copy_failed_after_making_the_destination)?;
    return output
        .sync_all()
        .map_err(copy_failed_after_making_the_destination);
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
) -> Result<(), CopyFileFailure> {
    let mut output: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(copy_failed_before_making_the_destination)?;
    std::io::Write::write_all(&mut output, WHAT_THIS_CONTROL_WRITES)
        .map_err(copy_failed_after_making_the_destination)?;
    return output
        .sync_all()
        .map_err(copy_failed_after_making_the_destination);
}

/// What:
///  A copy that creates the destination,
///  writes partial bytes and then fails.
/// Why:
///  The placing must still remove the partial file when the copy says it made the destination,
///  so the guard for another command's file leaves the clone's own cleanup in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const partial = (source, destination) => { writeFileSync(destination, 'partial'); throw { error: permissionDenied, madeTheDestination: true }; };
/// ```
fn a_copy_that_makes_the_destination_and_fails(
    _source: &Path,
    destination: &Path,
) -> Result<(), CopyFileFailure> {
    let mut output: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .expect("the control's copy makes the destination");
    std::io::Write::write_all(&mut output, b"partial")
        .expect("the control's copy writes its partial bytes");
    return Err(CopyFileFailure {
        error: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        made_the_destination: true,
    });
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
    let written: Vec<u8> = std::fs::read(destination.join("a-file")).expect("the destination file");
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

/// What:
///  A source that cannot be read leaves another command's file at the destination alone.
/// Why:
///  The source is opened before the destination is created,
///  so an unreadable source fails with PermissionDenied while another command's file stands at the destination;
///  the placing names the entry it left out and never removes that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(destination.join('a-file'), WHAT_WAS_ALREADY_THERE);
/// expect(place(source, destination, oneFile, aPlainCopy)).toEqual(Some('a-file'));
/// expect(readFileSync(destination.join('a-file'))).toEqual(WHAT_WAS_ALREADY_THERE);
/// ```
#[test]
fn an_unreadable_source_leaves_another_commands_file_alone() {
    let root: PathBuf = fixture("tree-placing-unreadable-source");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    std::fs::create_dir_all(destination.as_path()).expect("the destination folder");
    std::fs::write(source.join("a-file"), b"the source's own bytes").expect("the source file");
    std::fs::set_permissions(
        source.join("a-file"),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("no access to the source file");
    std::fs::write(destination.join("a-file"), WHAT_WAS_ALREADY_THERE)
        .expect("the other command's file");
    let left_out = place(
        source.as_path(),
        destination.as_path(),
        &one_file(),
        a_plain_copy,
    )
    .expect("the placing answers");
    assert_eq!(left_out, Some(PathBuf::from("a-file")));
    let kept: Vec<u8> =
        std::fs::read(destination.join("a-file")).expect("the destination file still stands");
    assert_eq!(
        kept, WHAT_WAS_ALREADY_THERE,
        "the clone removed a file it never made"
    );
    std::fs::set_permissions(
        source.join("a-file"),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("give the source its access back");
    remove(root.as_path());
}

/// What:
///  A partial destination the copy says it made is removed when the source cannot be read.
/// Why:
///  The cleanup still removes this clone's own partial file,
///  so the refusal to remove another command's file does not leave the clone's own bytes behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(place(source, destination, oneFile, aCopyThatMakesTheDestinationAndFails)).toEqual(Some('a-file'));
/// expect(existsSync(destination.join('a-file'))).toBe(false);
/// ```
#[test]
fn a_partial_file_the_copy_made_is_removed() {
    let root: PathBuf = fixture("tree-placing-removes-its-own-partial-file");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    std::fs::create_dir_all(destination.as_path()).expect("the destination folder");
    std::fs::write(source.join("a-file"), b"the source's own bytes").expect("the source file");
    std::fs::set_permissions(
        source.join("a-file"),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("no access to the source file");
    let left_out: Option<PathBuf> = place(
        source.as_path(),
        destination.as_path(),
        &one_file(),
        a_copy_that_makes_the_destination_and_fails,
    )
    .expect("the placing answers");
    assert_eq!(left_out, Some(PathBuf::from("a-file")));
    assert!(
        !destination.join("a-file").exists(),
        "the clone removed the partial file its own copy made"
    );
    std::fs::set_permissions(
        source.join("a-file"),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("give the source its access back");
    remove(root.as_path());
}
