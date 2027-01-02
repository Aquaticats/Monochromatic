//! What:
//!  Opening a file only the account may read and write,
//!  and making a folder only the account may enter.
//! Why:
//!  The output lies in files of the account (mode 0600) on Unix,
//!  and only this file names what differs between Linux,
//!  macOS and Windows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const file = openPrivateFile(path, truncate);
//! createPrivateFolder(path);
//! ```

/// The file and folder calls of the standard library.
use std::fs::{
    File,
    OpenOptions,
};
/// The failure a file or folder call answers.
use std::io;
/// The borrowed path to a file or folder.
use std::path::Path;

/// What:
///  Creates `path` with its parents,
///  mode 0700 on Unix.
/// Why:
///  The files of one run live in a folder only its account may enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdirSync(path, { recursive: true, mode: 0o700 });
/// ```
///
/// # Errors
/// The system's error when the folder cannot be made.
pub(crate) fn create_private_folder(path: &Path) -> io::Result<()> {
    std::fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        /// `PermissionsExt` adds `from_mode` to permissions on Unix.
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
    }
    return Ok(());
}

/// What:
///  Opens `path` read and write,
///  created when missing,
///  mode 0600 on Unix.
/// Why:
///  The writer and the lock file must be private even when the caller's umask is loose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.openSync(path, truncate ? 'w+' : 'a+', 0o600);
/// ```
///
/// # Errors
/// The system's error when the file cannot be opened.
pub(crate) fn private_file(
    path: &Path,
    truncate: bool,
) -> io::Result<File> {
    let mut options: OpenOptions = OpenOptions::new();
    options
        .read(true)
        .write(true)
        .create(true)
        .truncate(truncate);
    #[cfg(unix)]
    {
        /// `OpenOptionsExt` adds `mode` to open options on Unix.
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file: File = options.open(path)?;
    #[cfg(unix)]
    {
        /// `PermissionsExt` adds `from_mode` to permissions on Unix.
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    return Ok(file);
}
