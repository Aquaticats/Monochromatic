//! What a held file is read from:
//! a real file,
//! or a file a test pretends,
//! and why a read failed.

/// Import the standard library's file.
/// What:
///     `File` is an open file of the operating system;
/// dropping it closes it.
/// Why:
///     An ordinary file is what a program normally holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::fs::File;
/// Import the start of Unix time.
/// What:
///     `UNIX_EPOCH` is 1970-01-01.
/// Why:
///     A file's time is kept as a plain number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: stats.mtimeMs
/// ```
use std::time::UNIX_EPOCH;

/// What:
///     The size and the time of a file.
///     `i128` is a signed 128-bit number,
///     wide enough for nanoseconds (not `u64`:
///     a time can lie before 1970).
///     `derive` writes the copying,
///     comparing and printing code.
/// Why:
///     Two different stamps mean two different contents,
///     which must not be mixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stamp = { size: number; modifiedNanos: bigint };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// Bytes in the file.
    pub size: u64,
    /// Nanoseconds since 1970;
    /// 0 where the system tells none.
    pub modified_nanos: i128,
}

/// Making a stamp from what the system says.
impl Stamp {
    /// The stamp in what the system says about a file.
    #[must_use]
    pub fn of(metadata: &std::fs::Metadata) -> Self {
        let mut modified_nanos: i128 = 0;
        // `if let Ok(x) = y` runs only when the call succeeded.
        if let Ok(modified) = metadata.modified() {
            // `match` on success or failure: a time before 1970 comes back as the failure, holding the distance.
            modified_nanos = match modified.duration_since(UNIX_EPOCH) {
                Ok(after) => after.as_nanos().cast_signed(),
                Err(before) => -before.duration().as_nanos().cast_signed(),
            };
        }
        return Stamp {
            size: metadata.len(),
            modified_nanos,
        };
    }
}

/// What:
///     Why a read failed:
///     the system's kind of error and its words.
/// Why:
///     An `io::Error` cannot be copied,
///     and every waiting reader needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Why = { kind: string; words: string };
/// ```
pub(super) struct Why {
    /// The system's class of the error.
    pub(super) kind: std::io::ErrorKind,
    /// What it said.
    pub(super) words: String,
}

/// Handing the failure to a waiting reader.
impl Why {
    /// A fresh error that says the same.
    pub(super) fn to_error(&self) -> std::io::Error {
        // `.clone()` copies the text, since the record keeps its own.
        return std::io::Error::new(self.kind, self.words.clone());
    }
}

/// What:
///     `trait Drive` is the interface a held file is read through.
///     `Send` means the value may move to another thread.
/// Why:
///     The reading thread must not know whether bytes come from a disk,
///     a phone's document provider or a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Drive { stamp(): Stamp; readAt(offset: number, into: Uint8Array): number; }
/// ```
pub trait Drive: Send {
    /// Size and time as they are now.
    ///
    /// # Errors
    /// The drive does not say.
    fn stamp(&mut self) -> std::io::Result<Stamp>;

    /// Bytes from `offset` on into `into`;
    /// 0 at the end of the file.
    ///
    /// # Errors
    /// The drive does not give them.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize>;
}

/// An ordinary file is a drive.
impl Drive for File {
    /// Asks the system about the open file,
    /// not about the name.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        // `?` hands the system's error on; `Ok(...)` is the success variant.
        return Ok(Stamp::of(&self.metadata()?));
    }

    /// Moves to `offset` and reads once.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // `#[cfg(unix)]` keeps the line on Unix alone: one call that names the offset, with no seek before it.
        #[cfg(unix)]
        return std::os::unix::fs::FileExt::read_at(self, into, offset);
        // Windows has the same under another name.
        #[cfg(windows)]
        return std::os::windows::fs::FileExt::seek_read(self, into, offset);
    }
}

/// What:
///     `Box<dyn FnOnce() -> ... + Send>` is an owned function that may be called once,
///     on another thread.
///     `Box` puts it on the heap,
///     `dyn` says "any function of this shape".
/// Why:
///     Opening a file can take as long as reading it,
///     so the reading thread does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Opener = () => Drive;
/// ```
pub type Opener = Box<dyn FnOnce() -> std::io::Result<Box<dyn Drive>> + Send>;

/// What:
///     `Box<dyn Fn() -> Box<dyn Send> + Send>` is an owned function that may be called often.
///     What it gives back is held and dropped again and never looked at:
///     `Box<dyn Send>` is "some value that may move between threads".
/// Why:
///     While a held file is read,
///     other readers of the same drive should step aside.
///     Who they are is the caller's business,
///     so it says how to raise the sign for them;
///     dropping the value lowers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RaiseSign = () => Disposable;
/// ```
pub type RaiseSign = Box<dyn Fn() -> Box<dyn Send> + Send>;
