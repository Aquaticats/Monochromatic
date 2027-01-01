//! What:
//!  One named pipe for a control that reads or writes one.
//! Why:
//!  A control that proves a read or write of a named pipe answers without blocking
//!  makes its pipe through this call,
//!  and a helper that names no part of the Git program stands in the test-fixtures package.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await mkfifo(path, mode);
//! ```

/// What:
///  `CString` is a NUL-terminated byte buffer the C call takes.
/// Why:
///  `libc::mkfifo` takes a pointer to a NUL-terminated C string,
///  and `CString::new` refuses an interior NUL before any call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(path + '\0')
/// ```
use std::ffi::CString;
/// What:
///  `OsStrExt` gives a path's raw bytes.
/// Why:
///  A path may hold bytes that are not UTF-8,
///  and `CString::new` takes those bytes unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path as a Buffer
/// ```
use std::os::unix::ffi::OsStrExt;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The caller owns the path and this call only reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path: string
/// ```
use std::path::Path;

/// What:
///  Make a named pipe at `path` with the permission bits of `mode`.
/// Why:
///  A control that leaves a pipe at a name needs the same call as the program,
///  and a path with an interior NUL is refused with `EINVAL` before reaching the kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const name = Buffer.from(path + '\0'); if (mkfifo(name, mode & 0o7777) !== 0) throw new Error(String(errno));
/// ```
pub fn make_fifo(
    path: &Path,
    mode: u32,
) -> std::io::Result<()> {
    let name: CString = match CString::new(path.as_os_str().as_bytes()) {
        Ok(text) => text,
        Err(_) => return Err(std::io::Error::from_raw_os_error(libc::EINVAL)),
    };
    // SAFETY: `name` is a NUL-terminated string that outlives the call, and `mkfifo` touches no other memory of this process.
    let result: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), mode & 0o7777) };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}
