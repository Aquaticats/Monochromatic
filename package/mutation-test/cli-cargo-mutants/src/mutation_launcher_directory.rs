//! What:
//!  Creating the launcher's log and temporary directories with Node-compatible directory errors.
//! Why:
//!  The launcher makes both directories recursively before starting any unit,
//!  and a path that cannot be created is an unexpected host failure with Node's error text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await mkdir(options.logDirectory, { recursive: true });
//! await mkdir(options.temporaryDirectory, { recursive: true });
//! ```

/// Import the Node-style system failure record.
use crate::claim_identity_errors::{
    SystemError,
    io_error_code,
};
/// Import the launcher flow failure for directory failures.
use crate::mutation_launcher_error::LauncherRunError;

/// What:
///  `create_launcher_directory(path)` calls `std::fs::create_dir_all`
///  and converts a failure into the launcher's unexpected directory error.
///       `&str` borrows the path because the directory is used only for this call.
/// Why:
///  Both directory creations share one Node-compatible error rendering and stop on the first failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true });
/// ```
pub fn create_launcher_directory(path: &str) -> Result<(), LauncherRunError> {
    // What: Create the directory and every missing parent.
    // Why: Node's recursive mkdir creates the whole path in one call.
    let created = std::fs::create_dir_all(path);
    return match created {
        Ok(()) => Ok(()),
        // What: Wrap the operating system failure in the launcher's unexpected error branch.
        // Why: The binary reports it with its Error class name and exits nonzero.
        Err(error) => Err(LauncherRunError::directory(mkdir_failure(path, &error))),
    };
}

/// What:
///  `mkdir_failure(path, error)` builds the Node-style error record of a failed recursive mkdir.
///       `path` is borrowed for the message,
///  and `error` is borrowed to read its operating system error code.
/// Why:
///  Node renders `EEXIST: file already exists, mkdir '<path>'` and similar texts,
///  and the captured unexpected rows compare that first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = error.code;
/// new Error(`${code}: ${messageFor(code)}, mkdir '${path}'`);
/// ```
pub fn mkdir_failure(
    path: &str,
    error: &std::io::Error,
) -> SystemError {
    // What: Read the Node error code of this operating system failure.
    // Why: The code chooses the exact phrase Node prints followed by the mkdir target.
    let code: &str = io_error_code(error);
    // What: Choose the plain phrase Node uses after the code.
    // Why: The captured EEXIST and ENOTDIR messages differ only by code and phrase.
    let phrase: &str = match code {
        "EEXIST" => "file already exists",
        "ENOTDIR" => "not a directory",
        "EACCES" => "permission denied",
        "ENOENT" => "no such file or directory",
        "EPERM" => "operation not permitted",
        "EINVAL" => "invalid argument",
        "ENOSPC" => "no space left on device",
        "EROFS" => "read-only file system",
        _ => {
            // What: Fall back to the operating system error text for an unmapped failure.
            // Why: No captured phrase covers every possible filesystem failure.
            return SystemError::new(code, error.to_string());
        }
    };
    // What: Format the message exactly as Node's fs errors do for mkdir.
    // Why: The launcher prints `Error: <message>` and the fixture pins the first line.
    let message: String = format!("{code}: {phrase}, mkdir '{path}'");
    return SystemError::new(code, message);
}
