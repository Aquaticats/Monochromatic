//! What:
//!  The two helpers that read a fixture file's identity:
//!  one that gives a file a new inode while its bytes and its modification time stay as they were,
//!  and one that answers whether two names reach one object,
//!  shared by the unit tests and the binary-level controls.
//! Why:
//!  A worktree copied to another disk keeps every file's bytes and times and gives each a new inode,
//!  which leaves the stat data every index entry recorded stale while the content is unchanged.
//!  That is the state a commit has to survive,
//!  and writing the file again would move its modification time as well.
//!  A record a program wrote twice over itself is the other reading of the same two numbers:
//!  the object under its name is another one,
//!  and a control that kept a second name of the record holds the first object reachable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await copyFile(path, beside); await utimes(beside, atime, mtime); await rename(beside, path);
//! const sameObject = (one, other) => stat(one).dev === stat(other).dev && stat(one).ino === stat(other).ino;
//! ```

/// `OsString` is owned operating-system text and `PathBuf` an owned path.
use std::ffi::OsString;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Give the file at `path` a new inode with the same bytes and the same modification time.
/// Why:
///   A copy beside the file and a rename over it change nothing a reader sees but the inode and the change time,
///  which is exactly what a worktree copied to another disk leaves behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyFile(path, beside); await utimes(beside, atime, mtime); await rename(beside, path);
/// ```
pub fn renew_inode(path: &Path) {
    let metadata: std::fs::Metadata = std::fs::metadata(path).expect("the file");
    let modified: std::time::SystemTime = metadata.modified().expect("a modification time");
    // The name beside the file keeps its own extension, so two fixtures never share a staging name.
    let mut staged_name: OsString = path.as_os_str().to_os_string();
    staged_name.push(".renewed");
    let beside: PathBuf = PathBuf::from(staged_name);
    std::fs::copy(path, beside.as_path()).expect("a copy beside the file");
    std::fs::File::options()
        .write(true)
        .open(beside.as_path())
        .expect("the copy")
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .expect("the copy's times");
    std::fs::rename(beside.as_path(), path).expect("the copy over the file");
}

/// What:
///  Whether two names reach one object of the file system.
/// Why:
///   Nothing a reader of a file sees but the device and the inode says that a name now holds another object,
///  so a control that asks whether a record was written over compares these two numbers.
///  The name the record had is kept reachable by a second name in every such control,
///  so no filesystem can hand the first object's number out again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameObject = (one, other) => stat(one).dev === stat(other).dev && stat(one).ino === stat(other).ino;
/// ```
pub fn the_same_object(
    one: &Path,
    other: &Path,
) -> bool {
    use std::os::unix::fs::MetadataExt;
    let first: std::fs::Metadata = std::fs::metadata(one).expect("the first name of one object");
    let second: std::fs::Metadata =
        std::fs::metadata(other).expect("the second name of one object");
    return first.dev() == second.dev() && first.ino() == second.ino();
}
