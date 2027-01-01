//! Finds where a file of the Flatpak's sandbox really lies on the person's system,
//! and whether the second way into the home trash may take it.
//! It lives in its own file so `flatpak_home_trash.rs` stays within the code-line budget.

/// Imports the text type of a file name as the system stores it.
/// What:
///     `OsString` owns a name that need not be valid UTF-8;
/// its sibling `String` must be.
/// Why:
///     The host path read from an extended attribute is a name made from bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsString;
/// Imports the raw bytes of a name and the way back from bytes to a name.
/// What:
///     `OsStrExt` lends a name's bytes;
/// `OsStringExt` makes a name from bytes.
/// Why:
///     The extended attribute holding the host path is read as bytes,
/// and the path is rebuilt from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(name)
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the borrowed path type.
/// What:
///     `Path` is a path that borrows its bytes;
/// its sibling `PathBuf` owns them.
/// Why:
///     These functions only look at the paths they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::Path;
/// Imports the owned path type.
/// What:
///     `PathBuf` owns its bytes;
/// `Path` only borrows them.
/// Why:
///     The host path read from the attribute outlives the call that read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::PathBuf;

/// What:
///     The name of the extended attribute (a named note the file system keeps beside a file) in which the document
///     portal says where a file really is.
///     `&std::ffi::CStr` is fixed text ending in a zero byte;
///     `c"..."` makes one.
/// Why:
///     The note in the trash needs the path outside the sandbox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_PATH_ATTRIBUTE = 'user.document-portal.host-path';
/// ```
pub(crate) const HOST_PATH_ATTRIBUTE: &std::ffi::CStr = c"user.document-portal.host-path";

/// Whether `path` lies strictly below `folder`.
/// `strip_prefix` answers the part of `path` below a folder,
/// or an error when it is not in there;
/// `as_os_str()` is that part as text,
/// empty for the folder itself.
/// Why:
///     It compares whole names,
///     so `doc-other` is not `doc`,
///     and the lending folder itself holds no song.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesBelowFolder = (path: string, folder: string): boolean =>
///   path.startsWith(folder + '/') && path !== folder + '/';
/// ```
fn lies_below_folder(
    path: &Path,
    folder: &Path,
) -> bool {
    // `let ... else` leaves with false when `path` is not below `folder`.
    let Ok(below) = path.strip_prefix(folder) else {
        return false;
    };
    return !below.as_os_str().is_empty();
}

/// Whether `path` lies below the folder where the document portal lends a folder chosen in the desktop's dialog.
/// What:
///     The portal shows what it lends at `/run/flatpak/doc` inside a Flatpak,
///     and in `doc` below the person's runtime folder.
///     `runtime: Option<&Path>` is that runtime folder,
///     only looked at,
///     or none when the system names none.
/// Why:
///     Only a file of such a folder can be missing the note with its host path that the second way needs.
///     The runtime folder comes from the caller,
///     so a test can hand over a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesBelowDocumentPortal = (path: string, runtime?: string): boolean =>
///   path.startsWith('/run/flatpak/doc/') || (runtime !== undefined && path.startsWith(join(runtime, 'doc') + '/'));
/// ```
pub(crate) fn lies_below_document_portal(
    path: &Path,
    runtime: Option<&Path>,
) -> bool {
    if lies_below_folder(path, Path::new("/run/flatpak/doc")) {
        return true;
    }
    // Nothing named no runtime folder means no second document-portal mount to check.
    let Some(runtime_folder) = runtime else {
        return false;
    };
    return lies_below_folder(path, &runtime_folder.join("doc"));
}

