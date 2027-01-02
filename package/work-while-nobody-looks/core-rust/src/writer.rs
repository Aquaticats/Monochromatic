//! What:
//!  The writer of one run's kept output:
//!  creates the files,
//!  appends whole pieces and records the end.
//! Why:
//!  It keeps the beginning in one file and the latest part in two files that take turns,
//!  so a slow or dead reader never holds it up and disk use stays within the caller's bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const writer = KeptOutputWriter.create(folder, bound);
//! writer.append(stream, bytes);
//! writer.finish(status);
//! ```

/// The stream type the writer stores.
use crate::OutputStream;
/// The shared frame and file-name constants.
use crate::format::{
    DATA_FILES,
    END_BYTES,
    END_MAGIC,
    FRAME_HEADER,
    KIND_DISK_FULL,
    KIND_ERROR,
    KIND_OUTPUT,
    STATE_FILE,
    frame_header,
};
/// The platform file and folder calls.
use crate::platform;
/// The standard file type.
use std::fs::File;
/// The writing and seeking traits.
use std::io::{
    self,
    Seek,
    SeekFrom,
    Write,
};
/// The borrowed path.
use std::path::Path;

/// What:
///  The writer that owns the open files of one kept output.
/// Why:
///  Keeping its file handles and lengths avoids reopening on every append.
pub(crate) struct KeptOutputWriter {
    /// The beginning file,
    /// written until full.
    begin: File,
    /// Bytes written to the beginning file.
    begin_len: u64,
    /// Most bytes the beginning file holds.
    begin_cap: u64,
    /// Most bytes each tail file holds.
    tail_cap: u64,
    /// The two tail files that take turns.
    tails: [File; 2],
    /// Bytes written to each tail file so far.
    tail_lens: [u64; 2],
    /// Which tail file takes the next piece.
    active: usize,
    /// Logical position of the next successful piece.
    next: u64,
    /// The state file,
    /// locked until this writer is dropped.
    state: File,
    /// Whether the caller was already told the disk was full.
    full_told: bool,
    /// The position where a disk-full notice still has to be stored.
    full_pending: Option<u64>,
    /// Test seam:
    /// how many next frame writes fail as a full disk does.
    #[cfg(test)]
    fail_writes: usize,
}

