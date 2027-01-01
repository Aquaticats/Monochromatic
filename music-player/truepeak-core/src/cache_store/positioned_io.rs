//! Positioned file reads and directory fsync shared by the segment store (behind `service`).

/// Import filesystem access for directory sync.
use std::fs;
/// Import I/O result and error types.
use std::io;
/// Import the positioned read extension on Unix targets.
#[cfg(unix)]
use std::os::unix::fs::FileExt;
/// Import the positioned read extension on Windows targets.
#[cfg(windows)]
use std::os::windows::fs::FileExt;
/// Import the path type used by directory sync.
use std::path::Path;

/// Cross-platform positioned read that fills `buf` completely starting at `offset`.
pub fn read_exact_at(
    file: &fs::File,
    buf: &mut [u8],
    offset: u64,
) -> io::Result<()> {
    #[cfg(unix)]
    {
        return file.read_exact_at(buf, offset);
    }
    #[cfg(windows)]
    {
        let mut filled: usize = 0;
        while filled < buf.len() {
            let count = file.seek_read(&mut buf[filled..], offset + filled as u64)?;
            if count == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "unexpected EOF during seek_read",
                ));
            }
            filled += count;
        }
        return Ok(());
    }
}

/// fsync a directory entry change on Unix;
/// no-op on Windows where directory handles cannot be synced via `File::open`.
pub fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        fs::File::open(dir)?.sync_all()?;
    }
    let _ = dir;
    return Ok(());
}
