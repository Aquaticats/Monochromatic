//! Random-access file reads for the probe inputs.

/// Import the standard I/O result type.
use std::io;

/// Random-access file source implemented by platform code (desktop `File`,
/// Android `ParcelFileDescriptor`).
pub trait ReadAt {
    /// Total file size in bytes.
    fn size(&self) -> u64;

    /// Read exactly `buf.len()` bytes starting at `offset`.
    ///
    /// # Errors
    /// The source did not give the bytes.
    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> io::Result<()>;
}
