//! What:
//! Gives a folder the mode that lets only this account enter it.
//! Why:
//! A fresh home holds private state and a runtime folder holds sockets,
//! so no other account of the computer may look inside.

/// Imports the call that sets a folder's mode.
/// What:
///  `std::fs::set_permissions` writes permission bits on a path.
/// Why:
///  A new folder gets its mode from the process's umask until it is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs;

/// Imports the borrowed path type.
/// What:
///  `Path` borrows a file-system path.
///  Its sibling `PathBuf` owns one,
///  which a function that only reads a path does not need.
/// Why:
///  The caller keeps its own folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string;
/// ```
use std::path::Path;

/// Import the Unix permission bits used to make each fresh folder private.
/// What:
///  `PermissionsExt` adds `from_mode(0o700)` to `std::fs::Permissions` on Unix,
///  which `std::fs::Permissions::readonly` alone cannot give on its own.
///  Its sibling is the cross-platform `set_readonly`,
/// which cannot express an owner-only mode.
/// Why:
///  Programs that keep sockets in `XDG_RUNTIME_DIR` expect a folder only its account can reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.chmodSync(path, 0o700);
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
///  The private mode of the fresh root and each of its folders:
///  only the test account may enter them.
///  Its siblings are `0o750` (the group may enter) and `0o755` (everyone may enter).
/// Why:
///  A runtime folder holding sockets and a home holding private state must not be readable by other accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_FOLDER_MODE = 0o700;
/// ```
#[cfg(unix)]
const PRIVATE_FOLDER_MODE: u32 = 0o700;

/// What:
///  `fn make_private(path: &Path)` gives one fresh folder mode 0700 on Unix.
/// Why:
///  A fresh home,
///  runtime folder and temporary folder are for this account alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivate(path: string): void { fs.chmodSync(path, 0o700); }
/// ```
#[cfg(unix)]
pub(crate) fn make_private(path: &Path) {
    // What: `PermissionsExt::from_mode(PRIVATE_FOLDER_MODE)` builds the owner-only permission bits.
    // Why:  `set_permissions` writes those bits on the fresh folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = 0o700;
    // ```
    let permissions: fs::Permissions = fs::Permissions::from_mode(PRIVATE_FOLDER_MODE);
    // What: `fs::set_permissions(path, permissions)` applies the owner-only mode to the folder.
    // Why:  the folder is private from the moment it exists,
    //  and a failure to set a mode on our own new folder is reported nowhere because the mode follows from the process's umask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.chmodSync(path, permissions);
    // ```
    let _set: std::io::Result<()> = fs::set_permissions(path, permissions);
}

/// What:
///  `fn make_private(_path: &Path)` does nothing on systems without Unix permission bits.
/// Why:
///  Windows and other non-Unix systems compile the same fresh-folder path,
///  and their temporary folders are private through the account's own profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivate(_path: string): void {}
/// ```
#[cfg(not(unix))]
pub(crate) fn make_private(_path: &Path) {}
