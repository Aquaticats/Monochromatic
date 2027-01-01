//! What:
//! The claim file held beside a build folder while one command copies or cleans it.
//! Why:
//! A second command waits for it,
//! a killed holder releases its `flock` with the process,
//! and the file is removed while the lock is still held.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const holdClaim = (folder, say) => { ... };
//! ```

/// Import the owned argument and path types.
use std::ffi::OsString;
/// Import the file types and directory creation the claim uses.
use std::fs::{
    self,
    File,
    OpenOptions,
};
/// Import the I/O error type and the Unix file identity,
/// open flags and descriptor number.
use std::io;
/// Import the Unix file identity and open options traits.
use std::os::unix::fs::{
    MetadataExt as _,
    OpenOptionsExt as _,
};
/// Import the raw descriptor number.
use std::os::unix::io::AsRawFd as _;
/// Import the borrowed and owned paths.
use std::path::{
    Path,
    PathBuf,
};

/// The suffix of the claim file held beside a build folder while it is copied.
const CLAIM_SUFFIX: &str = ".cargo-shadow-copy-claim";

/// The claim one copy holds beside its build folder.
/// Why:
/// Dropping it removes the claim name while its file still holds the lock,
/// so a waiter that later acquires that inode sees the name gone and opens it again.
pub(super) struct Claim {
    /// The open claim file whose `flock` is held.
    _file: File,
    /// The path the claim was taken at.
    path: PathBuf,
}

/// What:
/// `impl Drop for Claim` removes the claim file while the open file still holds the lock.
impl Drop for Claim {
    /// What:
    /// `fn drop` removes the claim file and leaves the held file to drop after it.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// What:
/// `fn claim_file_of(folder: &Path) -> PathBuf` is the claim file beside one build folder.
/// Why:
/// A second copy of the same folder waits on this file's `flock`,
/// and the kernel releases that lock when the holder exits,
/// even by a kill.
fn claim_file_of(folder: &Path) -> PathBuf {
    let mut named: OsString = folder.as_os_str().to_os_string();
    named.push(CLAIM_SUFFIX);
    return PathBuf::from(named);
}

/// What:
/// `fn names_held_file(file: &File, path: &Path) -> bool` says whether `path` still names the open `file`.
/// Why:
/// A claim file is removed while its holder's lock is still held,
/// so a waiter that acquires the old inode must open the path again when it names nothing or another file.
fn names_held_file(
    file: &File,
    path: &Path,
) -> bool {
    let Ok(held) = file.metadata() else {
        return false;
    };
    let Ok(named) = fs::symlink_metadata(path) else {
        return false;
    };
    return held.dev() == named.dev() && held.ino() == named.ino();
}

/// What:
/// `pub(super) fn hold_claim(folder: &Path, activity: &str, say: &mut dyn FnMut(&str)) -> io::Result<Claim>`
/// takes the exclusive `flock` of the claim file beside `folder` for one `activity`.
/// Why:
/// A second command waits as it would for Cargo's own lock and says so in one line;
/// the returned claim keeps the lock until it drops and removes the file then.
pub(super) fn hold_claim(
    folder: &Path,
    activity: &str,
    say: &mut dyn FnMut(&str),
) -> io::Result<Claim> {
    let parent: &Path = folder.parent().unwrap_or(Path::new(""));
    fs::create_dir_all(parent)?;
    let path: PathBuf = claim_file_of(folder);
    let mut said: bool = false;
    loop {
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .custom_flags(libc::O_NOFOLLOW)
            .mode(0o600)
            .open(path.as_path())?;
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            if names_held_file(&file, path.as_path()) {
                return Ok(Claim {
                    _file: file,
                    path,
                });
            }
            continue;
        }
        let error: io::Error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::WouldBlock {
            return Err(error);
        }
        if !said {
            say(&format!(
                "cargo-shadow: waiting for another cargo command to finish {activity} the build folder at {}",
                folder.display()
            ));
            said = true;
        }
        loop {
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
                break;
            }
            let again: io::Error = io::Error::last_os_error();
            if again.kind() != io::ErrorKind::Interrupted {
                return Err(again);
            }
        }
        if names_held_file(&file, path.as_path()) {
            return Ok(Claim {
                _file: file,
                path,
            });
        }
    }
}
