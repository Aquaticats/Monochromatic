//! What:
//!  A stub of the writer,
//!  so the tests can first be seen red.
//! Why:
//!  Test first:
//!  the implementation follows in its own commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error('not implemented');
//! ```

/// The public stream type.
use crate::OutputStream;
/// The standard failure type.
use std::io;
/// The borrowed folder path.
use std::path::Path;

/// A stub writer.
pub(crate) struct KeptOutputWriter;

impl KeptOutputWriter {
    /// A stub create.
    pub(crate) fn create(
        _folder: &Path,
        _bound: u64,
    ) -> io::Result<Self> {
        unimplemented!("kept output writer is not implemented yet");
    }

    /// A stub append.
    pub(crate) fn append(
        &mut self,
        _stream: OutputStream,
        _bytes: &[u8],
    ) -> io::Result<()> {
        unimplemented!("kept output writer is not implemented yet");
    }

    /// A stub finish.
    pub(crate) fn finish(
        &mut self,
        _status: i32,
    ) -> io::Result<()> {
        unimplemented!("kept output writer is not implemented yet");
    }

    /// Test seam,
    /// a stub until the writer exists.
    #[cfg(test)]
    pub(crate) fn fail_writes_with_storage_full(
        &mut self,
        _times: usize,
    ) {
    }
}

/// Declares the writer's sidecar tests.
#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
