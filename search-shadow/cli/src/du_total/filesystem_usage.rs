//! What:
//! Asks the system (`statvfs`) how many bytes are in use on the file system that holds a path.
//! Why:
//! A file-system root's size is known from the file system's own used count without walking its files,
//! and this is the one `unsafe` call in the `du` shortcut.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // filesystem-usage.ts
//! export function usedBytes(path: string): number { ... }
//! ```

/// Imports the C string type,
/// a buffer ending in a NUL byte that a C function reads.
use std::ffi::CString;

/// Imports `OsStrExt`,
/// the trait that lends a path's exact bytes to the C call.
use std::os::unix::ffi::OsStrExt;

/// Imports `io` for the error type the system call answers with.
use std::io;

/// Imports the borrowed path type.
use std::path::Path;

/// What:
/// `pub(crate) fn used_bytes(path: &Path) -> io::Result<u64>` asks the system (`statvfs`) how many bytes are in use
/// on the file system that holds `path`:
/// `(f_blocks - f_bfree) * f_frsize`,
/// the same figure `df` shows as its Used column.
/// Why:
/// This is the whole answer for a folder that is a file-system root:
/// it costs one system call and no walk,
/// and it is the file system's own accounting rather than a sum over directory entries.
/// Gotcha:
/// This is one of the crate's `unsafe` calls:
/// `libc::statvfs` reads through a pointer to a buffer this function owns.
/// SAFETY:
/// `c_call_path` is a NUL-terminated C string and `buffer` is a valid writable `statvfs` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function usedBytes(path: string): number {
///   const s = nativeStatvfs(path);
///   return (s.blocks - s.bfree) * s.frsize;
/// }
/// ```
pub(crate) fn used_bytes(path: &Path) -> io::Result<u64> {
    // What:     Turn the path's exact bytes into a NUL-terminated buffer for the C call.
    // Why:      A path the conversion refuses holds a NUL byte, which no real path does, so it is an error here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cPath = Buffer.from(path + '\0');
    // ```
    let c_call_path: CString = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| return io::Error::new(io::ErrorKind::InvalidInput, "path holds a NUL byte"))?;

    // What:     `zeroed()` is a `statvfs` record with every field zero, which the call fills in.
    // Why:      The C function's argument points at a record the caller must provide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new StatvfsRecord();
    // ```
    let mut buffer: libc::statvfs = unsafe { std::mem::zeroed() };

    // What:     Call the C library's `statvfs`; it answers 0 on success and -1 with `errno` set on failure.
    // Why:      The kernel's own file-system counters are what the answer must report.
    // Gotcha:   `unsafe` only says the compiler cannot check the C call; both arguments are valid here.
    // SAFETY: the path pointer is NUL-terminated and the record pointer is writable for the duration of the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = nativeStatvfs(cPath, buffer);
    // ```
    let result: libc::c_int = unsafe { libc::statvfs(c_call_path.as_ptr(), &mut buffer) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }

    // What:     Compute the used blocks and multiply by the file-system fragment size, in `u128` so no product
    //           overflows before the final check.
    // Why:      The fields are 64-bit counts on this platform; the product is the byte count the caller prints.
    //
    // In TS you'll write (pseudocode):
    // ```ts
    // const usedBlocks = BigInt(buffer.f_blocks) - BigInt(buffer.f_bfree);
    // const bytes = usedBlocks * BigInt(buffer.f_frsize);
    // ```
    let block_size: u128 = if buffer.f_frsize == 0 {
        u128::from(buffer.f_bsize)
    } else {
        u128::from(buffer.f_frsize)
    };
    let total_blocks: u128 = u128::from(buffer.f_blocks);
    let free_blocks: u128 = u128::from(buffer.f_bfree);
    let used_blocks: u128 = total_blocks.saturating_sub(free_blocks);
    let bytes: u128 = used_blocks
        .checked_mul(block_size)
        .ok_or_else(|| return io::Error::new(io::ErrorKind::InvalidData, "used bytes overflow"))?;
    return u64::try_from(bytes)
        .map_err(|_| return io::Error::new(io::ErrorKind::InvalidData, "used bytes overflow"));
}
