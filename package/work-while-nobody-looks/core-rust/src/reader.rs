//! What:
//!  A stub of the reader,
//!  so the tests can first be seen red.
//! Why:
//!  Test first:
//!  the implementation follows in its own commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error('not implemented');
//! ```

/// The reading type.
use crate::Reading;
/// The standard failure type.
use std::io;
/// The borrowed folder path.
use std::path::Path;
/// The length of a wait.
use std::time::Duration;

/// A stub reading.
pub(crate) fn read_kept_output(
    _folder: &Path,
    _from: u64,
    _wait: Duration,
) -> io::Result<Reading> {
    unimplemented!("kept output reader is not implemented yet");
}

/// A stub position.
pub(crate) fn latest_position(_folder: &Path) -> io::Result<u64> {
    unimplemented!("kept output reader is not implemented yet");
}

/// A stub removal.
pub(crate) fn remove_kept_output(_folder: &Path) -> io::Result<()> {
    unimplemented!("kept output reader is not implemented yet");
}

/// Declares the reader's sidecar tests.
#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