/// Where the file at `path` really is,
/// when it lies below the document portal;
/// none elsewhere.
pub(crate) fn host_path(path: &Path) -> Option<PathBuf> {
    // `?` ends with "none" for a path holding a zero byte.
    let text = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // What:     `unsafe` marks a C call the compiler cannot check. A null buffer of length 0 asks only for the
    //           length; `std::ptr::null_mut()` is C's "no address".
    // Why:      The value has no fixed length. Sound: both texts end in a zero byte and outlive the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = getxattrLength(path, HOST_PATH_ATTRIBUTE);
    // ```
    let length = unsafe {
        libc::getxattr(
            text.as_ptr(),
            HOST_PATH_ATTRIBUTE.as_ptr(),
            std::ptr::null_mut(),
            0,
        )
    };
    // `try_from` fails for the -1 that means "no such attribute".
    let size = usize::try_from(length).ok()?;
    // `vec![0_u8; size]` is a run of `size` zero bytes.
    let mut value = vec![0_u8; size];
    // `as_mut_ptr().cast()` hands C the run's address. Sound: it holds `size` bytes.
    let read = unsafe {
        libc::getxattr(
            text.as_ptr(),
            HOST_PATH_ATTRIBUTE.as_ptr(),
            value.as_mut_ptr().cast(),
            size,
        )
    };
    value.truncate(usize::try_from(read).ok()?);
    if value.is_empty() {
        return None;
    }
    // `from_vec` takes the bytes as a name, whatever they are.
    return Some(PathBuf::from(OsString::from_vec(value)));
}

/// Whether `trash`,
/// a folder or a file,
/// is one the person keeps,
/// not one of the sandbox's own.
/// A sandbox may write anywhere in its home,
/// and all of it is gone when the program ends unless a folder of the person's was given:
/// then that folder is another file system than the sandbox's root.
pub(crate) fn is_the_persons(
    trash: &Path,
    sandbox_root: &Path,
) -> bool {
    // `dev()` is the number of the file system a file is on.
    let (Ok(there), Ok(own)) = (std::fs::metadata(trash), std::fs::metadata(sandbox_root)) else {
        return false;
    };
    return std::os::unix::fs::MetadataExt::dev(&there)
        != std::os::unix::fs::MetadataExt::dev(&own);
}

/// What:
///     Folders where a sandbox shows something other than the person's system does under the same name:
///     its own files and temporary files,
///     the program's and the runtime's,
///     and the sockets and document folders below `/run`.
///     `&[&str]` is a fixed list of fixed texts;
///     `Vec<String>` would be a list built while the program runs,
///     which nothing here needs.
/// Why:
///     A note that records such a path would name a place where the file never was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANDBOX_ONLY: readonly string[] = ['/app', '/etc', /* ... */];
/// ```
const SANDBOX_ONLY: &[&str] = &["/app", "/etc", "/run", "/tmp", "/usr", "/var"];

/// The folders below one of `SANDBOX_ONLY` that are the person's after all,
/// under the same name in and outside:
/// removable drives,
/// and the home and mount folders of systems whose `/home` and `/mnt` are links into `/var`
/// (Fedora Silverblue).
const SHARED_BELOW_THEM: &[&str] = &[
    "/run/media",
    "/var/home",
    "/var/media",
    "/var/mnt",
    "/var/run/media",
];

/// Whether `path` starts with one of the folders of `folders`.
/// `starts_with` on a path compares whole names,
/// so `/runner` does not start with `/run`.
fn lies_below_any(
    path: &Path,
    folders: &[&str],
) -> bool {
    for folder in folders {
        if path.starts_with(folder) {
            return true;
        }
    }
    return false;
}

/// Whether a file at `path`,
/// which holds no link,
/// has this very path outside the sandbox too.
pub(crate) fn has_the_same_path_outside(path: &Path) -> bool {
    let shadowed = lies_below_any(path, SANDBOX_ONLY);
    let shared = lies_below_any(path, SHARED_BELOW_THEM);
    return shared || !shadowed;
}

/// Where a file a permission shows really is:
/// its own path with no link in it;
/// none when that is not a path of the person's system.
/// A file on the sandbox's own file system is in no folder of the person's.
pub(crate) fn path_outside(
    path: &Path,
    sandbox_root: &Path,
) -> Option<PathBuf> {
    // What:     `canonicalize` follows every link and answers the one real path; `ok()?` ends with "none" when the
    //           system cannot.
    // Why:      A link is followed outside the sandbox from where the note says, so the note records the real path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = await fs.realpath(path);
    // ```
    let real = std::fs::canonicalize(path).ok()?;
    if !has_the_same_path_outside(&real) || !is_the_persons(&real, sandbox_root) {
        return None;
    }
    // `Some(..)`: here is the path.
    return Some(real);
}