impl KeptOutputWriter {
    /// What:
    ///  Creates the folder and files and takes the writer lock.
    /// Why:
    ///  A second writer must not overwrite the files of a live one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mkdir; lock(state); writeBegin = create('begin'); tails = create('tail-0'), create('tail-1');
    /// ```
    ///
    /// # Errors
    /// The system's error when a folder or file cannot be made or the lock is held,
    /// and `InvalidInput` when `bound` cannot hold one frame in each file.
    pub(crate) fn create(
        folder: &Path,
        bound: u64,
    ) -> io::Result<Self> {
        let begin_cap: u64 = bound / 3;
        let tail_cap: u64 = (bound - begin_cap) / 2;
        if tail_cap < FRAME_HEADER as u64 + 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the kept output bound is too small for one frame",
            ));
        }
        platform::create_private_folder(folder)?;
        let mut state: File = platform::private_file(&folder.join(STATE_FILE), false)?;
        match state.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "another writer holds this kept output",
                ));
            }
            Err(std::fs::TryLockError::Error(error)) => return Err(error),
        }
        state.set_len(0)?;
        state.seek(SeekFrom::Start(0))?;
        let begin: File = platform::private_file(&folder.join(DATA_FILES[0]), true)?;
        let tail_0: File = platform::private_file(&folder.join(DATA_FILES[1]), true)?;
        let tail_1: File = platform::private_file(&folder.join(DATA_FILES[2]), true)?;
        return Ok(Self {
            begin,
            begin_len: 0,
            begin_cap,
            tail_cap,
            tails: [tail_0, tail_1],
            tail_lens: [0, 0],
            active: 0,
            next: 0,
            state,
            full_told: false,
            full_pending: None,
            #[cfg(test)]
            fail_writes: 0,
        });
    }

    /// What:
    ///  Appends one whole piece,
    ///  storing a pending disk-full notice first.
    /// Why:
    ///  A reader must meet the notice at the place the disk refused the piece.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (fullPending) writeDiskFull(fullPending); writeFrame(stream, next, bytes); next += bytes.length;
    /// ```
    ///
    /// # Errors
    /// The system's error when the disk is not full and a file cannot be written,
    /// the first time the disk is full,
    /// and `InvalidInput` when the piece or bound is too large.
    pub(crate) fn append(
        &mut self,
        stream: OutputStream,
        bytes: &[u8],
    ) -> io::Result<()> {
        if bytes.is_empty() {
            return Ok(());
        }
        let offset: u64 = self.next;
        if let Some(pending) = self.full_pending {
            match self.write_frame(KIND_DISK_FULL, pending, &[]) {
                Ok(()) => self.full_pending = None,
                Err(error) if is_storage_full(&error) => return self.tell_full_disk_once(error),
                Err(error) => return Err(error),
            }
        }
        let kind: u8 = match stream {
            OutputStream::StandardOutput => KIND_OUTPUT,
            OutputStream::StandardError => KIND_ERROR,
        };
        match self.write_frame(kind, offset, bytes) {
            Ok(()) => {
                self.next = offset.saturating_add(bytes.len() as u64);
                return Ok(());
            }
            Err(error) if is_storage_full(&error) => {
                self.full_pending = Some(offset);
                return self.tell_full_disk_once(error);
            }
            Err(error) => return Err(error),
        }
    }

    /// What:
    ///  Writes a pending disk-full notice,
    ///  then the end record with `status`.
    /// Why:
    ///  A reader after the end gets every piece and the status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flushDiskFull(); writeState(END_MAGIC, status);
    /// ```
    ///
    /// # Errors
    /// The system's error when the end record cannot be written,
    /// once for a full disk.
    pub(crate) fn finish(
        &mut self,
        status: i32,
    ) -> io::Result<()> {
        if let Some(pending) = self.full_pending {
            match self.write_frame(KIND_DISK_FULL, pending, &[]) {
                Ok(()) => self.full_pending = None,
                Err(error) if is_storage_full(&error) => return self.tell_full_disk_once(error),
                Err(error) => return Err(error),
            }
        }
        let mut end: [u8; END_BYTES] = [0; END_BYTES];
        end[0..4].copy_from_slice(&END_MAGIC);
        end[4..8].copy_from_slice(&status.to_le_bytes());
        self.state.seek(SeekFrom::Start(0))?;
        match self.state.write_all(&end) {
            Ok(()) => return Ok(()),
            Err(error) if is_storage_full(&error) => return self.tell_full_disk_once(error),
            Err(error) => return Err(error),
        }
    }

    /// What:
    ///  Writes one frame to the beginning file or to the active tail,
    ///  rotating when it is full.
    /// Why:
    ///  The beginning file stays fixed and the two tails take turns,
    ///  so old middle bytes are overwritten.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (beginLen + len <= beginCap) write(begin); else if (tailLen + len > tailCap) { active = 1 - active; truncate(tails[active]); } write(tails[active]);
    /// ```
    ///
    /// # Errors
    /// The system's error when the target file cannot be written,
    /// and `InvalidInput` for too large a frame.
    fn write_frame(
        &mut self,
        kind: u8,
        offset: u64,
        payload: &[u8],
    ) -> io::Result<()> {
        #[cfg(test)]
        if self.fail_writes > 0 {
            self.fail_writes -= 1;
            return Err(io::Error::from(io::ErrorKind::StorageFull));
        }
        let payload_len: u32 = match u32::try_from(payload.len()) {
            Ok(length) => length,
            Err(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "the piece is too long for one frame",
                ));
            }
        };
        let frame_len: u64 = (FRAME_HEADER + payload.len()) as u64;
        if frame_len > self.tail_cap {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the piece does not fit within the kept output bound",
            ));
        }
        let header: [u8; FRAME_HEADER] = frame_header(kind, offset, payload_len);
        if self.begin_len.saturating_add(frame_len) <= self.begin_cap {
            let old_len: u64 = self.begin_len;
            write_frame_at(&mut self.begin, old_len, &header, payload)?;
            self.begin_len = old_len.saturating_add(frame_len);
            return Ok(());
        }
        let active: usize = self.active;
        if self.tail_lens[active].saturating_add(frame_len) > self.tail_cap {
            self.active = 1 - active;
            let next_active: usize = self.active;
            let file: &mut File = &mut self.tails[next_active];
            file.set_len(0)?;
            file.seek(SeekFrom::Start(0))?;
            self.tail_lens[next_active] = 0;
        }
        let target: usize = self.active;
        let old_len: u64 = self.tail_lens[target];
        write_frame_at(&mut self.tails[target], old_len, &header, payload)?;
        self.tail_lens[target] = old_len.saturating_add(frame_len);
        return Ok(());
    }

    /// What:
    ///  Answers the full-disk error once and accepts later refusals.
    /// Why:
    ///  The run goes on,
    ///  and its caller is told once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (fullTold) return; fullTold = true; throw error;
    /// ```
    ///
    /// # Errors
    /// `error` the first time;
    /// nothing afterwards.
    fn tell_full_disk_once(
        &mut self,
        error: io::Error,
    ) -> io::Result<()> {
        if self.full_told {
            return Ok(());
        }
        self.full_told = true;
        return Err(error);
    }

    /// Test seam:
    /// makes the next `times` frame writes fail as a full disk does.
    #[cfg(test)]
    pub(crate) fn fail_writes_with_storage_full(
        &mut self,
        times: usize,
    ) {
        self.fail_writes = times;
    }
}

/// What:
///  Whether a write failure is the disk being full or over quota.
/// Why:
///  Only a full disk lets the run go on with a notice;
///  other errors are reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isStorageFull = (e) => e.code === 'ENOSPC' || e.code === 'EDQUOT';
/// ```
fn is_storage_full(error: &io::Error) -> bool {
    return matches!(
        error.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded
    );
}

/// What:
///  Writes header and payload at `old_len`,
///  rolling the file back when either write fails.
/// Why:
///  A failed write must not leave half a frame before the next piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { write(header); write(payload); } catch (e) { ftruncate(file, oldLen); throw e; }
/// ```
///
/// # Errors
/// The system's error when seeking,
/// writing or rolling back fails.
fn write_frame_at(
    file: &mut File,
    old_len: u64,
    header: &[u8; FRAME_HEADER],
    payload: &[u8],
) -> io::Result<()> {
    file.seek(SeekFrom::Start(old_len))?;
    if let Err(error) = file
        .write_all(header)
        .and_then(|()| return file.write_all(payload))
    {
        file.set_len(old_len)?;
        file.seek(SeekFrom::Start(old_len))?;
        return Err(error);
    }
    return Ok(());
}

/// Declares the writer's sidecar tests.
#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
