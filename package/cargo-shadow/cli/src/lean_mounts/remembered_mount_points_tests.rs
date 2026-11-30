//! The tests of this tool's own record of the mount points a pass has seen a file system mounted at.
//! Each test builds its state as folders under this crate's scratch folder,
//! so no test mounts anything and none writes the record this account's own passes keep.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    MOUNT_RECORD_FILE_NAME,
    mount_points_named,
    read_apart,
    remember,
};
use crate::test_scratch::scratch;

/// What:
/// `fn the_record(root: &Path) -> PathBuf` is where a pass of one fixture keeps its record.
/// Why:
/// Every test here hands in its own state directory,
/// so the record a test writes is never the one this tool keeps for the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRecord = (root: string): string => join(root, MOUNT_RECORD_FILE_NAME);
/// ```
fn the_record(root: &Path) -> PathBuf {
    return root.join(MOUNT_RECORD_FILE_NAME);
}

#[test]
fn a_line_of_the_record_names_the_folder_it_was_written_for() {
    // What: the prefix, a comment, a blank line and a line of another shape name nothing, and the path after the prefix is taken as
    // written, spaces and all.
    // Why: a folder whose name holds a space is a folder, and trimming a line would read it as a folder that is not there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = '# the record\n\nmount /a/folder\nmount /a folder with spaces\nmount /trailing \nmount\nnot a mount line\n'; assert([...mountPointsNamed(text)].length === 3);
    // ```
    let named = mount_points_named(
        "# the record\n\nmount /a/folder\nmount /a folder with spaces\nmount /trailing \nmount\nnot a mount line\n",
    );
    let found: Vec<String> = named.iter().map(|point| {
        return point.display().to_string();
    }).collect();
    assert_eq!(
        found,
        vec![
            String::from("/a/folder"),
            String::from("/a folder with spaces"),
            String::from("/trailing "),
        ],
        "three lines name a folder, and each is the folder it was written for"
    );
}

#[test]
fn a_pass_keeps_the_mount_points_it_saw_and_the_line_a_person_wrote_before_it() {
    // What: the record holds one line a person wrote and one mount point the pass saw, and the pass adds the folders that are
    // directories now.
    // Why: a record that dropped what an earlier pass wrote would lose exactly the evidence the next pass needs, and one that added
    // a name that is no directory would name a folder nothing can be mounted at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(theRecord(root), `mount ${anOlderFolder}\n`); remember(root, [aFolder, aFile]); assert(read_apart(root)[0] has both folders and not the file);
    // ```
    let root = scratch();
    let older: PathBuf = root.path().join("an-older-mount-point");
    let folder: PathBuf = root.path().join("mounted-now");
    let file: PathBuf = root.path().join("a-file-is-no-mount-point");
    for directory in [older.clone(), folder.clone()] {
        fs::create_dir_all(directory).expect("a folder");
    }
    fs::write(&file, "").expect("a file");
    fs::write(
        the_record(root.path()),
        format!("mount {}\n", older.display()),
    )
    .expect("what an earlier pass wrote");
    let notes: Vec<String> = remember(Some(root.path()), &[
        folder.clone(),
        file.clone(),
    ]);
    assert_eq!(notes, Vec::<String>::new(), "the record was kept");
    let (points, unread): (std::collections::BTreeSet<PathBuf>, Option<String>) =
        read_apart(Some(root.path()));
    assert_eq!(unread, None);
    assert!(
        points.contains(&older) && points.contains(&folder),
        "both the folder a person wrote and the folder this pass saw are kept: {points:?}"
    );
    assert!(
        !points.contains(&file),
        "a path that is not a directory is no mount point: {points:?}"
    );
    let text: String = fs::read_to_string(the_record(root.path())).expect("the record");
    assert!(
        text.starts_with('#'),
        "the record says what it is in its first line: {text}"
    );
}

#[test]
fn a_pass_that_saw_nothing_new_leaves_the_record_as_it_was() {
    // What: a second pass over the same mount points writes nothing.
    // Why: a pass that rewrites its records on every run is a pass a person cannot tell a change of state from, and the record is
    // read on every pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remember(root, [aFolder]); const before = statSync(theRecord(root)).mtimeMs; remember(root, [aFolder]); assert(statSync(theRecord(root)).mtimeMs === before);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    assert_eq!(
        remember(Some(root.path()), std::slice::from_ref(&folder)),
        Vec::<String>::new()
    );
    let written: fs::Metadata = fs::metadata(the_record(root.path())).expect("the record");
    let mtime: std::time::SystemTime = written.modified().expect("its time");
    assert_eq!(remember(Some(root.path()), &[folder]), Vec::<String>::new());
    let again: fs::Metadata = fs::metadata(the_record(root.path())).expect("the record");
    assert_eq!(
        again.modified().expect("its time"),
        mtime,
        "a pass that saw nothing new wrote nothing"
    );
}

#[test]
fn a_record_that_cannot_be_read_is_reported_and_never_overwritten() {
    // What: a folder where the record's name should be cannot be read as the record's text.
    // Why: overwriting the record would drop exactly the lines the pass could not read, and the answer that never destroys is to keep
    // what it holds and say so in one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(theRecord(root)); const notes = remember(root, [aFolder]); assert(notes[0].includes('mount record')); assert(statSync(theRecord(root)).isDirectory());
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    fs::create_dir_all(the_record(root.path())).expect("a folder at the record's name");
    let notes: Vec<String> = remember(Some(root.path()), &[folder]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record")
            && notes[0].contains("nothing is removed or retired on an absence this pass could not qualify"),
        "the line names the record and what the pass does without it: {notes:?}"
    );
    assert!(
        the_record(root.path()).is_dir(),
        "what was there before the pass is still there"
    );
}

#[test]
fn a_state_directory_that_is_not_named_keeps_no_record_and_says_what_that_costs() {
    // What: a pass with no state directory cannot keep a record, and says in one line that the mount rule has nowhere to remember a mount
    // point.
    // Why: the line about the progress record names a starting position and says nothing about a file system that is not mounted, so a
    // person reading a pass with no state directory could not tell that an absence under a mount point no register names reads as gone
    // (Low 1 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = remember(undefined, [aFolder]); assert(notes.length === 1 && notes[0].includes('a folder this tool will not know')); assert(readApart(undefined)[0].size === 0);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    let notes: Vec<String> = remember(None, &[folder]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record")
            && notes[0].contains("the mount points this pass saw are not kept")
            && notes[0].contains("a folder this tool will not know"),
        "the line says the record cannot exist and what that costs: {notes:?}"
    );
    assert!(read_apart(None).0.is_empty());
}
