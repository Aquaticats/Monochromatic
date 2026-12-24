//! Positioned writes across Unix and Windows for the appended-record writer.

/// Import the Unix positioned-write extension on Unix targets.
/// What:
///     `FileExt` gives `write_at` on an open Unix file.
/// Why:
///     Writing at an offset leaves the caller's file cursor alone and works on an unlinked descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's fs.write with explicit position.
/// ```
#[cfg(unix)]
use std::os::unix::fs::FileExt;
/// Import the Windows positioned-write extension on Windows targets.
/// What:
///     `FileExt` gives `seek_write` on an open Windows file.
/// Why:
///     Windows uses its own positioned-write call with the same contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's fs.write with explicit position.
/// ```
#[cfg(windows)]
use std::os::windows::fs::FileExt;
/// Import the file type the writer works on.
/// What:
///     `std::fs::File` is an open operating-system file handle.
/// Why:
///     The module writes through an already-open file,
///     never through a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::fs::File;
/// Import the standard I/O error types.
/// What:
///     `io::Result` and `io::Error` report short writes and system failures.
/// Why:
///     The public writer returns the same `io::Result` channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use std::io;

/// What:
///     `pub(super) fn write_all_at(file: &File, bytes: &[u8], offset: u64) -> io::Result<()>`
///     writes every byte starting at a file offset.
/// Why:
///     Appending and writing anew share one positioned write that leaves the cursor and path unused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAllAt(file: FileHandle, bytes: Uint8Array, offset: bigint): Promise<void> { ... }
/// ```
pub(super) fn write_all_at(
    file: &File,
    bytes: &[u8],
    offset: u64,
) -> io::Result<()> {
    // What:     `let mut written = 0usize`. Bytes written so far.
    // Why:      A positioned write may write fewer bytes than requested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let written = 0;
    // ```
    let mut written: usize = 0;
    while written < bytes.len() {
        #[cfg(unix)]
        // What:     `file.write_at(&bytes[written..], offset + written as u64)?` on Unix.
        // Why:      `pwrite` writes at the offset without using the shared cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = await writeAt(file, bytes.subarray(written), offset + BigInt(written));
        // ```
        let count = file.write_at(&bytes[written..], offset + written as u64)?;
        #[cfg(windows)]
        // What:     `file.seek_write(&bytes[written..], offset + written as u64)?` on Windows.
        // Why:      Windows' positioned write has the same effect without moving the cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = await seekWrite(file, bytes.subarray(written), offset + BigInt(written));
        // ```
        let count = file.seek_write(&bytes[written..], offset + written as u64)?;
        if count == 0 {
            // What:     Return a write-zero error when no progress is made.
            // Why:      The loop must not spin forever on a refusing file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (count === 0) throw new Error("write made no progress");
            // ```
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "positioned write made no progress",
            ));
        }
        written += count;
    }
    return Ok(());
}
